use std::path::Path;
use std::time::Duration;

use bytes::Bytes;
use tempfile::TempDir;

use softagon_relay::config::{
    AppConfig, JournalMode, MediaBackendConfig, MediaConfig, SqliteConfig,
};
use softagon_relay::storage::database::Database;
use softagon_relay::storage::media::{
    MediaStorage, ObjectStoreMediaStorage, build_media_object_key,
};

#[tokio::test]
async fn sqlite_wal_migrations_and_job_recovery() {
    let dir = TempDir::new().unwrap();
    let cfg = SqliteConfig {
        relay_database_path: dir.path().join("relay.db"),
        whatsapp_database_path: dir.path().join("wa.db"),
        busy_timeout_ms: 5000,
        journal_mode: JournalMode::Wal,
    };

    let db = Database::connect(&cfg).await.unwrap();
    db.health_check().await.unwrap();

    let (mode,): (String,) = sqlx::query_as("PRAGMA journal_mode;")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(mode.to_ascii_lowercase(), "wal");

    let sess = db
        .create_session("sess_1", "main", "connected", Some("pt"))
        .await
        .unwrap();
    assert_eq!(sess.name, "main");
}

#[tokio::test]
async fn local_media_storage_put_get_delete_and_checksum() {
    let dir = TempDir::new().unwrap();
    let cfg = MediaConfig {
        backend: MediaBackendConfig::Local {
            path: dir.path().join("media"),
        },
    };
    let storage = ObjectStoreMediaStorage::from_config(&cfg).unwrap();
    assert_eq!(storage.backend_name(), "local");

    let key = build_media_object_key("sess_1", "med_1", Some("ogg"));
    let payload = Bytes::from_static(b"hello-media-bytes");
    let meta = storage.put(&key, payload.clone()).await.unwrap();
    assert_eq!(meta.size_bytes, payload.len() as i64);
    assert_eq!(meta.sha256.len(), 64);

    let fetched = storage.get(&meta.object_key).await.unwrap();
    assert_eq!(fetched, payload);

    assert!(
        storage
            .presigned_get_url(&meta.object_key, Duration::from_secs(60))
            .await
            .unwrap()
            .is_none()
    );

    storage.delete(&meta.object_key).await.unwrap();
    assert!(storage.get(&meta.object_key).await.is_err());
}

#[test]
fn config_rejects_placeholder_api_key_and_invalid_s3() {
    let err = AppConfig::from_lookup(|k| match k {
        "RELAY_API_KEY" => Some("change-this-before-starting".to_string()),
        _ => None,
    });
    assert!(err.is_err());

    let err_readme_placeholder = AppConfig::from_lookup(|k| match k {
        "RELAY_API_KEY" => Some("change-me-to-a-strong-secret".to_string()),
        _ => None,
    });
    assert!(err_readme_placeholder.is_err());

    let err_short = AppConfig::from_lookup(|k| match k {
        "RELAY_API_KEY" => Some("short-key".to_string()),
        _ => None,
    });
    assert!(err_short.is_err());

    let err_unexpanded_var = AppConfig::from_lookup(|k| match k {
        "RELAY_API_KEY" => Some("${RELAY_API_KEY}".to_string()),
        _ => None,
    });
    assert!(err_unexpanded_var.is_err());

    let err_angle_placeholder = AppConfig::from_lookup(|k| match k {
        "RELAY_API_KEY" => Some("<paste-your-generated-key>".to_string()),
        _ => None,
    });
    assert!(err_angle_placeholder.is_err());

    let err_s3 = AppConfig::from_lookup(|k| match k {
        "RELAY_API_KEY" => Some("strong-secret-key".to_string()),
        "MEDIA_STORAGE" => Some("s3".to_string()),
        _ => None,
    });
    assert!(err_s3.is_err());
}

