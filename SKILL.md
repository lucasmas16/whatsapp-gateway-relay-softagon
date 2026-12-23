---
name: softagon-relay
description: Install, configure, verify, and pair Softagon Relay — a free, open-source, self-hosted WhatsApp gateway so AI assistants can read, summarize, transcribe voice notes, and reply on WhatsApp privately.
homepage: https://relay.softagon.app
repository: https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon
license: Apache-2.0
version: "0.5.0"
---

# Softagon Relay — Agent Install & Setup Skill

Use this skill when a user asks you to connect their AI assistant or app to **WhatsApp** using **Softagon Relay**.

Softagon Relay is a single lightweight Rust binary (or ~55 MB Docker container, ~32 MiB steady-state RAM) with:
- Personal & WhatsApp Business / Coexistence pairing (zero-login QR link or 8-character phone code)
- Built-in offline `whisper.cpp` voice-note transcription (no external API keys or FFmpeg)
- Embedded 10-language Web Console (`/console`)
- Native local MCP Server (30 tools, STDIO & Streamable HTTP)
- Versioned `/v1` REST API (OpenAPI 3.2.1) & 12 HMAC-SHA256 / Bearer webhook events

## Safety Rules (Always Follow)

1. **Never print, echo, or commit secrets or PII.** Generate the API key directly into a `chmod 600` file (`RELAY_API_KEY_FILE`). Never leak phone numbers, chat contents, or `.env` values into logs or public repos.
2. **Loopback by default.** Keep `APP_HOST=127.0.0.1` and `MCP_HTTP_HOST=127.0.0.1` unless the user explicitly asks to expose Relay behind a TLS reverse proxy.
3. **One live process per WhatsApp session.** Always check `GET http://127.0.0.1:8080/v1/health` first. If it returns `200`, reuse the running instance instead of starting a second copy.
4. **Isolate `.env` explicitly.** Always launch with `RELAY_ENV_FILE=/path/to/.env` so a test/staging copy never traverses parent directories and hijacks a live WhatsApp session (`conflict=replaced`).
5. **Keep destructive tools blocked.** Leave `MCP_ALLOW_DESTRUCTIVE=false` unless the user explicitly asks to log out or delete a session.
6. **Confirm outbound messages.** Always confirm recipient and content with the user before sending WhatsApp messages unless autonomous replies were explicitly authorized.

## Step 1 — Check If Relay Is Already Running

```bash
curl -fsS http://127.0.0.1:8080/v1/health
```

- If it returns HTTP `200`, **skip installation** and go straight to **Step 4 (Pair WhatsApp)**.
- Otherwise, detect whether Docker is available or if this is a rootless / AI cloud computer (e.g., Grok Bot, Muse, Raspberry Pi, Linux VM).

## Step 2A — Install With Docker (VPS / Desktop / Server)

```bash
mkdir -p "$HOME/softagon-relay"
umask 077
openssl rand -hex 32 > "$HOME/softagon-relay/.api_key"
chmod 600 "$HOME/softagon-relay/.api_key"

docker run -d \
  --name softagon-relay \
  --restart unless-stopped \
  -p 127.0.0.1:8080:8080 \
  -v relay-data:/data \
  -e RELAY_API_KEY="$(cat "$HOME/softagon-relay/.api_key")" \
  softagon/relay:latest
```

Optional MCP Streamable HTTP on host loopback (`127.0.0.1:8091/mcp`): add
`-p 127.0.0.1:8091:8091 -e MCP_HTTP_ENABLED=true -e MCP_HTTP_HOST=0.0.0.0 -e MCP_ALLOW_CONTAINER_BIND=true -e MCP_ALLOW_DESTRUCTIVE=false`.

Hardened Docker Compose reference:
`https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/compose.yaml`

## Step 2B — Install Without Docker (Native Linux Binary / AI Sandboxes)

Both Docker and native binaries (`linux-x86_64`, `linux-arm64`) have **100% feature parity** (Whisper offline transcription, 10-language Console, SQLite WAL, 30 MCP tools).

