# Running Softagon Relay Without Docker (Native Linux Binary & AI Sandboxes)

**Softagon Relay** publishes prebuilt, verified native Linux binaries for **`linux-x86_64`** and **`linux-arm64`** on every [GitHub Release](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/releases).

The native binary is **the exact same single executable** shipped inside the official Docker image — **zero features removed**:

- **Local offline Whisper audio transcription (`whisper.cpp`) compiled in and enabled by default** (`TRANSCRIPTION_ENABLED=true`, pure-Rust OGG/Opus decoder, no FFmpeg required)
- **Embedded 10-language Web Console (`/console`)** via `rust-embed` (no Node.js/Bun required)
- **Embedded SQLite (WAL)** with migrations and dual-DB hot backup (`relay.db` + `whatsapp-sessions.db`)
- **OpenAPI 3.2.1** (`/openapi.json`, `/openapi.yaml`, `/docs`), **HMAC-SHA256 webhooks**, **Local/S3/R2/MinIO media**, and **native MCP Server (30 tools, STDIO & Streamable HTTP)**
- **Read-only REST history** for remote agents: `GET /v1/sessions/{id}/chats`, `GET /v1/sessions/{id}/chats/{chat_jid}/messages`, `GET /v1/sessions/{id}/messages/search?q=`
- **Webhook media fields** on `message.received` / `message.sent`: `mime_type`, `filename`, `size`, `media_id`, `caption`
- **Self-chat voice notes** queued for local Whisper; subscribe to `message.transcription.completed` / `.failed` (default webhook events omit them). Payloads include `chat_jid`, `from_me`, and `source`
- **Minimal OS requirements:** standard glibc Linux (Debian 12+, Ubuntu 22.04/24.04+, Fedora, Arch — links only `libc`, `libm`, `libgcc_s`, `libstdc++6`; uses `rustls`, no OpenSSL or SQLite packages needed)

---

## Docker vs. Native Binary — When to Use Each

| Environment | Recommended Mode | Why |
|---|---|---|
| **VPS / Production Server / Docker Desktop** | **Docker (`compose.yaml`)** | Container isolation (`read_only`, `cap_drop: ALL`, non-root UID `10001`), easy rollouts. |
| **AI Cloud Computers & Sandboxes** *(Meta Use AI / Muse, Grok Bot, computer-use VMs)* | **Native Binary** | Survives OS/apt resets when stored in persistent `~/workspace` or `/workspace`; works without `iptables`/`nftables`, root, or Docker Hub access through restricted egress proxies. |
| **Bare-Metal Linux / Raspberry Pi / Local MCP STDIO** | **Native Binary (`x86_64` / `arm64`)** | Zero daemon overhead (~32 MiB RAM steady-state), instant `softagon-relay mcp --stdio` startup. |

---

## 1. Download & Verify Checksum (SHA-256)

Pick your persistent directory:
- **Meta Use AI / Muse & home-persisted VMs:** `RELAY_HOME="$HOME/workspace/softagon-relay"`
- **Grok Bot:** `RELAY_HOME="/workspace/softagon-relay"` (or see [Grok Bot Guide](grok-bot.md))
- **Standard Linux user install:** `RELAY_HOME="$HOME/.local/share/softagon-relay"`