#[test]
fn config_loads_api_key_from_file_and_validates_strength() {
    let dir = TempDir::new().unwrap();

    // Valid key with trailing newline is trimmed and accepted.
    let key_path = dir.path().join("api.key");
    let valid_key = "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90";
    std::fs::write(&key_path, format!("{valid_key}\n")).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }

    let key_str = key_path.to_string_lossy().to_string();
    let cfg = AppConfig::from_lookup(|k| match k {
        "RELAY_API_KEY_FILE" => Some(key_str.clone()),
        _ => None,
    })
    .expect("valid key file should load");
    assert_eq!(cfg.api_key, valid_key);

    // Explicit RELAY_API_KEY takes precedence over RELAY_API_KEY_FILE.
    let override_key = "override-secret-key-0123456789abcdef";
    let cfg_override = AppConfig::from_lookup(|k| match k {
        "RELAY_API_KEY" => Some(override_key.to_string()),
        "RELAY_API_KEY_FILE" => Some(key_str.clone()),
        _ => None,
    })
    .expect("override key should load");
    assert_eq!(cfg_override.api_key, override_key);

    // Missing file fails loudly.
    let missing_str = dir
        .path()
        .join("does-not-exist.key")
        .to_string_lossy()
        .to_string();
    assert!(
        AppConfig::from_lookup(|k| match k {
            "RELAY_API_KEY_FILE" => Some(missing_str.clone()),
            _ => None,
        })
        .is_err()
    );

    // Empty/whitespace-only file is rejected.
    let empty_path = dir.path().join("empty.key");
    std::fs::write(&empty_path, "   \n").unwrap();
    let empty_str = empty_path.to_string_lossy().to_string();
    assert!(
        AppConfig::from_lookup(|k| match k {
            "RELAY_API_KEY_FILE" => Some(empty_str.clone()),
            _ => None,
        })
        .is_err()
    );

    // Placeholder or too-short keys inside a file face the same strength checks.
    let weak_path = dir.path().join("weak.key");
    std::fs::write(&weak_path, "change-this-before-starting\n").unwrap();
    let weak_str = weak_path.to_string_lossy().to_string();
    assert!(
        AppConfig::from_lookup(|k| match k {
            "RELAY_API_KEY_FILE" => Some(weak_str.clone()),
            _ => None,
        })
        .is_err()
    );

    std::fs::write(&weak_path, "short-key\n").unwrap();
    assert!(
        AppConfig::from_lookup(|k| match k {
            "RELAY_API_KEY_FILE" => Some(weak_str.clone()),
            _ => None,
        })
        .is_err()
    );
}

#[test]
fn config_loads_custom_env_file_with_overrides() {
    let dir = TempDir::new().unwrap();
    let key_path = dir.path().join(".api_key");
    let valid_key = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    std::fs::write(&key_path, format!("{valid_key}\n")).unwrap();

    let env_path = dir.path().join("relay.env");
    std::fs::write(
        &env_path,
        format!(
            "APP_HOST=127.0.0.1\n\
             APP_PORT=8181\n\
             DATA_DIR={}\n\
             RELAY_API_KEY_FILE={}\n\
             TRANSCRIPTION_ENABLED=true\n\
             MCP_HTTP_ENABLED=true\n\
             MCP_RESTORE_SESSIONS=true\n",
            dir.path().join("data").display(),
            key_path.display()
        ),
    )
    .unwrap();

    // Loads values from RELAY_ENV_FILE including RELAY_API_KEY_FILE and MCP_RESTORE_SESSIONS.
    let cfg =
        AppConfig::from_env_file_with_overrides(&env_path, |_| None).expect("env file should load");
    assert_eq!(cfg.app_host, "127.0.0.1");
    assert_eq!(cfg.app_port, 8181);
    assert_eq!(cfg.api_key, valid_key);
    assert!(cfg.transcription.enabled);
    assert!(cfg.mcp.http_enabled);
    assert!(cfg.mcp.restore_sessions);

    // Process env overrides take precedence over values from RELAY_ENV_FILE.
    let cfg_over = AppConfig::from_env_file_with_overrides(&env_path, |k| match k {
        "APP_PORT" => Some("9090".to_string()),
        _ => None,
    })
    .expect("env overrides should work");
    assert_eq!(cfg_over.app_port, 9090);
    assert_eq!(cfg_over.api_key, valid_key);

    // Missing RELAY_ENV_FILE fails explicitly.
    assert!(
        AppConfig::from_env_file_with_overrides(&dir.path().join("missing.env"), |_| None).is_err()
    );
}