```bash
set -euo pipefail
RELAY_HOME="${RELAY_HOME:-$HOME/workspace/softagon-relay}"
mkdir -p "$RELAY_HOME/bin" "$RELAY_HOME/data/media" "$RELAY_HOME/data/models" "$RELAY_HOME/results"

case "$(uname -m)" in
  x86_64|amd64)  ARCH="x86_64" ;;
  aarch64|arm64) ARCH="arm64" ;;
  *) echo "Unsupported architecture: $(uname -m)" >&2; exit 1 ;;
esac

REPO="SoftagonSistemas/whatsapp-gateway-relay-softagon"
VERSION="${VERSION:-$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | grep -m1 '"tag_name"' | cut -d'"' -f4)}"
TARBALL="softagon-relay-${VERSION}-linux-${ARCH}.tar.gz"
BASE_URL="https://github.com/${REPO}/releases/download/${VERSION}"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT
curl -fsSL "${BASE_URL}/${TARBALL}" -o "${TMP_DIR}/${TARBALL}"
curl -fsSL "${BASE_URL}/${TARBALL}.sha256" -o "${TMP_DIR}/${TARBALL}.sha256"
(cd "${TMP_DIR}" && sha256sum -c "${TARBALL}.sha256")
tar -xzf "${TMP_DIR}/${TARBALL}" -C "$RELAY_HOME/bin"
chmod +x "$RELAY_HOME/bin/softagon-relay"

umask 077
openssl rand -hex 32 > "$RELAY_HOME/.api_key"
chmod 600 "$RELAY_HOME/.api_key"

cat > "$RELAY_HOME/.env" <<EOF
APP_HOST=127.0.0.1
APP_PORT=8080
RUST_LOG=info
RELAY_API_KEY_FILE=${RELAY_HOME}/.api_key
DATA_DIR=${RELAY_HOME}/data
RELAY_DATABASE_PATH=${RELAY_HOME}/data/relay.db
WHATSAPP_DATABASE_PATH=${RELAY_HOME}/data/whatsapp-sessions.db
MEDIA_STORAGE=local
MEDIA_LOCAL_PATH=${RELAY_HOME}/data/media
TRANSCRIPTION_ENABLED=true
TRANSCRIPTION_MODEL=base
TRANSCRIPTION_LANGUAGE=auto
TRANSCRIPTION_MODEL_DIR=${RELAY_HOME}/data/models
TRANSCRIPTION_PRELOAD=false
TRANSCRIPTION_IDLE_UNLOAD_SECONDS=180
TRANSCRIPTION_THREADS=1
MCP_HTTP_ENABLED=true
MCP_HTTP_HOST=127.0.0.1
MCP_HTTP_PORT=8091
MCP_ALLOW_DESTRUCTIVE=false
EOF
chmod 600 "$RELAY_HOME/.env"

RELAY_ENV_FILE="$RELAY_HOME/.env" nohup "$RELAY_HOME/bin/softagon-relay" serve > "$RELAY_HOME/relay.log" 2>&1 &
```

### Grok Bot Shortcut

For Grok Bot's persistent `/workspace` computer (auto-configures `WEBHOOK_COALESCE_SECONDS=4` and `ensure-running.sh`):
```bash
curl -fsSL https://raw.githubusercontent.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/main/integrations/grok-bot/setup.sh -o /tmp/setup-relay.sh
curl -fsSL https://raw.githubusercontent.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/main/integrations/grok-bot/ensure-running.sh -o /tmp/ensure-running.sh
chmod +x /tmp/setup-relay.sh /tmp/ensure-running.sh && /tmp/setup-relay.sh
```
1-Click Grok Bot template: `https://x.ai/bot/Xe4LpCGaepuE-J2BYH363`

## Step 3 — Verify Health

```bash
curl -fsS http://127.0.0.1:8080/v1/health
```

Confirm HTTP `200` with `status: "ok"`. If it fails, check `docker logs softagon-relay` or `tail -n 50 "$RELAY_HOME/relay.log"` (never print `.env` or `.api_key`).

## Step 4 — Pair WhatsApp (Zero-Login QR or 8-Char Code)

Read the key silently into a shell variable without printing it:

```bash
KEY_FILE=""
for candidate in \
  "${RELAY_HOME:-}/.api_key" \
  "$HOME/workspace/softagon-relay/.api_key" \
  "$HOME/softagon-relay/.api_key"; do
  if [ -n "$candidate" ] && [ -f "$candidate" ]; then KEY_FILE="$candidate"; break; fi
done
API_KEY="$(cat "$KEY_FILE")"
SESS_ID="$(curl -fsS -X POST http://127.0.0.1:8080/v1/sessions \
  -H "Authorization: Bearer ${API_KEY}" \
  -H "Content-Type: application/json" \
  -d '{"name":"my-whatsapp"}' | node -e "const d=JSON.parse(require('fs').readFileSync(0,'utf8')); console.log(d.id ?? '');")"

curl -fsS -X POST "http://127.0.0.1:8080/v1/sessions/${SESS_ID}/pair-link" \
  -H "Authorization: Bearer ${API_KEY}"
```

- **QR Code (recommended):** give the user the returned `http://127.0.0.1:8080/pair/<token>` URL. No login required; auto-renews for up to 10 minutes. Also serves `/pair/<token>/qr.png`.
- **8-Character Phone Code (fallback):** `POST /v1/sessions/${SESS_ID}/pair-code` with `{"phone":"<digits>"}`.
- **Web Console:** `http://127.0.0.1:8080/console` (10 languages, `⌘K` palette, live API & MCP docs).

## Step 5 — Connect Your AI Client (Optional MCP)

Streamable HTTP (recommended when `serve` is already running):
```json
{
  "mcpServers": {
    "softagon-relay": {
      "type": "http",
      "url": "http://127.0.0.1:8091/mcp",
      "headers": {
        "Authorization": "Bearer <read-from-.api_key-never-commit>"
      }
    }
  }
}
```

Test with the read-only `list_sessions` tool. Full tool catalog (30 tools) & 12 webhook events: `https://relay.softagon.app/llms-full.txt`.

## References
- Website: https://relay.softagon.app
- Full AI Reference: https://relay.softagon.app/llms-full.txt
- OpenAPI 3.2.1: https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/openapi/openapi.yaml
- Native & Sandboxes Guide: https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/native-and-sandboxes.md
- Grok Bot Guide: https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/blob/main/docs/grok-bot.md
