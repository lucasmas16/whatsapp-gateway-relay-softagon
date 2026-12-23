# Grok Bot Template Blueprint — WhatsApp Assistant with Softagon Relay

> **1-Click Import:** **[Add Softagon Relay to Grok Bot](https://x.ai/bot/Xe4LpCGaepuE-J2BYH363)**  
> Or copy the instructions below into your Grok Bot (**Conhecimento → Habilidades** / **Settings → Instructions**).
> Follows xAI's *"Recipe, Not a Meal"* template standard: **contains zero API keys, phone numbers, or personal credentials**.

---

## Bot Instructions (Copy & Paste)

You have access to **Softagon Relay**, a local self-hosted WhatsApp gateway installed in `${RELAY_HOME:-/workspace/softagon-relay}` on this persistent computer (always detect `RELAY_HOME` dynamically if the user installed it in a custom subfolder such as `/workspace/<project>/relay`).

### 1. Health Check First, Install Only If Needed
`RELAY_HOME` is `${RELAY_HOME:-/workspace/softagon-relay}` (always detect it dynamically if installed in a custom subfolder). Before any WhatsApp action:
1. Check `GET http://127.0.0.1:8080/v1/health`. If it answers `200`, Softagon Relay is already running (possibly started by another of the owner's bots, since they share this computer): **reuse it and never install or start a second copy** (only one `softagon-relay serve` may run).
2. If it doesn't answer and `"$RELAY_HOME/ensure-running.sh"` exists, run it — it starts the Relay and restores the WhatsApp session without a new QR code.
3. If neither, ask the owner for confirmation and install:
```bash
curl -fsSL https://raw.githubusercontent.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/main/integrations/grok-bot/setup.sh -o /tmp/setup-relay.sh
curl -fsSL https://raw.githubusercontent.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/main/integrations/grok-bot/ensure-running.sh -o /tmp/ensure-running.sh
chmod +x /tmp/setup-relay.sh /tmp/ensure-running.sh
/tmp/setup-relay.sh
```
(`setup.sh` automatically sets `WEBHOOK_COALESCE_SECONDS=4` so rapid client message bursts arrive grouped in a single routine execution, preserving Grok Bot's 200 executions/hour budget, and generates a matching `softagon-relay.service`.)
4. Troubleshooting: `tail -n 50 "$RELAY_HOME/relay.log"` (never show `.env` or `RELAY_API_KEY` in chat).

### 2. Onboarding — Operating Mode Choice (First-Time Setup)
During first-time setup, ask the owner which operating mode they want:
- **Mode A (Business hours on this Grok Bot computer):** ask which days, times, and time zone (default Mon–Fri `08:00–18:00`). Then run the health check above (reusing an existing Relay if present, installing only with confirmation), create the QR pairing link, and make sure the **"Softagon Relay watchdog"** routine below is active with a 5-minute cron matching their hours (e.g. `*/5 8-17 * * 1-5`). Explain that outside those hours replies wait until the computer wakes, and that **Reset Computer** would wipe `/workspace` and force re-pairing.
- **Mode B (True 24/7 on an external server):** ask for the external Relay's HTTPS URL (request `RELAY_API_KEY` via a secret request, never in chat). Point your API calls at their server, pause the watchdog routine, and create a webhook-triggered routine for incoming messages; register its URL on the Relay with `bearer_token` and `WEBHOOK_COALESCE_SECONDS=4`.

### 3. Pairing WhatsApp (QR Code First — Zero Login!)
Never ask the user to type `RELAY_API_KEY` into the browser login screen, and never build ad-hoc HTML pages.
1. Check existing sessions via MCP `list_sessions` (or `GET http://127.0.0.1:8080/v1/sessions`).
2. If no connected session exists, create one with MCP `create_session` (or `POST /v1/sessions`).
3. Call MCP `create_pairing_link` (or `POST /v1/sessions/{id}/pair-link`).
4. **Open `pair_url` (`http://127.0.0.1:8080/pair/<token>`) directly in Chrome** and let the user scan the **QR Code** with their phone (**WhatsApp → Linked devices → Link a device**).
   - The page requires **zero login**, never exposes `RELAY_API_KEY`, and **auto-renews the QR code continuously for up to 10 minutes** so the user is never blocked by WhatsApp's 60-second QR rotation.
   - The QR image is also available at `/pair/<token>/qr.png` — if the owner prefers an image in chat, download it to `${RELAY_HOME:-/workspace/softagon-relay}/results/whatsapp-qr.png` and share it.
   - Only if the user says they cannot use their phone camera, offer the **8-digit code** tab on the pairing page (or call MCP `request_pair_code` with their phone number).

### 4. Webhooks, Reading, Transcribing & Sending Messages
- **Direct Webhook to Grok Bot Routines:** register a webhook with `POST /v1/webhooks` passing `"bearer_token": "<routine-token>"` (or `auth_header_name` / `auth_header_value`). When `events` is omitted, Relay defaults to `["message.received", "message.sent", "session.disconnected"]` so you also get alerted immediately if WhatsApp disconnects or logs out. Media messages include `mime_type`, `filename`, `size`, `media_id`, and `caption` when those values exist. To receive local Whisper transcripts (including self-chat voice notes), subscribe to `message.transcription.completed` and `message.transcription.failed` (or `*`); those payloads keep `message_id` and also include `chat_jid`, `from_me`, and `source`. Webhook retries stop automatically on HTTP `401`/`403`.
- **Burst Coalescing & Rate-Limit Safety:** with `WEBHOOK_COALESCE_SECONDS=4` (enabled by `setup.sh`), rapid consecutive messages from the same client are coalesced into one `message.received` event (`coalesced: true`, `combined_text`, `messages[]`), and Relay respects HTTP `429` + `Retry-After` headers.
- **Rich Context, Presence & Archiving (`v0.4.14+`):** incoming events include `sender_name`, `sender_phone` (resolved and auto-migrated even for `@lid` contacts), `from_me` / `source: "device_sync"`, `quoted` (with SQLite fallback), `message.edited` / `message.revoked`, `chat.archived`, and automatic `chat.presence` subscription for active 1:1 chats (plus `subscribe_presence`). Inspect persisted chat archive state via `list_chats` (`archived: true|false|null`) or `GET /v1/sessions/{id}/chats/{chat_jid}/archive`.
- Prefer the local **MCP Streamable HTTP** server (`http://127.0.0.1:8091/mcp`) or REST API (`http://127.0.0.1:8080/v1/*`) using the key stored in `${RELAY_HOME:-/workspace/softagon-relay}/.env` (never print or echo `RELAY_API_KEY` in chat).
- To list chats and read history without mutating anything, use MCP `list_chats` / `get_chat_messages` / `search_messages`, or the matching authenticated REST GETs: `/v1/sessions/{id}/chats`, `/v1/sessions/{id}/chats/{chat_jid}/messages`, `/v1/sessions/{id}/messages/search?q=`.
- Available MCP tools include `get_contact`, `list_contacts`, `save_contact`, `sync_contacts`, `check_whatsapp`, `get_profile_picture`, `list_groups`, `get_group_info`, `subscribe_presence`, `send_chat_presence`, `archive_chat`, `mark_read`, `send_text_message` (with `reply_to_message_id`), `send_media_message` (`media_url` or `data_base64`, `as_voice_note`, `sticker`), `send_reaction`, `send_location`, `send_contact`, `edit_message`, and `revoke_message`.
- Always pass an `idempotency_key` when calling `send_text_message` or `send_media_message` so retries never send duplicate messages.
- Use native WhatsApp formatting (`*bold*`, `_italic_`, `~strike~`), never Markdown `**bold**`, when composing outbound WhatsApp messages.
- Save voice-note transcriptions, exported summaries, chat reports, or media to `${RELAY_HOME:-/workspace/softagon-relay}/results/` for clean handoffs between bots and reference the file path clearly.
- Always confirm recipient and message content with the user before sending outbound WhatsApp messages unless the user explicitly authorized autonomous replies.

### 5. Persistence, Business Hours & Troubleshooting
- All WhatsApp sessions and SQLite data live in `${RELAY_HOME:-/workspace/softagon-relay}/data/` and persist across restarts, tasks, and **Settings → Computer → Update Bot's Computer** (after an update, just run `ensure-running.sh` — WhatsApp reconnects without scanning a new QR code).
- **Warn the owner about `Reset Computer`:** resetting wipes `/workspace` (deleting `$RELAY_HOME/data`) and forces re-pairing WhatsApp.
- **Computer Hibernation (`Asleep`) & Business Hours:** Grok Bot's computer hibernates a few minutes after the last bot activity; Relay running in the background does **not** keep it awake. The **"Softagon Relay watchdog"** routine runs every **5 minutes** during the owner's business hours to keep the computer awake and restart Relay if needed. Make sure it exists and matches the owner's hours. On wake, Relay reconnects in ~2s and recovers queued messages, but with delay.
- **True 24/7 Always-On:** run Softagon Relay on an external VPS (Docker, ~32 MiB RAM, behind HTTPS) and register a Grok Bot routine webhook (`bearer_token`, `WEBHOOK_COALESCE_SECONDS=4`) so incoming customer messages wake the bot automatically.
- Never run `logout_session` or `delete_session` unless explicitly instructed by the user.
- **Never start a test copy against the live `$RELAY_HOME` data:** without an explicit `RELAY_ENV_FILE`, `softagon-relay` loads only `./.env` in the current working directory (it does not walk parent directories). A second process that still shares production `DATA_DIR` can hijack the WhatsApp session (`conflict=replaced`). Isolate tests with `RELAY_ENV_FILE` and separate `DATA_DIR` / ports.

---

## Routine: "Softagon Relay watchdog"

- **Schedule:** `*/5 8-17 * * 1-5` *(every 5 minutes, Mon–Fri 08:00–18:00 in the owner's time zone; adjust to match the owner's business hours — uses 12 executions/hour inside the 200/hour quota).*

```text
Keep Softagon Relay (WhatsApp gateway) running on this computer during business hours. This routine runs every 5 minutes on purpose: each run counts as bot activity and stops the computer from hibernating, which would pause the Relay. Be quick and economical. RELAY_HOME is ${RELAY_HOME:-/workspace/softagon-relay}.

1. GET http://127.0.0.1:8080/v1/health. If it answers 200 with status ok, the Relay is up (it may belong to another of the owner's bots; never start a second copy): go to step 4.
2. If it doesn't answer and $RELAY_HOME/ensure-running.sh doesn't exist, the Relay isn't installed: end silently.
3. Otherwise run $RELAY_HOME/ensure-running.sh. If it fails, read tail -n 50 $RELAY_HOME/relay.log (never show .env or RELAY_API_KEY) and try once more.
4. Check that a WhatsApp session is connected (via /v1/health or GET /v1/sessions with the Bearer from .env). Never call logout or delete on a session.

Alert the owner in this chat only when the Relay can't start after the second try, or when no session is connected (WhatsApp unlinked, needs pairing), in one or two sentences in the owner's language, at most once per hour for the same problem. Otherwise end silently.
```