#[tokio::test]
async fn backup_copies_relay_and_whatsapp_session_databases() {
    use softagon_relay::storage::backup::{
        RELAY_BACKUP_FILE, WHATSAPP_BACKUP_FILE, backup_databases,
    };
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

    let dir = TempDir::new().unwrap();
    let wa_path = dir.path().join("wa.db");
    let cfg = SqliteConfig {
        relay_database_path: dir.path().join("relay.db"),
        whatsapp_database_path: wa_path.clone(),
        busy_timeout_ms: 5000,
        journal_mode: JournalMode::Wal,
    };
    let db = Database::connect(&cfg).await.unwrap();
    db.create_session("sess_bk", "backup-me", "connected", Some("pt"))
        .await
        .unwrap();

    // Stand-in for the WhatsApp session store (the real one is owned by whatsapp-rust).
    let wa_pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(
            SqliteConnectOptions::new()
                .filename(&wa_path)
                .create_if_missing(true),
        )
        .await
        .unwrap();
    sqlx::query("CREATE TABLE device (id INTEGER PRIMARY KEY, key BLOB)")
        .execute(&wa_pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO device (id, key) VALUES (1, x'deadbeef')")
        .execute(&wa_pool)
        .await
        .unwrap();
    wa_pool.close().await;

    let out = dir.path().join("out").join("nested");
    let report = backup_databases(db.pool(), &wa_path, &out).await.unwrap();
    assert_eq!(report.relay, out.join(RELAY_BACKUP_FILE));
    assert_eq!(report.whatsapp, Some(out.join(WHATSAPP_BACKUP_FILE)));

    let relay_copy = SqlitePoolOptions::new()
        .connect_with(SqliteConnectOptions::new().filename(&report.relay))
        .await
        .unwrap();
    let (name,): (String,) = sqlx::query_as("SELECT name FROM sessions WHERE id = 'sess_bk'")
        .fetch_one(&relay_copy)
        .await
        .unwrap();
    assert_eq!(name, "backup-me");

    let wa_copy = SqlitePoolOptions::new()
        .connect_with(SqliteConnectOptions::new().filename(report.whatsapp.as_ref().unwrap()))
        .await
        .unwrap();
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM device WHERE id = 1")
        .fetch_one(&wa_copy)
        .await
        .unwrap();
    assert_eq!(n, 1);

    // Running again over the same directory replaces the files instead of failing.
    backup_databases(db.pool(), &wa_path, &out).await.unwrap();
}

#[tokio::test]
async fn backup_skips_missing_whatsapp_db_and_rejects_file_paths() {
    use softagon_relay::storage::backup::backup_databases;

    let dir = TempDir::new().unwrap();
    let cfg = SqliteConfig {
        relay_database_path: dir.path().join("relay.db"),
        whatsapp_database_path: dir.path().join("never-created.db"),
        busy_timeout_ms: 5000,
        journal_mode: JournalMode::Wal,
    };
    let db = Database::connect(&cfg).await.unwrap();

    let out = dir.path().join("bk");
    let report = backup_databases(db.pool(), &cfg.whatsapp_database_path, &out)
        .await
        .unwrap();
    assert!(report.whatsapp.is_none());
    assert!(!cfg.whatsapp_database_path.exists());

    let legacy_file_style = dir.path().join("old-style.db");
    assert!(
        backup_databases(db.pool(), &cfg.whatsapp_database_path, &legacy_file_style)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn pairing_links_survive_restart_and_store_only_token_hash() {
    use softagon_relay::core::pairing::{PairingLinkStore, hash_token};

    let dir = TempDir::new().unwrap();
    let cfg = SqliteConfig {
        relay_database_path: dir.path().join("relay.db"),
        whatsapp_database_path: dir.path().join("wa.db"),
        busy_timeout_ms: 5000,
        journal_mode: JournalMode::Wal,
    };
    let db = Database::connect(&cfg).await.unwrap();
    db.create_session("sess_pair", "main", "pairing", None)
        .await
        .unwrap();

    let link = PairingLinkStore::with_database(db.clone())
        .create("sess_pair", Some(600))
        .await;

    // Raw token is never written to SQLite, only its SHA-256.
    let (stored,): (String,) = sqlx::query_as("SELECT token_hash FROM pairing_links")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(stored, hash_token(&link.token));
    assert_ne!(stored, link.token);

    // A fresh store (simulated restart, e.g. Grok Bot computer woke up) still resolves it.
    let restarted = PairingLinkStore::with_database(db.clone());
    let found = restarted
        .get_valid(&link.token)
        .await
        .expect("link survives");
    assert_eq!(found.session_id, "sess_pair");
    assert_eq!(restarted.try_mark_reconnect(&link.token).await, Some(true));
    assert_eq!(restarted.try_mark_reconnect(&link.token).await, Some(false));
    assert!(restarted.get_valid("not-a-token").await.is_none());

    // Invalidation (e.g. after connect) removes it everywhere.
    restarted.invalidate(&link.token).await;
    assert!(
        PairingLinkStore::with_database(db.clone())
            .get_valid(&link.token)
            .await
            .is_none()
    );

    // Expired persisted links are rejected and cleaned up.
    let short = PairingLinkStore::with_database(db.clone())
        .create("sess_pair", Some(60))
        .await;
    sqlx::query("UPDATE pairing_links SET expires_at = '2000-01-01T00:00:00Z'")
        .execute(db.pool())
        .await
        .unwrap();
    assert!(
        PairingLinkStore::with_database(db.clone())
            .get_valid(&short.token)
            .await
            .is_none()
    );
    let (left,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM pairing_links")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(left, 0);
}

#[test]
fn binary_in_subfolder_does_not_inherit_parent_dotenv() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_softagon-relay");
    let parent = TempDir::new().unwrap();
    let sub = parent.path().join("sandbox-test");
    std::fs::create_dir_all(&sub).unwrap();

    // Parent directory holds a valid production-like .env
    std::fs::write(
        parent.path().join(".env"),
        "RELAY_API_KEY=parent-production-secret-key-0123456789\nAPP_PORT=19876\n",
    )
    .unwrap();

    // 1. Running inside subfolder WITHOUT its own .env must NOT inherit parent/.env
    let out = Command::new(bin)
        .arg("serve")
        .current_dir(&sub)
        .env_remove("RELAY_API_KEY")
        .env_remove("RELAY_API_KEY_FILE")
        .env_remove("RELAY_ENV_FILE")
        .output()
        .expect("failed to run softagon-relay binary");
    assert!(
        !out.status.success(),
        "binary in subfolder unexpectedly started by inheriting parent .env"
    );
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        combined.contains("RELAY_API_KEY"),
        "expected missing RELAY_API_KEY error when parent .env is ignored, got: {combined}"
    );

    // 2. Placing a local ./.env inside the subfolder IS loaded (proving CWD-only behavior)
    std::fs::write(sub.join(".env"), "RELAY_API_KEY=short\n").unwrap();
    let out_local = Command::new(bin)
        .arg("serve")
        .current_dir(&sub)
        .env_remove("RELAY_API_KEY")
        .env_remove("RELAY_API_KEY_FILE")
        .env_remove("RELAY_ENV_FILE")
        .output()
        .expect("failed to run softagon-relay binary with local .env");
    assert!(!out_local.status.success());
    let combined_local = format!(
        "{}{}",
        String::from_utf8_lossy(&out_local.stdout),
        String::from_utf8_lossy(&out_local.stderr)
    );
    assert!(
        combined_local.contains("16 characters") || combined_local.contains("too short"),
        "expected local ./.env short-key validation error, got: {combined_local}"
    );
}

#[tokio::test]
async fn sqlite_upgrade_from_legacy_schema_preserves_data_and_applies_new_migrations() {
    use sqlx::migrate::Migrator;
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
    use std::path::Path;

    let dir = TempDir::new().unwrap();
    let legacy_migrations = dir.path().join("legacy_migrations");
    std::fs::create_dir_all(&legacy_migrations).unwrap();

    // Simulate a production database created on an older release (0001..0004 only)
    let repo_migrations = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    for file in [
        "0001_initial.sql",
        "0002_mcp_audit.sql",
        "0003_session_status_reason.sql",
        "0004_webhook_auth_headers.sql",
    ] {
        std::fs::copy(repo_migrations.join(file), legacy_migrations.join(file)).unwrap();
    }

    let db_path = dir.path().join("relay.db");
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(
            SqliteConnectOptions::new()
                .filename(&db_path)
                .create_if_missing(true),
        )
        .await
        .unwrap();

    Migrator::new(legacy_migrations)
        .await
        .unwrap()
        .run(&pool)
        .await
        .unwrap();

    // Seed pre-upgrade production records (session, message, webhook)
    sqlx::query(
        "INSERT INTO sessions (id, name, status, created_at, updated_at) VALUES ('sess_legacy', 'prod', 'connected', '2026-11-28T10:00:00Z', '2026-11-28T10:00:00Z')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO messages (id, session_id, direction, chat_jid, message_type, text_body, status, metadata_json, created_at, updated_at) VALUES ('msg_legacy_1', 'sess_legacy', 'inbound', '5511999990001@s.whatsapp.net', 'text', 'Hello from v0.4.8', 'received', '{}', '2026-11-28T10:01:00Z', '2026-11-28T10:01:00Z')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO webhooks (id, url, secret, events_json, enabled, created_at, updated_at) VALUES ('wh_legacy', 'https://example.invalid/hook', 'sec_legacy', '[\"message.received\"]', 1, '2026-11-28T10:00:00Z', '2026-11-28T10:00:00Z')",
    )
    .execute(&pool)
    .await
    .unwrap();
    pool.close().await;

    // Upgrade via Database::connect (runs migrations 0005..0007 on top of legacy DB)
    let cfg = SqliteConfig {
        relay_database_path: db_path,
        whatsapp_database_path: dir.path().join("wa.db"),
        busy_timeout_ms: 5000,
        journal_mode: JournalMode::Wal,
    };
    let upgraded = Database::connect(&cfg).await.unwrap();

    // Verify legacy data survived intact
    let sess = upgraded.get_session("sess_legacy").await.unwrap().unwrap();
    assert_eq!(sess.name, "prod");
    let chats = upgraded.list_chats("sess_legacy", None, 10).await.unwrap();
    assert_eq!(chats.len(), 1);
    assert_eq!(chats[0].chat_jid, "5511999990001@s.whatsapp.net");
    assert_eq!(chats[0].archived, None);

    // Verify new chat_states migration (0007) works seamlessly with legacy rows
    upgraded
        .upsert_chat_archived("sess_legacy", "5511999990001@s.whatsapp.net", true)
        .await
        .unwrap();
    let chats_after = upgraded.list_chats("sess_legacy", None, 10).await.unwrap();
    assert_eq!(chats_after[0].archived, Some(true));
    let state = upgraded
        .get_chat_state("sess_legacy", "5511999990001@s.whatsapp.net")
        .await
        .unwrap()
        .unwrap();
    assert!(state.archived);
}

fn sha384_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha384};
    Sha384::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[tokio::test]
async fn released_migration_checksums_match_v0415_and_sqlite_history() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lock: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(manifest.join("migrations/released-checksums.json")).unwrap(),
    )
    .unwrap();
    let pinned = lock["migrations"].as_object().unwrap();

    for (name, expected) in pinned {
        let bytes = std::fs::read(manifest.join("migrations").join(name)).unwrap();
        assert!(
            !bytes.contains(&b'\r'),
            "{name} must use LF line endings so SQLx checksums stay stable"
        );
        assert_eq!(
            sha384_hex(&bytes),
            expected.as_str().unwrap(),
            "{name} was edited after release {}",
            lock["release"]
        );
    }

    let lf = std::fs::read(manifest.join("migrations/0001_initial.sql")).unwrap();
    let mut crlf = Vec::with_capacity(lf.len() * 2);
    for byte in lf {
        if byte == b'\n' {
            crlf.push(b'\r');
        }
        crlf.push(byte);
    }
    assert_ne!(
        sha384_hex(&crlf),
        pinned["0001_initial.sql"].as_str().unwrap(),
        "CRLF must change the SQLx checksum of migration 1"
    );

    let dir = TempDir::new().unwrap();
    let cfg = SqliteConfig {
        relay_database_path: dir.path().join("relay.db"),
        whatsapp_database_path: dir.path().join("wa.db"),
        busy_timeout_ms: 5000,
        journal_mode: JournalMode::Wal,
    };
    let db = Database::connect(&cfg).await.unwrap();
    let rows: Vec<(i64, Vec<u8>)> =
        sqlx::query_as("SELECT version, checksum FROM _sqlx_migrations ORDER BY version")
            .fetch_all(db.pool())
            .await
            .unwrap();

    for (name, expected) in pinned {
        let version: i64 = name.split('_').next().unwrap().parse().unwrap();
        let stored = rows
            .iter()
            .find(|(v, _)| *v == version)
            .unwrap_or_else(|| panic!("missing applied migration {version}"));
        let stored_hex: String = stored.1.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(&stored_hex, expected.as_str().unwrap(), "{name}");
    }
}
