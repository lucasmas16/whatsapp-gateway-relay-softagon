use std::sync::Arc;

use bytes::Bytes;
use chrono::Utc;
use tempfile::TempDir;
use tokio::sync::{Notify, watch};

use softagon_relay::config::{
    AppConfig, JournalMode, McpConfig, MediaBackendConfig, MediaConfig, SqliteConfig,
    TranscriptionConfig, WebhookConfig, WhisperModel,
};
use softagon_relay::core::events::EventBus;
use softagon_relay::core::queue::TranscriptionQueue;
use softagon_relay::core::sessions::SessionManager;
use softagon_relay::engines::whatsapp::mock::MockWhatsAppEngine;
use softagon_relay::engines::whatsapp::{InboundMedia, InboundMessage, MediaKind};
use softagon_relay::storage::database::Database;
use softagon_relay::storage::media::{MediaStorage, ObjectStoreMediaStorage};

fn voice_note_media() -> InboundMedia {
    InboundMedia {
        kind: MediaKind::Audio,
        mime_type: "audio/ogg; codecs=opus".to_string(),
        filename: None,
        bytes: Bytes::from_static(b"OggS synthetic voice note"),
        is_voice_note: true,
    }
}

fn audio_message(external_id: &str, chat_jid: &str, from_me: bool) -> InboundMessage {
    InboundMessage {
        external_id: external_id.to_string(),
        chat_jid: chat_jid.to_string(),
        chat_lid: None,
        sender_jid: Some(if from_me {
            "10000000001@s.whatsapp.net".to_string()
        } else {
            chat_jid.to_string()
        }),
        sender_name: None,
        sender_phone: None,
        from_me,
        is_group: false,
        is_history_sync: false,
        quoted: None,
        message_type: "audio".to_string(),
        text_body: None,
        caption: None,
        media: Some(voice_note_media()),
        timestamp: Utc::now(),
    }
}

