# Softagon Relay — Self-Hosted WhatsApp API Gateway & Local MCP Server in Rust

**Softagon Relay** (`softagon/relay`) is an open-source, self-hosted **WhatsApp Web HTTP API gateway, 10-language embedded Web Console, and native MCP Server** built in **Rust** by **[Softagon Sistemas](https://softagon.com.br)**. It runs as a single **~55 MB Docker container** with embedded **SQLite (WAL)**, optional **S3-compatible media storage** (AWS S3, Cloudflare R2, MinIO), **HMAC-SHA256 signed webhooks** with persistent outbox retries, **OpenAPI 3.2.1** (`/openapi.json`, `/openapi.yaml`, `/docs`), and **offline multilingual voice-note transcription** powered by `whisper.cpp`.

- **Docker Image:** `softagon/relay:latest` (`linux/amd64`, non-root UID `10001`)
- **Project Website & AI Install Prompt:** https://relay.softagon.app · [`llms.txt`](https://relay.softagon.app/llms.txt) · [`llms-full.txt`](https://relay.softagon.app/llms-full.txt) · [`index.md`](https://relay.softagon.app/index.md)
- **Company Website & Contact:** https://softagon.com.br
- **Source Code & Changelog (GitHub):** https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon · [CHANGELOG.md](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/CHANGELOG.md)
- **User Documentation (with screenshots):** [Português (BR)](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/pt-BR/README.md) · [English](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/en/README.md) · [Español](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/es/README.md) · [Français](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/fr/README.md) · [Bahasa Indonesia](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/id/README.md) · [Basa Betawi](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/bew/README.md) · [Basa Sunda](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/su/README.md) · [Basa Jawa](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/jv/README.md) · [Hata Batak Toba](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/bbc/README.md) · [Bahasa Melayu](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/ms/README.md)
- **Native Binaries (No Docker / AI Sandboxes):** prebuilt **`linux-x86_64`** & **`linux-arm64`** (`.tar.gz` + `.sha256`, with Whisper & Web Console embedded) on [GitHub Releases](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/releases) · [Native Binary & AI Sandboxes Guide](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/native-and-sandboxes.md)
- **Grok Bot Integration & 1-Click Template:** [Add to Grok Bot (1-Click Template)](https://x.ai/bot/Xe4LpCGaepuE-J2BYH363) · [Grok Bot Guide](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/grok-bot.md) · [`TEMPLATE.md`](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/integrations/grok-bot/TEMPLATE.md) (zero-login `/pair/{token}` auto-renewing QR pairing, Bearer webhooks, `@lid` resolution, `mark_read`, and `/workspace` persistence)
- **Web Console & Contracts:** `/console` (or `/manager`) · Interactive API Reference (`/console/api`) & **MCP Server Reference (`/console/mcp`, 30 tools)** · OpenAPI 3.2.1 (`/openapi.json` & `/openapi.yaml`) · Scalar Interactive Docs (`/docs`)
- **License:** Apache-2.0

---

## Quick Start (One-Line Docker Run)

```bash
KEY="$(openssl rand -hex 32)" && echo "RELAY_API_KEY=$KEY" && docker run -d --name softagon-relay --restart unless-stopped -p 127.0.0.1:8080:8080 -v relay-data:/data -e RELAY_API_KEY="$KEY" softagon/relay:latest
```

> Binds to `127.0.0.1:8080` and generates a random 256-bit key. Known placeholder keys and keys shorter than 16 characters are rejected at startup.

Open **`http://localhost:8080/console`** and sign in with the printed `RELAY_API_KEY`, or check health:

```bash
curl http://localhost:8080/v1/health
```

---

## Measured Container Footprint & 8-Hour Production Soak Test

Measured across **8 continuous hours** of real production traffic (**2026-11-27/28**, 16 checkpoints every 30 min, `linux/amd64`, `--features whisper`, 1 real WhatsApp account connected) using `docker stats --no-stream` on Docker 29.1.3 / Linux (`x86_64`):

| Metric | Measured Result (8h Continuous) | Notes |
|---|---|---|
| **Image Size (`linux/amd64`)** | **~55 MB compressed (Docker Hub)** | Rust binary, Vue 3 Console, SQLite, S3 client, Opus decoder, `rmcp`, and `whisper.cpp` |
| **Boot / Idle (0 paired sessions)** | **~4–5 MiB RAM** | Right after startup, before pairing any WhatsApp session |
| **Steady-State RAM (1 active session, 8h)** | **31.7–32.1 MiB RAM · 0.04%–0.19% CPU** | Reclaimed below initial 48 MiB baseline after Whisper idle unload — **zero memory leak** |
| **Peak RAM (Whisper `base` active)** | **286.4 MiB RAM** | Lazy-loaded on voice note, auto-unloaded after `180s` idle back to **~32 MiB** |
| **Signed Webhooks Delivered (Bearer + HMAC)** | **1,083 (`0` errors)** | `0` auth failures, `0` `status@broadcast` leaks, `100%` (`127/127`) `@lid` → phone resolution |
| **Offline Voice-Note Transcription (CPU)** | **100% (`5/5` completed)** | Pure-Rust OGG/Opus decode + `whisper.cpp` `base`, up to **4.5× faster than real-time** |
| **Critical Errors (`ERROR`) in 8h** | **`0`** | External databases required: **0** (embedded SQLite WAL; S3/R2/MinIO optional) |

---

## Hardened `compose.yaml` (Recommended for Production)

```yaml
services:
  relay:
    image: softagon/relay:0.5.0
    container_name: softagon-relay
    restart: unless-stopped
    ports:
      - "127.0.0.1:8080:8080"
    volumes:
      - relay-data:/data
    environment:
      RELAY_API_KEY: "${RELAY_API_KEY:?Generate with: openssl rand -hex 32}"
      RUST_LOG: "info"
      DOCS_ENABLED: "true"
      DOCS_PUBLIC: "false"
      MEDIA_STORAGE: "local"
      TRANSCRIPTION_ENABLED: "true"
      TRANSCRIPTION_MODEL: "base"
      TRANSCRIPTION_LANGUAGE: "auto"
      TRANSCRIPTION_PRELOAD: "false"
      TRANSCRIPTION_IDLE_UNLOAD_SECONDS: "180"
    read_only: true
    tmpfs:
      - /tmp:size=128m,noexec,nosuid
    security_opt:
      - no-new-privileges:true
    cap_drop:
      - ALL

volumes:
  relay-data:
```

> **Permissions note:** The container runs as non-root user `relay` (UID `10001`). Named Docker volumes work automatically. If you use a host bind mount, make sure UID `10001` has write permissions on `/data`.

---

## Supported Tags

| Tag | Architecture | Description |
|---|---|---|
| `latest` | `linux/amd64` | Latest stable release (`0.5.0`) |
| `0.5` | `linux/amd64` | Latest `0.5.x` release |
| `0.5.0` | `linux/amd64` | Media metadata on `message.received` / `message.sent` (`mime_type`, `filename`, `size`, `media_id`, `caption`); self-chat Whisper queue plus `chat_jid` / `from_me` / `source` on transcription webhooks; authenticated read-only `GET /v1/sessions/{id}/chats/{chat_jid}/messages` and `GET /v1/sessions/{id}/messages/search` |
| `0.4` | `linux/amd64` | Latest `0.4.x` release |
| `0.4.15` | `linux/amd64` | Persisted chat archive state (`GET /v1/sessions/{id}/chats/{chat_jid}/archive`, `GET /v1/sessions/{id}/chats`, `archived` in MCP `list_chats`), CWD-only `.env` loading (prevents `conflict=replaced` parent `.env` hijack), automated MCP/webhook parity CI checks, Console `30` MCP count fix & updated OpenAPI/Grok Bot/`llms.txt`/E2E |
| `0.4.14` | `linux/amd64` | Archive & unarchive WhatsApp chats via App State Sync (`POST /v1/sessions/{id}/chats/archive`, MCP `archive_chat` — 30 tools, webhook `chat.archived` — 12 event types) + 10-locale Console & docs parity |
| `0.4.13` | `linux/amd64` | Automated `linux-x86_64` & `linux-arm64` native binary releases (with Whisper & Console), `RELAY_API_KEY_FILE` (`chmod 600`/Docker secrets) & `RELAY_ENV_FILE`, portable `GGML_NATIVE=OFF` Whisper build, stripped release binary, and AI Sandboxes / no-Docker guide |
| `0.4.12` | `linux/amd64` | Native Bahasa Melayu (`ms`) UI & docs review by `@caseylee-TC` (PR #13), Console MCP default port fix (`8081` → `8091`), API sidebar `MCP (29)` wrap fix, and refreshed 10-locale docs + 70 screenshots & `demo.gif` |
| `0.4.11` | `linux/amd64` | Full live validation of the `whatsapp-rust 0.8.0` upgrade (94 REST + 29 MCP checks, real `0.7 → 0.8` session migration, restart persistence); restores participants in `list_groups` |
| `0.4.10` | `linux/amd64` | Upgrade to `whatsapp-rust 0.8.0` fixing WhatsApp Business / hosted-account QR pairing (`401 signature-mismatch` / `516 device removed`, upstream `#1439`), clean post-pairing contact sync (no spurious `CriticalUnblockLow` warning), dedicated Console `/mcp` documentation with all 29 tools & copyable configs, and localized Whisper status badges |
| `0.4.9` | `linux/amd64` | Reliable QR & 8-character pair-code linking (wait for Noise socket, evict expired/disconnected QR cache, zombie-bot guard & auto-retry), localized protocol errors in all 10 Console languages + `/pair/{token}`, and live `v0.4.9` version badge across `/v1/health`, TopBar (mobile + desktop), footer & pairing screens |
| `0.4.8` | `linux/amd64` | Persistent `/pair/{token}` links across restarts (SHA-256 hash only + security headers), upfront webhook custom auth header validation, real `User-Agent` version, `SQLITE_BUSY_TIMEOUT_MS=15000` default, reproducible `npm ci` Docker build & GitHub Actions CI |
| `0.4.7` | `linux/amd64` | Dual-database `softagon-relay backup` (`relay.db` + `whatsapp-sessions.db`), all 11 webhook events in Console & OpenAPI, loopback `compose.yaml`, `malloc_trim` Whisper memory reclamation & `to`/`chat_jid` aliases |
| `0.4.5` | `linux/amd64` | `softagon_relay_session_reconnects_total` metric, explicit media-retention cleanup logs |
| `0.4.4` | `linux/amd64` | Fix `patch version mismatch` on `sync_contacts` for previously paired sessions |
| `0.4.3` | `linux/amd64` | Automatic full address-book sync and contacts backfill for existing sessions, `POST /v1/sessions/{id}/contacts/sync` + MCP `sync_contacts` |
| `0.4.2` | `linux/amd64` | Persistent contacts directory (`contacts` table), `list_contacts`, `save_contact`, address-book `full_name` resolution |
| `0.4.1` | `linux/amd64` | Webhook burst coalescing (`WEBHOOK_COALESCE_SECONDS`), `session.disconnected` alerts, presence subscribe, clean `list_chats`, `quoted.text` SQLite fallback, legacy `@lid` migration |
| `0.4.0` | `linux/amd64` | Interactive messaging (replies, reactions, presence, voice notes, stickers, locations, contacts, edit/revoke), groups & contacts discovery, media download/retention, `429 Retry-After`, `softagon-relay backup`, Prometheus `/v1/metrics` |
| `0.3` | `linux/amd64` | Latest `0.3.x` release (`0.3.12`) |
| `0.3.12` | `linux/amd64` | Retroactive `@lid` ↔ phone history unification in `get_chat_messages`, outbound `@lid` canonicalization, `quoted.text` media fallbacks (`[audio]`/`[image]`/`[sticker]`), dynamic `softagon-relay.service` generation in `setup.sh` |
| `0.3.11` | `linux/amd64` | Unify `@lid` ↔ phone chat history, preserve media messages on download failure, default webhook events, filter `@newsletter`, eliminate `SQLITE_BUSY`, updated MCP instructions, systemd service & Open Web Console CTA |
| `0.3.10` | `linux/amd64` | Ignore `status@broadcast` noise, `quoted` + `is_group` + real `created_at` timestamps, live status in `GET /v1/sessions/{id}`, phone/JID on `Connected`, `chat.presence` events |
| `0.3.9` | `linux/amd64` | Browser auto-language detection on `/pair/{token}`, clean credential wipe when reconnecting `logged_out` sessions, hidden broken-image fix |
| `0.3.8` | `linux/amd64` | Complete Grok Bot kit: `mark_read`, `get_contact` (`@lid` resolution), `media_url` + MCP `send_media_message`, live `/v1/health`, 10-locale docs |
| `0.3.7` | `linux/amd64` | Zero-login `/pair/{token}` auto-renewing QR, `qr.png`, 8-character pairing code, webhook `bearer_token`/custom auth, `sender_name`, `from_me` phone sync, `is_history_sync` suppression |
| `0.3.6` | `linux/amd64` | Chrome Modern Web Guidance & WebMCP (`document.modelContext` + declarative agentic forms), `--version` CLI flag |

Older tags (`0.1.0`–`0.3.5`) remain available on Docker Hub; see [CHANGELOG.md](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/CHANGELOG.md).

> *Multi-arch note:* Prebuilt images currently target `linux/amd64`. `linux/arm64` builds are on our roadmap.

---

## REST API (`/v1`) & Native MCP Server

All `/v1/*` routes except `GET /v1/health` require `Authorization: Bearer <RELAY_API_KEY>`:

| Method | Endpoint | Purpose |
|---|---|---|
| `GET` | `/v1/health` | Public liveness & readiness probe |
| `GET` / `POST` | `/v1/sessions` | List or create WhatsApp sessions |
| `GET` / `DELETE` | `/v1/sessions/{session_id}` | Get metadata or delete disconnected session (`409` if connected) |
| `GET` | `/v1/sessions/{session_id}/qr` · `/qr.svg` | Get pairing QR code (JSON or SVG) |
| `GET` | `/v1/sessions/{session_id}/status` | Get live connection state |
| `POST` | `/v1/sessions/{session_id}/reconnect` | Restart and start a fresh QR cycle |
| `POST` | `/v1/sessions/{session_id}/logout` | Disconnect and unlink device |
| `POST` | `/v1/sessions/{session_id}/messages/text` | Send text message (supports `Idempotency-Key` & BR/MX/AR mobile resolution) |
| `POST` | `/v1/sessions/{session_id}/messages/media` | Send image, video, audio, or document |
| `GET` | `/v1/messages/{message_id}` | Retrieve message status & metadata |
| `GET` | `/v1/sessions/{session_id}/chats` | List conversations (read-only; includes persisted `archived` state) |
| `GET` | `/v1/sessions/{session_id}/chats/{chat_jid}/messages` | Read persisted chat history (read-only; MCP `get_chat_messages`) |
| `GET` | `/v1/sessions/{session_id}/messages/search` | Search persisted messages (read-only; MCP `search_messages`) |
| `GET` / `POST` | `/v1/messages/{message_id}/transcription` | Fetch or retry voice-note transcription |
| `GET` / `POST` | `/v1/webhooks` | List or create webhook subscriptions |
| `GET` / `PATCH` / `DELETE` | `/v1/webhooks/{webhook_id}` | Inspect, update, or remove a webhook |
| `GET` | `/v1/sessions/{session_id}/qr.png` | Pairing QR as PNG |
| `POST` | `/v1/sessions/{session_id}/pair-link` | Create a zero-login `/pair/{token}` page (default TTL 600 s) |
| `POST` | `/v1/sessions/{session_id}/pair-code` | Request the 8-character phone pairing code |
| `POST` | `/v1/sessions/{session_id}/messages/reaction` | Send or remove a reaction |
| `POST` | `/v1/sessions/{session_id}/messages/location` · `/messages/contact` | Send a location pin or a contact card |
| `PATCH` / `DELETE` | `/v1/sessions/{session_id}/messages/{message_id}` | Edit a sent text message / revoke for everyone |
| `POST` | `/v1/sessions/{session_id}/chats/read` · `/chats/presence` · `/chats/archive` | Mark as read / send typing-recording presence / archive or unarchive chat |
| `GET` | `/v1/sessions/{session_id}/contacts` | Search the persistent contacts directory |
| `POST` | `/v1/sessions/{session_id}/contacts/sync` · `/contacts/check` | Sync the phone address book / check numbers on WhatsApp |
| `GET` / `PUT` | `/v1/sessions/{session_id}/contacts/{jid}` | Resolve a contact (`@lid` ↔ phone) / save or rename it |
| `GET` | `/v1/sessions/{session_id}/contacts/{jid}/profile-picture` | Contact or group profile picture URL |
| `POST` | `/v1/sessions/{session_id}/contacts/{jid}/presence-subscribe` | Subscribe to a contact's presence |
| `GET` | `/v1/sessions/{session_id}/groups` · `/groups/{group_jid}` | List groups / group details |
| `GET` | `/v1/media/{media_id}` | Download stored media |
| `GET` | `/v1/metrics` | Prometheus metrics (Bearer auth) |
| `GET` | `/docs` · `/openapi.json` · `/openapi.yaml` | Scalar API Reference & OpenAPI 3.2.1 spec (JSON/YAML) |

### Local MCP Server & Grok Bot Template
- **STDIO (default local mode):** `softagon-relay mcp --stdio` (logs routed to `stderr`)
- **Streamable HTTP:** `softagon-relay mcp --http` or `MCP_HTTP_ENABLED=true` (binds to `127.0.0.1:8091/mcp` by default; in Docker behind `-p 127.0.0.1:8091:8091`, opt in with `MCP_HTTP_HOST=0.0.0.0` + `MCP_ALLOW_CONTAINER_BIND=true`; always enforces loopback `Host`/`Origin` validation, Bearer auth, destructive tools blocked by default, and SQLite audit in `mcp_audit_log`).
- **Grok Bot Turnkey Template:** import in 1 click via **[Add to Grok Bot (`x.ai/bot/Xe4LpCGaepuE-J2BYH363`)](https://x.ai/bot/Xe4LpCGaepuE-J2BYH363)** (or copy [`TEMPLATE.md`](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/integrations/grok-bot/TEMPLATE.md)) and follow the **[Grok Bot Guide](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/grok-bot.md)** for zero-login `/pair/{token}` QR pairing, `bearer_token` routine webhooks, `get_contact` (`@lid` resolution), `mark_read`, and `send_media_message` (`media_url` or base64).

---

## Environment Variables

| Variable | Default | Description |
|---|---|---|
| `RELAY_API_KEY` | *(required unless `RELAY_API_KEY_FILE` is set)* | Bearer API key. Startup fails if empty, shorter than 16 characters, a known placeholder, or an unexpanded `${…}`/`<…>` template. Generate with `openssl rand -hex 32`. |
| `RELAY_API_KEY_FILE` | *(optional)* | Read `RELAY_API_KEY` from a `chmod 600` file or Docker secret (e.g., `/run/secrets/relay_api_key`). Takes effect when `RELAY_API_KEY` is unset; faces the same strength checks. |
| `RELAY_ENV_FILE` | *(optional)* | Load `.env` variables from an explicit path outside the current working directory (process env vars take precedence). |
| `APP_HOST` / `APP_PORT` | `0.0.0.0` / `8080` | Bind host and port |
| `RUST_LOG` | `info` | Structured JSON log level (`error`, `warn`, `info`, `debug`) |
| `DATA_DIR` | `/data` | Persistent volume root |
| `DOCS_ENABLED` / `DOCS_PUBLIC` | `true` / `false` | Controls `/docs`, `/openapi.json`, and `/openapi.yaml` availability & auth |
| `MEDIA_MAX_UPLOAD_BYTES` | `26214400` | Max upload size (25 MiB) |
| `SESSION_RATE_LIMIT_PER_MINUTE` | `60` | Per-session outbound message rate limit |
| `SQLITE_JOURNAL_MODE` / `SQLITE_BUSY_TIMEOUT_MS` | `wal` / `15000` | SQLite WAL & lock timeout (minimum 15000) (use local disk, not NFS) |
| `MEDIA_STORAGE` | `local` | `local` (`/data/media`) or `s3` (AWS S3, Cloudflare R2, MinIO) |
| `S3_ENDPOINT_URL`, `S3_REGION`, `S3_BUCKET`, `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY`, `S3_PREFIX` | `auto`, `softagon-relay/` | S3-compatible object storage settings (used when `MEDIA_STORAGE=s3`) |
| `TRANSCRIPTION_ENABLED` / `TRANSCRIPTION_MODEL` / `TRANSCRIPTION_LANGUAGE` | `true` / `base` / `auto` | Offline Whisper transcription settings (`tiny`, `base`, `small`, `medium`, `large`) |
| `TRANSCRIPTION_PRELOAD` / `TRANSCRIPTION_IDLE_UNLOAD_SECONDS` | `false` / `180` | Lazy-load on first audio and unload after idle timeout |
| `WEBHOOK_DELIVERY_TIMEOUT_SECONDS` / `WEBHOOK_MAX_ATTEMPTS` / `WEBHOOK_BACKOFF_BASE_SECONDS` | `10` / `8` / `2` | Webhook HTTP timeout and retry backoff policy |
| `MCP_HTTP_ENABLED` / `MCP_HTTP_HOST` / `MCP_HTTP_PORT` | `false` / `127.0.0.1` / `8091` | Enable local MCP Streamable HTTP server (`/mcp`, loopback-only by default) |
| `MCP_ALLOW_CONTAINER_BIND` / `MCP_ALLOW_DESTRUCTIVE` / `MCP_ALLOWED_ORIGINS` | `false` / `false` / *(loopback)* | Opt in to `0.0.0.0` bind inside Docker behind `-p 127.0.0.1:8091:8091`, destructive tools, and extra Origins |
| `MCP_RESTORE_SESSIONS` | `false` | Only for **standalone** `mcp --stdio` (no `serve` container on the same `/data`): reconnect persisted WhatsApp sessions. Never enable while another server uses the same volume. |
| `RELAY_DATABASE_PATH` / `WHATSAPP_DATABASE_PATH` | `$DATA_DIR/relay.db` / `$DATA_DIR/whatsapp-sessions.db` | SQLite files for Relay state and WhatsApp session keys |
| `MEDIA_LOCAL_PATH` | `$DATA_DIR/media` | Local media directory (when `MEDIA_STORAGE=local`) |
| `MEDIA_RETENTION_DAYS` | `0` | Hourly purge of media older than N days (`0` = keep forever) |
| `TRANSCRIPTION_ENGINE` / `TRANSCRIPTION_MODEL_DIR` | `whisper` / `$DATA_DIR/models` | Transcription engine (only `whisper`) and model download directory |
| `TRANSCRIPTION_THREADS` / `TRANSCRIPTION_WORKERS` / `TRANSCRIPTION_MAX_QUEUE` | `1` / `1` / `20` | Whisper CPU threads, parallel workers, and queue limit |
| `TRANSCRIPTION_TIMEOUT_SECONDS` / `TRANSCRIPTION_DELETE_TEMP_AUDIO` | `180` / `true` | Per-job timeout and temp-audio cleanup |
| `TRANSCRIPTION_INLINE_WAIT_SECONDS` | `0` | Optional wait so `message.received` can include the transcription inline |
| `WEBHOOK_COALESCE_SECONDS` | `0` | Per-chat debounce that merges rapid inbound messages into one `message.received` (`4` in the Grok Bot kit; `0` = immediate) |

---

## Backups

```bash
docker exec softagon-relay softagon-relay backup /data/backups/manual
docker cp softagon-relay:/data/backups/manual ./relay-backup
```

`backup [dir]` writes a WAL-safe snapshot of **both** `relay.db` and `whatsapp-sessions.db` (WhatsApp Web encryption keys, files created `0600`) into the directory (default `$DATA_DIR/backup-<timestamp>/`). Store the copy encrypted.

---

## Frequently Asked Questions (FAQ)

- **Why Rust instead of Chromium / Puppeteer / Node.js?** Softagon Relay talks directly to WhatsApp Web over WebSocket (`whatsapp-rust`), keeping steady-state usage at **~32 MiB RAM** (31.7–32.1 MiB measured over 8 h) and **~55 MB** compressed Docker image size with zero external databases (PostgreSQL/Redis/RabbitMQ) or FFmpeg.
- **Which languages are supported?** The embedded `/console` UI and visual docs support **10 languages**: Português (`pt-BR`), English (`en`), Español (`es`), Français (`fr`), Bahasa Indonesia (`id`), Basa Betawi (`bew` — Jakarta & Bekasi), Basa Sunda (`su` — Bandung & Bekasi), Basa Jawa (`jv` — Surabaya), Hata Batak Toba (`bbc` — Medan), and Bahasa Melayu (`ms` — Medan).
- **Can I connect AI agents (Claude Desktop, Cursor, Antigravity) or n8n?** Yes — use the built-in **MCP Server** (`mcp --stdio` or Streamable HTTP `/mcp`) for local AI agents, **WebMCP** (`document.modelContext` + declarative forms in `/console`) for browser-based AI agents, and the `/v1` HTTP API + `/openapi.json` + HMAC-SHA256 signed webhooks for n8n and custom apps.

---

## Transparency, Roadmap & Disclaimer

- **AI-assisted development:** Softagon Relay is developed with AI-assisted coding under human architecture, review, security design, and live testing against real WhatsApp accounts.
- **Roadmap:** Native **Tauri Desktop app** (Windows, Linux, macOS) + **`linux/arm64`** Docker images. Want these sooner? Open an issue on GitHub: https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/issues/new
- **Unofficial project:** Softagon Relay is an independent open-source project built on `whatsapp-rust` and is not affiliated with, authorized by, or endorsed by Meta or WhatsApp. Always deploy behind TLS and protect backups of `/data`.