```bash
set -euo pipefail

# 1. Persistent directory (adjust for your environment)
RELAY_HOME="${RELAY_HOME:-$HOME/workspace/softagon-relay}"
mkdir -p "$RELAY_HOME/bin" "$RELAY_HOME/data/media" "$RELAY_HOME/data/models" "$RELAY_HOME/results"

# 2. Detect architecture (x86_64 or arm64) and resolve release tag
case "$(uname -m)" in
  x86_64|amd64)  ARCH="x86_64" ;;
  aarch64|arm64) ARCH="arm64" ;;
  *) echo "Unsupported arch: $(uname -m)" >&2; exit 1 ;;
esac

# Pin a specific version (e.g. VERSION=v0.4.13) or fetch latest automatically
REPO="SoftagonSistemas/whatsapp-gateway-relay-softagon"
VERSION="${VERSION:-$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | grep -m1 '"tag_name"' | cut -d'"' -f4)}"
TARBALL="softagon-relay-${VERSION}-linux-${ARCH}.tar.gz"
BASE_URL="https://github.com/${REPO}/releases/download/${VERSION}"

# 3. Download tarball + checksum and verify SHA-256
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT
curl -fsSL "${BASE_URL}/${TARBALL}" -o "${TMP_DIR}/${TARBALL}"
curl -fsSL "${BASE_URL}/${TARBALL}.sha256" -o "${TMP_DIR}/${TARBALL}.sha256"
(cd "${TMP_DIR}" && sha256sum -c "${TARBALL}.sha256")

# 4. Extract binary
tar -xzf "${TMP_DIR}/${TARBALL}" -C "$RELAY_HOME/bin"
chmod +x "$RELAY_HOME/bin/softagon-relay"
"$RELAY_HOME/bin/softagon-relay" --version
```

---

## 2. Hardened Configuration (Loopback + Protected Key + Whisper On)

Keep the API key in a `0600` file (never print or paste it into chat history or agent memory). Starting in **`v0.4.13`**, Softagon Relay supports both `RELAY_API_KEY_FILE` (read the secret directly from a protected file) and `RELAY_ENV_FILE` (load `.env` from any working directory):

```bash
# Generate a 256-bit API key directly into a chmod 600 file (never echoed to stdout)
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

# Whisper offline transcription (enabled by default, lazy-loaded on demand)
TRANSCRIPTION_ENABLED=true
TRANSCRIPTION_MODEL=base
TRANSCRIPTION_LANGUAGE=auto
TRANSCRIPTION_MODEL_DIR=${RELAY_HOME}/data/models
TRANSCRIPTION_PRELOAD=false
TRANSCRIPTION_IDLE_UNLOAD_SECONDS=180
TRANSCRIPTION_THREADS=1

# Local MCP Streamable HTTP (loopback-only, destructive tools disabled)
MCP_HTTP_ENABLED=true
MCP_HTTP_HOST=127.0.0.1
MCP_HTTP_PORT=8091
MCP_ALLOW_DESTRUCTIVE=false
EOF
chmod 600 "$RELAY_HOME/.env"
```

> **Using `v0.4.12`?** Replace `RELAY_API_KEY_FILE=...` with `RELAY_API_KEY=$(cat "$RELAY_HOME/.api_key")` inside `$RELAY_HOME/.env` (still `chmod 600`, never printed to stdout) and `source "$RELAY_HOME/.env"` before starting.
>
> **⚠️ Critical — `.env` isolation (`conflict=replaced`):** When `RELAY_ENV_FILE` is not set, `softagon-relay` loads **only** `./.env` in the current working directory (it does not walk parent directories). A second/test instance that still shares the production `DATA_DIR` / `whatsapp-sessions.db` can kick the live session with `conflict=replaced` (even while `/v1/health` may briefly still report connected). Always isolate any second/test instance in a sibling directory outside `$RELAY_HOME` **and** pass an explicit `RELAY_ENV_FILE=/path/to/test/.env` with its own `DATA_DIR`, `RELAY_DATABASE_PATH`, `WHATSAPP_DATABASE_PATH`, `APP_PORT`, and `MCP_HTTP_PORT`.

### Whisper Memory & Egress Proxy Notes

- **2 vCPUs / 8 GB RAM VMs (e.g., Muse / cloud computers / VPS):** Whisper `base` runs comfortably — **~32 MiB RAM** at steady state, **~286 MiB peak** only while transcribing a voice note, automatically unloaded back to ~32 MiB after `180s` idle (`malloc_trim(0)`). `TRANSCRIPTION_THREADS=1` leaves CPU headroom for the AI agent.
- **Persistent model cache:** on the first voice note, Relay downloads `ggml-base.bin` (~142 MB) into `$RELAY_HOME/data/models/` once — because it lives inside your persistent workspace, it survives VM refreshes.
- **Restricted egress proxies:** if Hugging Face downloads require explicit approval or pre-staging, download `ggml-base.bin` into `$RELAY_HOME/data/models/ggml-base.bin` beforehand:
  ```bash
  curl -fsSL https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin \
    -o "$RELAY_HOME/data/models/ggml-base.bin"
  ```