#[tokio::test]
async fn session_manager_handles_inbound_messages_and_logout() {
    let dir = TempDir::new().unwrap();
    let root = dir.path().to_path_buf();
    let config = AppConfig {
        app_host: "127.0.0.1".to_string(),
        app_port: 8080,
        api_key: "secret-key".to_string(),
        data_dir: root.clone(),
        tmp_dir: root.join("tmp"),
        docs_enabled: false,
        docs_public: false,
        media_max_upload_bytes: 1024 * 1024,
        media_retention_days: 0,
        session_rate_limit_per_minute: 10,
        sqlite: SqliteConfig {
            relay_database_path: root.join("relay.db"),
            whatsapp_database_path: root.join("wa.db"),
            busy_timeout_ms: 5000,
            journal_mode: JournalMode::Wal,
        },
        media: MediaConfig {
            backend: MediaBackendConfig::Local {
                path: root.join("media"),
            },
        },
        transcription: TranscriptionConfig {
            enabled: false,
            engine: "whisper".to_string(),
            model: WhisperModel::Base,
            language: None,
            model_dir: root.join("models"),
            preload: false,
            idle_unload_seconds: 180,
            threads: 1,
            workers: 1,
            max_queue: 10,
            timeout_seconds: 30,
            delete_temp_audio: true,
            inline_wait_seconds: 0,
        },
        webhooks: WebhookConfig {
            delivery_timeout_seconds: 5,
            max_attempts: 3,
            backoff_base_seconds: 1,
            coalesce_seconds: 0,
        },
        mcp: McpConfig::default(),
    };
    config.ensure_directories().unwrap();

    let db = Database::connect(&config.sqlite).await.unwrap();
    let media: Arc<dyn MediaStorage> =
        Arc::new(ObjectStoreMediaStorage::from_config(&config.media).unwrap());
    let engine = Arc::new(MockWhatsAppEngine::new());
    let events = EventBus::new(db.clone(), Arc::new(Notify::new()), 3);
    let queue = TranscriptionQueue::new(db.clone(), 10, Arc::new(Notify::new()));

    let (sessions, rx) =
        SessionManager::new(db.clone(), media, engine.clone(), events, queue, config);

    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let loop_handle = sessions.clone().spawn_event_loop(rx, shutdown_rx);

    let sess = sessions.create_session("support", None).await.unwrap();
    engine
        .simulate_connected(&sess.id, "551100000000", "551100000000@s.whatsapp.net")
        .await;

    engine
        .simulate_inbound_message(
            &sess.id,
            InboundMessage {
                external_id: "wamid.in1".to_string(),
                chat_jid: "551199999999@s.whatsapp.net".to_string(),
                chat_lid: None,
                sender_jid: Some("551199999999@s.whatsapp.net".to_string()),
                sender_name: Some("Maria Clara".to_string()),
                sender_phone: Some("551199999999".to_string()),
                from_me: false,
                is_group: false,
                is_history_sync: false,
                quoted: Some(softagon_relay::engines::whatsapp::QuotedMessage {
                    stanza_id: Some("wamid.prev0".to_string()),
                    participant: Some("551100000000@s.whatsapp.net".to_string()),
                    text: Some("Anterior".to_string()),
                }),
                message_type: "text".to_string(),
                text_body: Some("Hello from customer".to_string()),
                caption: None,
                media: None,
                timestamp: Utc::now(),
            },
        )
        .await;

    // Simulate a human reply sent directly from the store's WhatsApp phone (from_me = true)
    engine
        .simulate_inbound_message(
            &sess.id,
            InboundMessage {
                external_id: "wamid.phone_reply_1".to_string(),
                chat_jid: "551199999999@s.whatsapp.net".to_string(),
                chat_lid: None,
                sender_jid: Some("551100000000@s.whatsapp.net".to_string()),
                sender_name: Some("Atendimento Loja".to_string()),
                sender_phone: Some("551100000000".to_string()),
                from_me: true,
                is_group: false,
                is_history_sync: false,
                quoted: None,
                message_type: "text".to_string(),
                text_body: Some("Oi Maria, ja estamos verificando!".to_string()),
                caption: None,
                media: None,
                timestamp: Utc::now(),
            },
        )
        .await;

    // Duplicate echo of the same phone reply must be deduplicated
    engine
        .simulate_inbound_message(
            &sess.id,
            InboundMessage {
                external_id: "wamid.phone_reply_1".to_string(),
                chat_jid: "551199999999@s.whatsapp.net".to_string(),
                chat_lid: None,
                sender_jid: Some("551100000000@s.whatsapp.net".to_string()),
                sender_name: Some("Atendimento Loja".to_string()),
                sender_phone: Some("551100000000".to_string()),
                from_me: true,
                is_group: false,
                is_history_sync: false,
                quoted: None,
                message_type: "text".to_string(),
                text_body: Some("Oi Maria, ja estamos verificando!".to_string()),
                caption: None,
                media: None,
                timestamp: Utc::now(),
            },
        )
        .await;

    // Simulate a history-sync message (older than 5 minutes): stored in DB, does NOT emit webhook
    engine
        .simulate_inbound_message(
            &sess.id,
            InboundMessage {
                external_id: "wamid.hist1".to_string(),
                chat_jid: "551199999999@s.whatsapp.net".to_string(),
                chat_lid: None,
                sender_jid: Some("551199999999@s.whatsapp.net".to_string()),
                sender_name: Some("Maria Clara".to_string()),
                sender_phone: Some("551199999999".to_string()),
                from_me: false,
                is_group: false,
                is_history_sync: true,
                quoted: None,
                message_type: "text".to_string(),
                text_body: Some("Old message from yesterday".to_string()),
                caption: None,
                media: None,
                timestamp: Utc::now() - chrono::Duration::hours(12),
            },
        )
        .await;

    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    let (_, status) = sessions.get_status(&sess.id).await.unwrap();
    assert_eq!(status, "connected");
    let listed = sessions.list_sessions().await.unwrap();
    assert_eq!(listed[0].status, "connected");

    // Verify contact_name, sender_phone, and outbound phone reply are persisted
    let chats = db.list_chats(&sess.id, None, 10).await.unwrap();
    assert_eq!(chats.len(), 1);
    assert_eq!(chats[0].contact_name.as_deref(), Some("Maria Clara"));
    assert_eq!(chats[0].message_count, 3);

    let history = db
        .get_chat_messages(&sess.id, "551199999999@s.whatsapp.net", 10)
        .await
        .unwrap();
    assert_eq!(history.len(), 3);
    assert!(history.iter().any(|m| {
        m.direction == "inbound"
            && m.sender_name.as_deref() == Some("Maria Clara")
            && m.metadata_json
                .contains("\"sender_phone\":\"551199999999\"")
    }));
    assert!(history.iter().any(|m| {
        m.direction == "outbound"
            && m.text_body.as_deref() == Some("Oi Maria, ja estamos verificando!")
            && m.metadata_json.contains("\"device_sync\"")
    }));
    assert!(history.iter().any(|m| {
        m.text_body.as_deref() == Some("Old message from yesterday")
            && m.metadata_json.contains("\"is_history_sync\":true")
    }));

    sessions.logout_session(&sess.id).await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    let (rec_after, status_after) = sessions.get_status(&sess.id).await.unwrap();
    assert_eq!(status_after, "logged_out");
    assert_eq!(rec_after.status_reason.as_deref(), Some("logout"));

    // Simulate WhatsApp disconnecting the device due to restriction/removal
    db.update_session_status(&sess.id, "logged_out", None, None, Some("device_removed"))
        .await
        .unwrap();
    let send_err = sessions
        .send_text(&sess.id, "551199999999", "ping")
        .await
        .unwrap_err()
        .to_string();
    assert!(
        send_err.contains("device_removed"),
        "expected friendly device_removed error, got: {send_err}"
    );

    // Verify pair-code recovery from a logged_out session and stale QR cache eviction on qr_expired
    let pair = sessions
        .request_pair_code(&sess.id, "5587933003215")
        .await
        .expect("request_pair_code should restart logged_out session cleanly");
    assert!(!pair.formatted_code.is_empty());

    // After QR expires & disconnects, get_qr MUST return None (never stale cached QR)
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    assert!(sessions.get_qr(&sess.id).await.unwrap().is_some());
    engine.simulate_qr_expired(&sess.id).await;
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    assert!(
        sessions.get_qr(&sess.id).await.unwrap().is_none(),
        "expired/disconnected session must not serve stale QR from qr_cache"
    );

    let _ = shutdown_tx.send(true);
    let _ = loop_handle.await;
}

