use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::watch;
use tracing::{info, warn};

use crate::config::TranscriptionConfig;
use crate::core::events::EventBus;
use crate::core::queue::TranscriptionQueue;
use crate::storage::database::Database;
use crate::storage::database::messages::MessageRecord;
use crate::storage::database::transcriptions::{TranscriptionJobRecord, UpsertTranscription};
use crate::storage::media::MediaStorage;
use crate::transcription::audio::decode_and_resample_to_16k_mono;
use crate::transcription::{TranscriptionEngine, TranscriptionError, TranscriptionResult};

pub struct TranscriptionWorkerPool {
    db: Database,
    media: Arc<dyn MediaStorage>,
    queue: TranscriptionQueue,
    engine: Arc<dyn TranscriptionEngine>,
    events: EventBus,
    config: TranscriptionConfig,
    tmp_dir: PathBuf,
}

impl TranscriptionWorkerPool {
    pub fn new(
        db: Database,
        media: Arc<dyn MediaStorage>,
        queue: TranscriptionQueue,
        engine: Arc<dyn TranscriptionEngine>,
        events: EventBus,
        config: TranscriptionConfig,
        tmp_dir: PathBuf,
    ) -> Self {
        Self {
            db,
            media,
            queue,
            engine,
            events,
            config,
            tmp_dir,
        }
    }

    pub fn spawn(self, shutdown: watch::Receiver<bool>) -> Vec<tokio::task::JoinHandle<()>> {
        let shared = Arc::new(self);
        let mut handles = Vec::with_capacity(shared.config.workers);

        if shared.config.preload && shared.engine.is_available() {
            let engine = shared.engine.clone();
            tokio::spawn(async move {
                if let Err(err) = engine.preload().await {
                    warn!(error = %err, "whisper model preload failed");
                }
            });
        }

        for worker_idx in 0..shared.config.workers {
            let pool = shared.clone();
            let mut rx = shutdown.clone();
            let handle = tokio::spawn(async move {
                info!(worker = worker_idx, "transcription worker started");
                loop {
                    if *rx.borrow() {
                        info!(worker = worker_idx, "transcription worker shutting down");
                        break;
                    }

                    match pool.queue.claim_next().await {
                        Ok(Some(job)) => {
                            pool.process_job(job).await;
                            continue;
                        }
                        Ok(None) => {}
                        Err(err) => {
                            warn!(worker = worker_idx, error = %err, "failed to claim transcription job");
                        }
                    }

                    tokio::select! {
                        _ = pool.queue.notify().notified() => {}
                        _ = tokio::time::sleep(Duration::from_secs(2)) => {}
                        _ = rx.changed() => {}
                    }
                }
            });
            handles.push(handle);
        }

        handles
    }

    async fn process_job(&self, job: TranscriptionJobRecord) {
        let started = Instant::now();
        let _ = self
            .db
            .upsert_transcription(UpsertTranscription {
                message_id: &job.message_id,
                session_id: &job.session_id,
                status: "processing",
                text: None,
                language: job.language_override.as_deref(),
                engine: self.engine.engine_name(),
                model: self.engine.model_name(),
                duration_ms: None,
                processing_ms: None,
                segments_json: "[]",
                error: None,
            })
            .await;

        let temp_file = self.tmp_dir.join(format!("tx_{}.audio", job.id));
        let outcome = self.run_pipeline(&job, &temp_file).await;

        if self.config.delete_temp_audio {
            let _ = tokio::fs::remove_file(&temp_file).await;
        }

        let processing_ms = started.elapsed().as_millis() as i64;
        let context = self.message_webhook_context(&job.message_id).await;

        match outcome {
            Ok((duration_ms, output)) => {
                let segments_json =
                    serde_json::to_string(&output.segments).unwrap_or_else(|_| "[]".to_string());
                let _ = self
                    .db
                    .upsert_transcription(UpsertTranscription {
                        message_id: &job.message_id,
                        session_id: &job.session_id,
                        status: "completed",
                        text: Some(&output.text),
                        language: output.language.as_deref(),
                        engine: self.engine.engine_name(),
                        model: self.engine.model_name(),
                        duration_ms: Some(duration_ms),
                        processing_ms: Some(processing_ms),
                        segments_json: &segments_json,
                        error: None,
                    })
                    .await;
                let _ = self.queue.mark_completed(&job.id).await;

                let payload = TranscriptionResult {
                    status: "completed".to_string(),
                    text: Some(output.text),
                    language: output.language,
                    engine: self.engine.engine_name().to_string(),
                    model: self.engine.model_name().to_string(),
                    duration_ms: Some(duration_ms),
                    processing_ms: Some(processing_ms),
                    segments: output.segments,
                    error: None,
                };
                let _ = self
                    .events
                    .publish(
                        "message.transcription.completed",
                        &job.session_id,
                        transcription_event_payload(
                            &job.message_id,
                            &context,
                            Some(payload),
                            None,
                            None,
                        ),
                    )
                    .await;
            }
            Err(err) => {
                let status = if matches!(err, TranscriptionError::Unsupported(_)) {
                    "unsupported"
                } else {
                    "failed"
                };
                let err_msg = err.to_string();
                let _ = self
                    .db
                    .upsert_transcription(UpsertTranscription {
                        message_id: &job.message_id,
                        session_id: &job.session_id,
                        status,
                        text: None,
                        language: job.language_override.as_deref(),
                        engine: self.engine.engine_name(),
                        model: self.engine.model_name(),
                        duration_ms: None,
                        processing_ms: Some(processing_ms),
                        segments_json: "[]",
                        error: Some(&err_msg),
                    })
                    .await;
                let _ = self.queue.mark_failed(&job.id, &err_msg).await;

                let _ = self
                    .events
                    .publish(
                        "message.transcription.failed",
                        &job.session_id,
                        transcription_event_payload(
                            &job.message_id,
                            &context,
                            None,
                            Some(status),
                            Some(err_msg.as_str()),
                        ),
                    )
                    .await;
            }
        }
    }

