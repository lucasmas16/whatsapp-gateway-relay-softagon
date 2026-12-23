# Using Softagon Relay with Grok Bot

**Softagon Relay** is designed to be the fastest, cleanest way to connect **WhatsApp** to **Grok Bot** on its persistent Linux cloud computer — with **zero Docker overhead**, **zero browser login friction**, **auto-renewing QR codes**, and **local persistence in `/workspace`**.

---

## Why Softagon Relay Fits Grok Bot Perfectly

| Grok Bot Concept | How Softagon Relay Adapts |
|---|---|
| **Computer & Apps** (`/workspace`) | Runs as a single native Rust binary (~32 MiB RAM) stored in `/workspace/softagon-relay/` — no Chromium, Node.js, PostgreSQL, or Redis. |
| **Zero-Login QR Pairing** | `create_pairing_link` (`POST /v1/sessions/{id}/pair-link`) opens `http://127.0.0.1:8080/pair/<token>` directly in Chrome **without asking for `RELAY_API_KEY`**. |
| **10-Minute Auto-Renewing QR** | WhatsApp rotates QR tokens every ~20–60s. Our `/pair/<token>` page automatically renews expired QR cycles for up to **10 minutes** so you never hit a dead QR screen. |
| **8-Character Code Fallback** | If you don't have a camera handy, `/pair/<token>` and MCP `request_pair_code` also support WhatsApp's native 8-character phone pairing code. |
| **Files & Results** | Download `qr.png` (`/pair/<token>/qr.png`) or save voice-note transcriptions and chat reports to `/workspace/softagon-relay/results/` for clean handoffs across bots. |
| **Multi-Bot Shared Computer** | One `softagon-relay serve` process owns the WhatsApp WebSocket and SQLite DB; multiple Grok Bots connect safely via REST (`127.0.0.1:8080`) or MCP Streamable HTTP (`127.0.0.1:8091/mcp`). |
| **Direct Routine Webhooks** | `POST /v1/webhooks` supports `bearer_token` (or custom auth headers) out of the box, emits `sender_name`, `sender_phone`, `from_me` phone replies, media fields (`mime_type`, `filename`, `size`, `media_id`, `caption`), and `chat.archived` updates, suppresses history-sync floods, and stops retrying on `401`/`403`. Default events are `message.received`, `message.sent`, and `session.disconnected`; subscribe to `message.transcription.completed` / `message.transcription.failed` (or `*`) to receive local Whisper transcripts, including self-chat voice notes (`chat_jid`, `from_me`, `source`). |
| **Chat Archiving (`v0.4.14+`)** | Archive or unarchive 1:1 and group chats via `POST /v1/sessions/{id}/chats/archive` or MCP `archive_chat`, and inspect persisted archive state via `GET /v1/sessions/{id}/chats` or `GET /v1/sessions/{id}/chats/{chat_jid}/archive`. |
| **Read-only history for remote agents** | List chats and read persisted history over authenticated REST (`GET /v1/sessions/{id}/chats`, `GET /v1/sessions/{id}/chats/{chat_jid}/messages`, `GET /v1/sessions/{id}/messages/search?q=`). Same data as MCP `list_chats` / `get_chat_messages` / `search_messages`. MCP HTTP remains loopback-only. |

---

## 1. Quick Install on Your Grok Bot Computer

Run inside your Grok Bot's terminal (installs into `/workspace/softagon-relay` so data persists across tasks):

```bash
curl -fsSL https://raw.githubusercontent.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/main/integrations/grok-bot/setup.sh -o /tmp/setup-relay.sh
curl -fsSL https://raw.githubusercontent.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/main/integrations/grok-bot/ensure-running.sh -o /tmp/ensure-running.sh
chmod +x /tmp/setup-relay.sh /tmp/ensure-running.sh
/tmp/setup-relay.sh
```

---

## 2. Pair WhatsApp in 10 Seconds (QR Code First, Zero Login)

Ask your Grok Bot to run (or call via MCP `create_session` + `create_pairing_link`):

```bash
source /workspace/softagon-relay/.env
SESS_ID=$(curl -fsS -X POST http://127.0.0.1:8080/v1/sessions \
  -H "Authorization: Bearer $RELAY_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"name":"grok-bot-whatsapp"}' | jq -r '.id')

curl -fsS -X POST "http://127.0.0.1:8080/v1/sessions/${SESS_ID}/pair-link" \
  -H "Authorization: Bearer $RELAY_API_KEY"
```