async fn latest_event_data(db: &Database, session_id: &str, event_type: &str) -> serde_json::Value {
    let payload: String = sqlx::query_scalar(
        "SELECT payload_json FROM events WHERE session_id = ?1 AND event_type = ?2 ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(session_id)
    .bind(event_type)
    .fetch_one(db.pool())
    .await
    .unwrap_or_else(|_| panic!("missing {event_type} event"));
    let envelope: serde_json::Value = serde_json::from_str(&payload).unwrap();
    envelope["data"].clone()
}

#[tokio::test]
async fn media_webhook_events_include_mime_filename_size_media_id_and_caption() {
    let dir = TempDir::new().unwrap();
    let root = dir.path().to_path_buf();
    let config = AppConfig {
        app_host: "127.0.0.1".to_string(),
        app_port: 8080,
        api_key: "secret-key".to_string(),
        data_dir: root.clone(),
        tmp_dir: root.join("tmp"),
        docs_enabled: false,
        docs_public: false,
        media_max_upload_bytes: 1024 * 1024,
        media_retention_days: 0,
        session_rate_limit_per_minute: 10,
        sqlite: SqliteConfig {
            relay_database_path: root.join("relay.db"),
            whatsapp_database_path: root.join("wa.db"),
            busy_timeout_ms: 5000,
            journal_mode: JournalMode::Wal,
        },
        media: MediaConfig {
            backend: MediaBackendConfig::Local {
                path: root.join("media"),
            },
        },
        transcription: TranscriptionConfig {
            enabled: false,
            engine: "whisper".to_string(),
            model: WhisperModel::Base,
            language: None,
            model_dir: root.join("models"),
            preload: false,
            idle_unload_seconds: 180,
            threads: 1,
            workers: 1,
            max_queue: 10,
            timeout_seconds: 30,
            delete_temp_audio: true,
            inline_wait_seconds: 0,
        },
        webhooks: WebhookConfig {
            delivery_timeout_seconds: 5,
            max_attempts: 3,
            backoff_base_seconds: 1,
            coalesce_seconds: 0,
        },
        mcp: McpConfig::default(),
    };
    config.ensure_directories().unwrap();

    let db = Database::connect(&config.sqlite).await.unwrap();
    let media: Arc<dyn MediaStorage> =
        Arc::new(ObjectStoreMediaStorage::from_config(&config.media).unwrap());
    let engine = Arc::new(MockWhatsAppEngine::new());
    let events = EventBus::new(db.clone(), Arc::new(Notify::new()), 3);
    let queue = TranscriptionQueue::new(db.clone(), 10, Arc::new(Notify::new()));

    let (sessions, rx) =
        SessionManager::new(db.clone(), media, engine.clone(), events, queue, config);

    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let loop_handle = sessions.clone().spawn_event_loop(rx, shutdown_rx);

    let sess = sessions.create_session("media-hooks", None).await.unwrap();
    engine
        .simulate_connected(&sess.id, "551100000000", "551100000000@s.whatsapp.net")
        .await;

    let document_bytes = Bytes::from_static(b"%PDF-sample-bytes");
    engine
        .simulate_inbound_message(
            &sess.id,
            InboundMessage {
                external_id: "wamid.doc1".to_string(),
                chat_jid: "551100000001@s.whatsapp.net".to_string(),
                chat_lid: None,
                sender_jid: Some("551100000001@s.whatsapp.net".to_string()),
                sender_name: Some("Sample Contact".to_string()),
                sender_phone: Some("551100000001".to_string()),
                from_me: false,
                is_group: false,
                is_history_sync: false,
                quoted: None,
                message_type: "document".to_string(),
                text_body: None,
                caption: Some("invoice sample".to_string()),
                media: Some(InboundMedia {
                    kind: MediaKind::Document,
                    mime_type: "application/pdf".to_string(),
                    filename: Some("sample.pdf".to_string()),
                    bytes: document_bytes.clone(),
                    is_voice_note: false,
                }),
                timestamp: Utc::now(),
            },
        )
        .await;

    engine
        .simulate_inbound_message(
            &sess.id,
            InboundMessage {
                external_id: "wamid.img1".to_string(),
                chat_jid: "551100000001@s.whatsapp.net".to_string(),
                chat_lid: None,
                sender_jid: Some("551100000001@s.whatsapp.net".to_string()),
                sender_name: Some("Sample Contact".to_string()),
                sender_phone: Some("551100000001".to_string()),
                from_me: false,
                is_group: false,
                is_history_sync: false,
                quoted: None,
                message_type: "image".to_string(),
                text_body: None,
                caption: Some("photo caption".to_string()),
                media: Some(InboundMedia {
                    kind: MediaKind::Image,
                    mime_type: "image/jpeg".to_string(),
                    filename: None,
                    bytes: Bytes::from_static(b"jpeg-sample"),
                    is_voice_note: false,
                }),
                timestamp: Utc::now(),
            },
        )
        .await;

    engine
        .simulate_inbound_message(
            &sess.id,
            InboundMessage {
                external_id: "wamid.txt1".to_string(),
                chat_jid: "551100000001@s.whatsapp.net".to_string(),
                chat_lid: None,
                sender_jid: Some("551100000001@s.whatsapp.net".to_string()),
                sender_name: Some("Sample Contact".to_string()),
                sender_phone: Some("551100000001".to_string()),
                from_me: false,
                is_group: false,
                is_history_sync: false,
                quoted: None,
                message_type: "text".to_string(),
                text_body: Some("plain text".to_string()),
                caption: None,
                media: None,
                timestamp: Utc::now(),
            },
        )
        .await;

    tokio::time::sleep(std::time::Duration::from_millis(150)).await;

    let payloads: Vec<String> = sqlx::query_scalar(
        "SELECT payload_json FROM events WHERE session_id = ?1 AND event_type = 'message.received' ORDER BY created_at ASC, id ASC",
    )
    .bind(&sess.id)
    .fetch_all(db.pool())
    .await
    .unwrap();
    assert_eq!(payloads.len(), 3);
    let received: Vec<serde_json::Value> = payloads
        .iter()
        .map(|p| serde_json::from_str::<serde_json::Value>(p).unwrap()["data"].clone())
        .collect();

    let doc_event = received
        .iter()
        .find(|d| d["message_type"] == "document")
        .expect("document webhook");
    assert_eq!(doc_event["mime_type"], "application/pdf");
    assert_eq!(doc_event["filename"], "sample.pdf");
    assert_eq!(doc_event["size"], document_bytes.len() as i64);
    assert_eq!(doc_event["caption"], "invoice sample");
    assert!(
        doc_event["media_id"]
            .as_str()
            .is_some_and(|id| id.starts_with("med_"))
    );

    let image_event = received
        .iter()
        .find(|d| d["message_type"] == "image")
        .expect("image webhook");
    assert_eq!(image_event["mime_type"], "image/jpeg");
    assert!(image_event["filename"].is_null());
    assert_eq!(image_event["size"], 11);
    assert_eq!(image_event["caption"], "photo caption");
    assert!(
        image_event["media_id"]
            .as_str()
            .is_some_and(|id| id.starts_with("med_"))
    );

    let text_event = received
        .iter()
        .find(|d| d["message_type"] == "text")
        .expect("text webhook");
    assert!(text_event["mime_type"].is_null());
    assert!(text_event["filename"].is_null());
    assert!(text_event["size"].is_null());
    assert!(text_event["caption"].is_null());
    assert!(text_event["media_id"].is_null());
    assert_eq!(text_event["text"], "plain text");

    sessions
        .send_media(
            &sess.id,
            "551100000001",
            MediaKind::Document,
            "application/pdf",
            Some("outbound.pdf"),
            Some("sent caption"),
            Bytes::from_static(b"%PDF-outbound"),
        )
        .await
        .unwrap();

    let sent = latest_event_data(&db, &sess.id, "message.sent").await;
    assert_eq!(sent["message_type"], "document");
    assert_eq!(sent["mime_type"], "application/pdf");
    assert_eq!(sent["filename"], "outbound.pdf");
    assert_eq!(sent["size"], 13);
    assert_eq!(sent["caption"], "sent caption");
    assert!(
        sent["media_id"]
            .as_str()
            .is_some_and(|id| id.starts_with("med_"))
    );

    let _ = shutdown_tx.send(true);
    let _ = loop_handle.await;
}

#[tokio::test]
async fn audio_in_peer_and_self_chat_is_queued_for_transcription() {
    let dir = TempDir::new().unwrap();
    let root = dir.path().to_path_buf();
    let config = AppConfig {
        app_host: "127.0.0.1".to_string(),
        app_port: 8080,
        api_key: "secret-key".to_string(),
        data_dir: root.clone(),
        tmp_dir: root.join("tmp"),
        docs_enabled: false,
        docs_public: false,
        media_max_upload_bytes: 1024 * 1024,
        media_retention_days: 0,
        session_rate_limit_per_minute: 10,
        sqlite: SqliteConfig {
            relay_database_path: root.join("relay.db"),
            whatsapp_database_path: root.join("wa.db"),
            busy_timeout_ms: 5000,
            journal_mode: JournalMode::Wal,
        },
        media: MediaConfig {
            backend: MediaBackendConfig::Local {
                path: root.join("media"),
            },
        },
        transcription: TranscriptionConfig {
            enabled: true,
            engine: "whisper".to_string(),
            model: WhisperModel::Base,
            language: None,
            model_dir: root.join("models"),
            preload: false,
            idle_unload_seconds: 180,
            threads: 1,
            workers: 1,
            max_queue: 10,
            timeout_seconds: 30,
            delete_temp_audio: true,
            inline_wait_seconds: 0,
        },
        webhooks: WebhookConfig {
            delivery_timeout_seconds: 5,
            max_attempts: 3,
            backoff_base_seconds: 1,
            coalesce_seconds: 0,
        },
        mcp: McpConfig::default(),
    };
    config.ensure_directories().unwrap();

    let db = Database::connect(&config.sqlite).await.unwrap();
    let media: Arc<dyn MediaStorage> =
        Arc::new(ObjectStoreMediaStorage::from_config(&config.media).unwrap());
    let engine = Arc::new(MockWhatsAppEngine::new());
    let events = EventBus::new(db.clone(), Arc::new(Notify::new()), 3);
    let queue = TranscriptionQueue::new(db.clone(), 10, Arc::new(Notify::new()));

    let (sessions, rx) =
        SessionManager::new(db.clone(), media, engine.clone(), events, queue, config);

    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let loop_handle = sessions.clone().spawn_event_loop(rx, shutdown_rx);

    let sess = sessions.create_session("voice-bot", None).await.unwrap();
    engine
        .simulate_connected(&sess.id, "10000000001", "10000000001@s.whatsapp.net")
        .await;
    let mut session_ready = false;
    for _ in 0..40 {
        if let Ok(session) = sessions.get_session(&sess.id).await
            && session.jid.as_deref() == Some("10000000001@s.whatsapp.net")
        {
            session_ready = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert!(session_ready, "session jid should be stored after connect");

    engine
        .simulate_inbound_message(
            &sess.id,
            audio_message("wamid.peer.audio", "10000000002@s.whatsapp.net", false),
        )
        .await;
    engine
        .simulate_inbound_message(
            &sess.id,
            audio_message("wamid.self.audio", "10000000001@s.whatsapp.net", true),
        )
        .await;
    engine
        .simulate_inbound_message(
            &sess.id,
            audio_message("wamid.peer.outbound", "10000000002@s.whatsapp.net", true),
        )
        .await;

    let mut peer_id = None;
    let mut self_id = None;
    let mut outbound_peer_id = None;
    for _ in 0..40 {
        let peer = db
            .get_chat_messages(&sess.id, "10000000002@s.whatsapp.net", 10)
            .await
            .unwrap();
        let own = db
            .get_chat_messages(&sess.id, "10000000001@s.whatsapp.net", 10)
            .await
            .unwrap();
        peer_id = peer
            .iter()
            .find(|msg| msg.direction == "inbound" && msg.message_type == "audio")
            .map(|msg| msg.id.clone());
        outbound_peer_id = peer
            .iter()
            .find(|msg| msg.direction == "outbound" && msg.message_type == "audio")
            .map(|msg| msg.id.clone());
        self_id = own
            .iter()
            .find(|msg| msg.direction == "outbound" && msg.message_type == "audio")
            .map(|msg| msg.id.clone());
        if peer_id.is_some() && self_id.is_some() && outbound_peer_id.is_some() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }

    let peer_id = peer_id.expect("peer audio stored");
    let self_id = self_id.expect("self-chat audio stored");
    let outbound_peer_id = outbound_peer_id.expect("outbound peer audio stored");

    let mut peer_queued = false;
    let mut self_queued = false;
    for _ in 0..40 {
        peer_queued = db.get_transcription(&peer_id).await.unwrap().is_some();
        self_queued = db.get_transcription(&self_id).await.unwrap().is_some();
        if peer_queued && self_queued {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }

    assert!(peer_queued, "inbound peer audio should be transcribed");
    assert!(self_queued, "self-chat audio should be transcribed");
    assert!(
        db.get_transcription(&outbound_peer_id)
            .await
            .unwrap()
            .is_none(),
        "from_me audio sent to another chat should stay unqueued"
    );

    let _ = shutdown_tx.send(true);
    let _ = loop_handle.await;
}