- **Ultra-constrained VMs (< 512 MiB free RAM only):** optionally switch to `TRANSCRIPTION_MODEL=tiny` (~100 MiB peak) or `TRANSCRIPTION_ENABLED=false` — you can re-enable Whisper at any time without replacing the binary.

---

## 3. Start & Verify Health

On `v0.4.13+`, start from any working directory with `RELAY_ENV_FILE`:

```bash
nohup env RELAY_ENV_FILE="$RELAY_HOME/.env" "$RELAY_HOME/bin/softagon-relay" serve \
  >> "$RELAY_HOME/relay.log" 2>&1 &
echo $! > "$RELAY_HOME/relay.pid"

curl -fsS http://127.0.0.1:8080/v1/health
```

Expected response:
```json
{
  "version": "0.4.13",
  "status": "ok",
  "database": "ok",
  "media_storage": "local",
  "transcription_enabled": true,
  "transcription_available": true,
  "active_sessions": 0,
  "total_sessions": 0,
  "sessions_healthy": true
}
```

> Because the binary, `.env`, `.api_key`, `relay.db`, `whatsapp-sessions.db`, and `data/models/` all live inside `$RELAY_HOME`, restarting the process after an environment refresh restores your paired WhatsApp session automatically without scanning a new QR code.

---

## 4. Loopback-Only Pairing (No Public Port Needed)

When an AI agent runs inside a loopback-only VM (no public port accessible from your phone), the agent acts as the bridge using either of two built-in flows (both support personal WhatsApp and **WhatsApp Business / Coexistence** via `whatsapp-rust 0.8.0`):

### Option A — 8-Character Phone Pairing Code (Best for Chat-Bridged Agents)

1. The agent creates a session (`POST /v1/sessions` or MCP `create_session`) and requests a pairing code:
   ```bash
   API_KEY="$(cat "$RELAY_HOME/.api_key")"
   SESS_ID="$(curl -fsS -X POST http://127.0.0.1:8080/v1/sessions \
     -H "Authorization: Bearer $API_KEY" \
     -H "Content-Type: application/json" \
     -d '{"name":"main"}' | jq -r '.id')"

   curl -fsS -X POST "http://127.0.0.1:8080/v1/sessions/${SESS_ID}/pair-code" \
     -H "Authorization: Bearer $API_KEY" \
     -H "Content-Type: application/json" \
     -d '{"phone_number":"5511999990001"}'
   ```
2. The agent sends the returned 8-character code (`XXXX-XXXX`) to you in chat.
3. On your phone: **WhatsApp → Linked devices → Link a device → Link with phone number instead** → type the code.

### Option B — Zero-Login QR PNG Image or Local Browser

1. Create a temporary pairing link (`POST /v1/sessions/${SESS_ID}/pair-link` or MCP `create_pairing_link`) — no API key is ever exposed in the link.
2. Either open `http://127.0.0.1:8080/pair/<token>` in the VM's built-in browser (auto-renews QR codes for 10 minutes), **or** download the PNG image and send it to the user in chat:
   ```bash
   curl -fsS "http://127.0.0.1:8080/pair/${PAIR_TOKEN}/qr.png" \
     -o "$RELAY_HOME/results/whatsapp-qr.png"
   ```

---

## 5. Fallback Note: Docker in Restricted Environments

If you still choose Docker on a VM where `iptables`/`nftables` is blocked:
- Run with `--network host` and explicitly bind Relay to loopback (`-e APP_HOST=127.0.0.1 -e MCP_HTTP_HOST=127.0.0.1`).
- Bind-mount data inside your persistent workspace (`-v "$HOME/workspace/softagon-relay/data:/data"`).
- Pin an explicit image version (`softagon/relay:0.4.13`).
- Prefer the native binary above whenever the VM resets system packages (`apt`/Docker) periodically.