    async fn message_webhook_context(&self, message_id: &str) -> MessageWebhookContext {
        match self.db.get_message(message_id).await {
            Ok(Some(message)) => MessageWebhookContext::from_message(&message),
            _ => MessageWebhookContext::default(),
        }
    }

    async fn run_pipeline(
        &self,
        job: &TranscriptionJobRecord,
        temp_file: &PathBuf,
    ) -> Result<(i64, crate::transcription::EngineTranscriptionOutput), TranscriptionError> {
        let media = self
            .db
            .get_media_object(&job.media_id)
            .await
            .map_err(|e| TranscriptionError::AudioDecode(format!("db lookup failed: {e}")))?
            .ok_or_else(|| {
                TranscriptionError::AudioDecode(format!("media object not found: {}", job.media_id))
            })?;

        let raw_bytes = self
            .media
            .get(&media.object_key)
            .await
            .map_err(|e| TranscriptionError::AudioDecode(format!("media fetch failed: {e}")))?;

        // Write temporary file in DATA_DIR/tmp to exercise configured temp retention policy
        let _ = tokio::fs::create_dir_all(&self.tmp_dir).await;
        tokio::fs::write(temp_file, &raw_bytes).await?;

        let mime_hint = media.mime_type.clone();
        let bytes_for_decode = raw_bytes.to_vec();
        let decoded = tokio::task::spawn_blocking(move || {
            decode_and_resample_to_16k_mono(&bytes_for_decode, Some(&mime_hint))
        })
        .await
        .map_err(|e| TranscriptionError::AudioDecode(format!("decode task failed: {e}")))??;

        let timeout = Duration::from_secs(self.config.timeout_seconds);
        let output = tokio::time::timeout(
            timeout,
            self.engine
                .transcribe_pcm_16k_mono(decoded.samples_16k_mono, job.language_override.clone()),
        )
        .await
        .map_err(|_| TranscriptionError::Timeout(self.config.timeout_seconds))??;

        Ok((decoded.duration_ms, output))
    }
}

#[derive(Debug, Clone, Default)]
struct MessageWebhookContext {
    chat_jid: Option<String>,
    from_me: Option<bool>,
    source: Option<String>,
}

impl MessageWebhookContext {
    fn from_message(message: &MessageRecord) -> Self {
        let metadata: serde_json::Value =
            serde_json::from_str(&message.metadata_json).unwrap_or_else(|_| serde_json::json!({}));
        let from_me = metadata
            .get("from_me")
            .and_then(|value| value.as_bool())
            .unwrap_or(message.direction == "outbound");
        let source = metadata
            .get("source")
            .and_then(|value| value.as_str())
            .map(ToString::to_string)
            .unwrap_or_else(|| {
                if from_me {
                    "device_sync".to_string()
                } else {
                    "contact".to_string()
                }
            });
        Self {
            chat_jid: Some(message.chat_jid.clone()),
            from_me: Some(from_me),
            source: Some(source),
        }
    }
}

/// Builds the transcription webhook `data` object. Existing fields stay in place;
/// `chat_jid`, `from_me`, and `source` are additive so current consumers keep working.
fn transcription_event_payload(
    message_id: &str,
    context: &MessageWebhookContext,
    transcription: Option<TranscriptionResult>,
    status: Option<&str>,
    error: Option<&str>,
) -> serde_json::Value {
    let mut data = serde_json::json!({
        "message_id": message_id,
        "chat_jid": context.chat_jid,
        "from_me": context.from_me,
        "source": context.source,
    });
    if let Some(obj) = data.as_object_mut() {
        if let Some(payload) = transcription {
            obj.insert("transcription".to_string(), serde_json::json!(payload));
        }
        if let Some(status) = status {
            obj.insert("status".to_string(), serde_json::json!(status));
        }
        if let Some(error) = error {
            obj.insert("error".to_string(), serde_json::json!(error));
        }
    }
    data
}