Open the returned `http://127.0.0.1:8080/pair/<token>` directly in Chrome on the Grok Bot computer:
- **No login screen, no pasting `RELAY_API_KEY`.**
- Point your phone (**WhatsApp → Linked devices → Link a device**) at the QR code on your computer screen.
- If you take more than 1 minute, the page **automatically generates a fresh QR cycle** until paired (up to 10 minutes).
- Once connected, the temporary token is **invalidated immediately**.

---

## 3. Ready-to-Use Grok Bot Template (1-Click Import)

- **1-Click Import on xAI:** **[Add Softagon Relay to Grok Bot](https://x.ai/bot/Xe4LpCGaepuE-J2BYH363)**
- **Manual copy:** [`integrations/grok-bot/TEMPLATE.md`](../integrations/grok-bot/TEMPLATE.md) — follows xAI's *"Recipe, Not a Meal"* guideline (zero personal secrets or hardcoded keys).

---

## 4. Persistence, Updates & Troubleshooting

- **After `Settings → Computer → Update Bot's Computer`:** background processes may restart, while `/workspace/softagon-relay/data/` persists. Run `/workspace/softagon-relay/ensure-running.sh` — Relay starts back up and restores your WhatsApp session automatically without re-scanning a QR code.
- **Avoid `Reset Computer`** unless necessary: resetting wipes `/workspace`, which would delete `/workspace/softagon-relay/data/` and require re-pairing WhatsApp.
- **Multiple Grok Bots on the same account:** all your bots share `/workspace` and `127.0.0.1`. Keep a **single** `softagon-relay serve` running (via `ensure-running.sh`) and let every bot talk to it over `http://127.0.0.1:8080/v1/*` or MCP Streamable HTTP `http://127.0.0.1:8091/mcp`.
- **⚠️ Never run a test copy against the live `/workspace/softagon-relay` data:** when `RELAY_ENV_FILE` is unset, Relay loads only `./.env` in the current working directory (it does not walk parent directories). A second process that still points at the production `DATA_DIR` can take over the live WhatsApp WebSocket (`conflict=replaced`), even if `/v1/health` still reports connected. Always isolate test instances with an explicit `RELAY_ENV_FILE` and separate `DATA_DIR` / ports.
- **Check logs:** `tail -n 50 /workspace/softagon-relay/relay.log`

---

## 5. Computer Hibernation (`Asleep`), Business Hours & 24/7 Production

Grok Bot's persistent Linux computer automatically enters **`Asleep / Hibernated`** after a few minutes without active bot or app activity (background processes such as `softagon-relay serve` do **not** prevent hibernation). When the computer wakes up, Softagon Relay detects the paused socket on the first tick and reconnects automatically in ~2 seconds, recovering queued messages via WhatsApp resume — however, messages received while asleep may arrive with a delay.

Choose the operating mode that matches your workload:

| Mode | Best For | How to Configure |
|---|---|---|
| **A. Business-Hours Keep-Warm (Inside Grok Bot Computer)** | Testing, personal workflows, or daytime store support | Create a lightweight **"Softagon Relay watchdog"** Routine running **every 5 minutes** during business hours only (e.g., cron `*/5 8-17 * * 1-5` for Mon–Fri `08:00–18:00` in your time zone — 10-minute intervals can leave hibernation gaps since the computer sleeps after a few minutes idle). It checks `GET http://127.0.0.1:8080/v1/health` first (reusing an already-running Relay), calls `ensure-running.sh` only if needed, and stays silent unless Relay fails to start or WhatsApp unlinks. This uses only **12 executions/hour** (leaving ~188/hour free inside the 200/hour quota). Full copy-paste prompt in [`integrations/grok-bot/TEMPLATE.md`](../integrations/grok-bot/TEMPLATE.md#routine-softagon-relay-watchdog). |
| **B. True 24/7 Always-On (External VPS + Grok Bot Routine Webhook)** | Continuous 24/7 customer support, zero sleep delays | Run **Softagon Relay** outside Grok Bot on any tiny Linux VPS or local server via Docker (**~32 MiB RAM**, zero external databases) behind HTTPS, and register your **Grok Bot Routine** URL as a webhook (`bearer_token` + `WEBHOOK_COALESCE_SECONDS=4`). Relay stays connected 24/7, transcribes voice notes locally, and **wakes Grok Bot automatically** whenever a real customer message arrives. |
