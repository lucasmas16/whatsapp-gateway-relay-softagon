# Dokumentasi Resmi — Softagon Relay (Hata Batak Toba)

> Hata: [Português (BR)](../pt-BR/README.md) · [English](../en/README.md) · [Español](../es/README.md) · [Français](../fr/README.md) · [Bahasa Indonesia](../id/README.md) · [Basa Betawi](../bew/README.md) · [Basa Sunda](../su/README.md) · [Basa Jawa](../jv/README.md) · **Hata Batak Toba** · [Bahasa Melayu](../ms/README.md)

**Aha do Softagon Relay?**  
**Softagon Relay** i ma **gateway HTTP API WhatsApp Web** open-source jala self-hosted na dibahen marhite **Rust** sian **[Softagon Sistemas](https://softagon.com.br)**. Boi mardalan di **sada container Docker (~55 MB)** manang **biner natif Linux (`x86_64` / `arm64`)** — duansa sarupa **100% fiturna**: **SQLite (WAL)** di bagasanna, **Konsol Web gaya Raycast** di `/console`, panyimpanan media **Lokal manang S3/R2/MinIO**, **webhook martanda tangan HMAC-SHA256**, **OpenAPI 3.2.1**, dohot **transkripsi tona soara multibahasa offline** marhite `whisper.cpp` (aktif sacara default).

- **Situs Resmi & Kontak:** <https://softagon.com.br>
- **Docker Hub:** <https://hub.docker.com/r/softagon/relay> (`softagon/relay:latest`)
- **Kode Sumber (GitHub):** <https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon>
- **Changelog & Roadmap:** [CHANGELOG.md](../../CHANGELOG.md) *(dohot rencana **aplikasi Desktop Tauri** tu Windows, Linux & macOS — [buka Issue](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/issues/new) molo porlu!)*
- **Lisensi:** Apache-2.0

---

## 1. Mulai Hatop (Docker manang Biner Natif)

```bash
KEY="$(openssl rand -hex 32)" && echo "RELAY_API_KEY=$KEY" && docker run -d \
  --name softagon-relay \
  --restart unless-stopped \
  -p 127.0.0.1:8080:8080 \
  -v relay-data:/data \
  -e RELAY_API_KEY="$KEY" \
  softagon/relay:latest
```

Buka **Konsol Web** di `http://localhost:8080/console` (manang `/manager`, na dialihon otomatis) dung i pamasuk `RELAY_API_KEY`-mu.

### Docker Compose na Aman
Pakke [compose.yaml](../../compose.yaml) sian repositori (`read_only: true`, `cap_drop: ALL`, `no-new-privileges:true`, UID non-root `10001`).

### Biner Natif (Tanpa Docker & Sandbox AI)
Mardalan di Linux tanpa Docker, Raspberry Pi, manang **komputer cloud / sandbox AI** (songon **Meta Use AI / Muse** manang **Grok Bot**, na holan manimpan `~/workspace` manang `/workspace`)?

Ganup [GitHub Release](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/releases) paradehon biner natif na terverifikasi tu **`linux-x86_64`** dohot **`linux-arm64`** (`.tar.gz` + `.sha256`) marhite **100% fitur sarupa tu Docker** — **Whisper aktif sacara default** (dipamasuk tingki porlu jala dihurangi tingki so dipakke), Konsol Web 10 bahasa, SQLite WAL, dohot sude 30 alat MCP.

- Simpan biner, `.env`, kunci di file `chmod 600` (`RELAY_API_KEY_FILE` mulai `v0.4.13`), SQLite, dohot model Whisper di folder na tahan di ho (`$HOME/workspace/softagon-relay` manang `/workspace/softagon-relay`), ikkat tu `127.0.0.1`, bahen `MCP_ALLOW_DESTRUCTIVE=false`, jala jalanhon sian direktori dia pe marhite `RELAY_ENV_FILE`.
- Di lingkungan loopback tanpa port publik, hubungkon WhatsApp marhite **kode 8 karakter** (`POST /v1/sessions/{id}/pair-code` / MCP `request_pair_code`) manang `/pair/{token}/qr.png` (cocok tu WhatsApp pribadi dohot **WhatsApp Business / Coexistence**).
- Panduan lengkap: **[Native Binary & AI Sandboxes](../native-and-sandboxes.md)**.

---

## 2. Panduan Visual Konsol Web (`/console`)

Konsol Web dibahen marhite tata letak keyboard-first **gaya Raycast**, boi mangganti hata pintor (**10 hata:** `PT / EN / ES / FR / ID / BEW / SU / JV / BTK / MS`) dohot tema **Tiur / Holom**.

### 2.1 Masuk (`/console/login`)
Pamasuk holan kunci na diatur di `RELAY_API_KEY` (ndang porlu goar pangke manang email). Kunci ditongos songon token `Bearer` jala boi disimpan di browsermu.

![Layar Masuk Softagon Relay](../images/bbc/login.png)

### 2.2 Beranda & Bilah Parenta (`/console`)
Pariksa hahipason server langsung (`Hipas · N sesi`), buka daftar sesi marhite sada klik, manang ketik nomor WhatsApp dung i tekan `↵` laho mamulai pahubungkon.

![Beranda dohot Bilah Parenta Softagon Relay](../images/bbc/home.png)

### 2.3 Pahubung Nomor na Imbaru marhite Kode QR manang Kode 8 Karakter (`/console/connect`)
Dung sesi dibahen, kode QR SVG pintor tarida rap dohot hitungan mundur otomatis (tekan `r` laho mambahen muse), dohot tab **kode 8 karakter** laho pahubungkon langsung sian HP so pola mar-kamera. Di HP-mu, buka **WhatsApp → Perangkat tertaut → Tautkan perangkat** (mandukung akun pribadi dohot **WhatsApp Business / Coexistence** marhite `whatsapp-rust 0.8.0`). Hata hasalaan protokol diterjemahkon di 10 bahasa Console jala perangkat tarida gabe **Softagon Relay**.

![Layar Tautan Kode QR Softagon Relay](../images/bbc/connect.png)

### 2.4 Manajemen Sesi & Tona Uji (`/console/sessions`)
Atur sasude akun WhatsApp na terhubung di sada inganan:
- Salin **ID** dohot **JID** sesi marhite sada klik.
- Ida status **Integrasi** langsung (lencana Whisper bahasa lokal, panyimpanan media, webhook, dohot pintasan tu **Server MCP**).
- Klik **Tongos tona** laho manongos tona uji langsung dohot validasi nomor internasional dohot resolusi otomatis digit seluler tu Brasil, Meksiko, dohot Argentina (BR/MX/AR).
- Buka **Aksi (`⌘K` / `Ctrl+K`)** laho mamulai muse, pahubungkon muse, kaluar, manang **manesa sesi na putus** (sesi na terhubung dijaga asa unang tarsesa so sengaja).

![Layar Manajemen Sesi Softagon Relay](../images/bbc/session.png)

### 2.5 Event & Webhook (`/console/events`)
Daftarkon URL webhook laho manjalo event sacara real-time di sasude **12 jenis event** (`session.status`, `session.disconnected`, `message.received`, `message.sent`, `message.edited`, `message.revoked`, `message.ack`, `message.transcription.completed`, `message.transcription.failed`, `group.updated`, `chat.presence`, `chat.archived`). Relay otomatis mambahen secret HMAC-SHA256 jala mamareksa header auth kustom sian mulana.

![Layar Event dohot Webhook Softagon Relay](../images/bbc/events.png)

### 2.6 Referensi API Interaktif (`/console/api`)
Dibahen langsung sian `/openapi.yaml` (adong do muse di **`/openapi.json`** tu agen AI, n8n, Postman, dohot SDK). Saring endpoint, salin umpama **cURL, JavaScript, Python, dohot PHP**, dung i dalanhon langsung (`⌘↵` / `Ctrl+↵`).

![Layar Referensi API Interaktif Softagon Relay](../images/bbc/api.png)

### 2.7 Dokumentasi Server MCP (`/console/mcp`)
Ganti antara **API** dohot **MCP** langsung sian tombol di ginjang (manang tekan `g` dung i `m`). Salin konfigurasi JSON na rade tu **Streamable HTTP**, **stdio (Docker)**, dohot **stdio (Biner)** (rap pilihan patuduhon kunci saonari) jala lului sasude **30 alat MCP asli** rap lencana keamanan, parameter, dohot umpama payload.

![Layar Dokumentasi Server MCP Softagon Relay](../images/bbc/mcp.png)

### Pintasan Keyboard
| Pintasan | Aksi |
|---|---|
| `⌘K` / `Ctrl+K` | Buka bilah parenta manang panel aksi sesi |
| `/` | Fokus panluluion |
| `n` | Pahubung nomor na imbaru |
| `g` dung i `s` / `e` / `a` / `m` | Buka Sesi / Event / API / MCP |
| `r` | Bahen muse Kode QR di layar Pahubung |
| `?` | Patuduhon daftar pintasan |

---

## 3. API HTTP (`/v1`) & Autentikasi

Sasude rute `/v1/*` (ndang dohot `GET /v1/health` na publik) porlu:

```http
Authorization: Bearer <RELAY_API_KEY>
```

| Metode | Endpoint | Guna |
|---|---|---|
| `GET` | `/v1/health` | Pariksa hahipason server (publik) |
| `GET` / `POST` | `/v1/sessions` | Daftar manang bahen sesi |
| `GET` / `DELETE` | `/v1/sessions/{id}` | Detail manang sesa sesi putus (`409` molo terhubung) |
| `GET` | `/v1/sessions/{id}/qr` · `/qr.svg` | Payload QR tautan (JSON manang SVG) |
| `GET` | `/v1/sessions/{id}/status` | Status sambungan langsung |
| `POST` | `/v1/sessions/{id}/reconnect` | Mulai muse dohot siklus QR na imbaru |
| `POST` | `/v1/sessions/{id}/logout` | Putushon tautan perangkat WhatsApp |
| `POST` | `/v1/sessions/{id}/messages/text` | Tongos teks (mandukung `Idempotency-Key`) |
| `POST` | `/v1/sessions/{id}/messages/media` | Tongos gambar, video, audio, manang dokumen |
| `GET` | `/v1/messages/{id}` | Buat status & metadata tona |
| `GET` | `/v1/sessions/{id}/chats` | Daftar angka (jaha sambing) |
| `GET` | `/v1/sessions/{id}/chats/{chat_jid}/messages` | Jaha sejarah na tarsimpan (jaha sambing; MCP `get_chat_messages`) |
| `GET` | `/v1/sessions/{id}/messages/search` | Lului tona na tarsimpan (jaha sambing; MCP `search_messages`) |
| `GET` / `POST` | `/v1/messages/{id}/transcription` | Buat manang uji muse transkripsi Whisper |
| `GET` / `POST` | `/v1/webhooks` | Daftar manang bahen langganan webhook |
| `GET` / `PATCH` / `DELETE` | `/v1/webhooks/{id}` | Pariksa, pauba, manang sesa webhook |

> Tabel on do endpoint utama sambing. Daftar na lengkap (kontak, grup, reaksi, lokasi, media, metrik, dohot pairing) adong di `/openapi.yaml` manang `/docs` di instance muna, dohot di [versi Inggris](../en/README.md).

---

## 4. Webhook Martanda Tangan (HMAC-SHA256)

Event: `session.status`, `session.disconnected`, `message.received`, `message.sent`, `message.edited`, `message.revoked`, `message.ack`, `message.transcription.completed`, `message.transcription.failed`, `group.updated`, `chat.presence`, `chat.archived`.

Header di ganup panongosan (**at-least-once** dohot exponential backoff + jitter):
- `X-Relay-Event-Id`: ID event UUIDv7 stabil laho deduplikasi
- `X-Relay-Event-Type`: goar ni event
- `X-Relay-Timestamp`: timestamp Unix di detik
- `X-Relay-Signature`: `sha256=<hex(HMAC-SHA256(secret, "{timestamp}.{raw_body}"))>`

Molo event `message.received` manang `message.sent` mamboan media, `data` dohot mamboan `mime_type`, `filename`, `size` (bita), `media_id`, dohot `caption`. Nilai na so adong tinggal `null`. Langganan na default i ma `message.received`, `message.sent`, dohot `session.disconnected`; langganan `message.transcription.completed` / `message.transcription.failed` (manang `*`) laho manjalo transkripsi.

---

## 5. Transkripsi Lokal (Whisper) & Panyimpanan S3

- **Tona Soara:** didekode murni di Rust (Symphonia + `symphonia-opus` + Rubato 16 kHz mono, ndang porlu FFmpeg) jala ditranskripsi lokal marhite `whisper.cpp` (model `base` multibahasa). Audio na masuk, termasuk tona soara di chat tu diri sandiri ni akun na dipasang, masuk tu antrian otomatis. Langganan `message.transcription.completed` (manang `*`) laho manjalo transkripsi rap `message_id`, `chat_jid`, `from_me`, dohot `source`.
- **S3 / R2 / MinIO:** atur `MEDIA_STORAGE=s3`, `S3_BUCKET`, `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY`, dohot `S3_ENDPOINT_URL`.

---

## 6. Server MCP Lokal tu Agen AI (`v0.3.0+`)

Softagon Relay adong **MCP Server (Model Context Protocol)** Rust native marhite `rmcp`:

- **STDIO (mode lokal default):** dalanhon `softagon-relay mcp` (manang `softagon-relay mcp --stdio`). Sasude log dituju tu `stderr` asa `stdout` ias tu JSON-RPC.
- **Streamable HTTP:** dalanhon `softagon-relay mcp --http` manang aktifhon `MCP_HTTP_ENABLED=true` dohot `softagon-relay serve` — bind tu `127.0.0.1:8091/mcp` songon default (di Docker di pudi ni `-p 127.0.0.1:8091:8091`, atur `MCP_HTTP_HOST=0.0.0.0` + `MCP_ALLOW_CONTAINER_BIND=true`), tongtong mamareksa `Host`/`Origin` loopback dohot `Authorization: Bearer <RELAY_API_KEY>`.
- **Tools:** `list_sessions`, `create_session`, `create_pairing_link`, `request_pair_code`, `get_session_status`, `list_chats`, `search_messages`, `get_chat_messages`, `get_message_transcription`, `get_contact`, `list_contacts`, `save_contact`, `sync_contacts`, `check_whatsapp`, `get_profile_picture`, `list_groups`, `get_group_info`, `subscribe_presence`, `send_chat_presence`, `archive_chat`, `mark_read`, `send_text_message`, `send_media_message`, `send_reaction`, `send_location`, `send_contact`, `edit_message`, `revoke_message`, dohot `logout_session` / `delete_session` (**nonaktif sacara default** molo so `MCP_ALLOW_DESTRUCTIVE=true` + `confirm: true`).
- **Catatan audit:** ganup pamanggilan tool MCP dicatat tu `mcp_audit_log` di SQLite.

```json
{
  "mcpServers": {
    "softagon-relay": {
      "command": "docker",
      "args": [
        "run", "-i", "--rm",
        "-v", "relay-data:/data",
        "-e", "RELAY_API_KEY",
        "softagon/relay:latest",
        "mcp", "--stdio"
      ],
      "env": {
        "RELAY_API_KEY": "<tempel-kuncimu>"
      }
    }
  }
}
```

> Tu STDIO **mandiri** (molo so adong container `serve` na marjalan), tambahi `"-e", "MCP_RESTORE_SESSIONS=true"` di `args`. Molo container server marjalan, pangke **Streamable HTTP** di container na sarupa (`-p 127.0.0.1:8091:8091 -e MCP_HTTP_ENABLED=true -e MCP_HTTP_HOST=0.0.0.0 -e MCP_ALLOW_CONTAINER_BIND=true`).

### 6.2 Grok Bot, Pairing Tanpa Login & Fitur Agen (`v0.3.8+`)

- **Kit Siap Pakke Grok Bot:** tamba 1 klik marhite **[Tambahon tu Grok Bot](https://x.ai/bot/Xe4LpCGaepuE-J2BYH363)** manang ida [`docs/grok-bot.md`](../grok-bot.md) dohot [`integrations/grok-bot/TEMPLATE.md`](../../integrations/grok-bot/TEMPLATE.md) laho mamasang biner lokal di `/workspace/softagon-relay`.
- **Link Pairing Satongkin (`/pair/{token}`):** `POST /v1/sessions/{id}/pair-link` (manang MCP `create_pairing_link`) mambuka **QR Code** tanpa login `RELAY_API_KEY`, mambahen QR baru otomatis sahat tu 10 menit, jala adong `qr.png` dohot **kode 8 karakter** (`POST /v1/sessions/{id}/pair-code` / MCP `request_pair_code`).
- **Webhook Bearer & Header Kustom:** bahen `bearer_token` manang `auth_header_name`/`auth_header_value` di `POST`/`PATCH /v1/webhooks`. Alus `401`/`403` pintor mansohot mangulahi.
- **Konteks Pangkataion Lengkap:** adong `sender_name`, `sender_phone` (dohot resolusi `@lid`), alus ni tim sian HP (`from_me: true`, `source: "device_sync"`), tingki asli tanpa mambahen webhook di `is_history_sync`, jala `sticker`, `reaction`, `location`, dohot `contact`.
- **Alat MCP, REST & Pembaruan Mesin (`v0.4.0`–`v0.5.0`):** `reply_to_message_id`, `send_reaction`, `send_chat_presence`, `archive_chat`, `subscribe_presence`, `as_voice_note` (PTT), `sticker`, `send_location`, `send_contact`, `edit_message`, `revoke_message`, buku kontak persisten (`list_contacts`, `save_contact`, `sync_contacts` dohot sinkronisasi ias dung pairing), `check_whatsapp`, `get_profile_picture`, `list_groups` (dohot daftar anggota lengkap), `get_group_info`, `GET /v1/media/{media_id}`, `MEDIA_RETENTION_DAYS`, backup ganda `softagon-relay backup`, metrik Prometheus `GET /v1/metrics`, boaboa `session.disconnected`, migrasi otomatis riwayat `@lid`, fallback SQLite `quoted.text`, panggabungan tona marudut `WEBHOOK_COALESCE_SECONDS` (default global `0`; `4s` di kit Grok Bot), link `/pair/{token}` tahan di SQLite dung restart (hash SHA-256 + header keamanan), versi tarida di `/v1/health` dohot UI, hata eror di 10 bahasa, halaman `/console/mcp` khusus, mesin **`whatsapp-rust 0.8.0`** tu **WhatsApp Business / Coexistence**, biner natif terverifikasi SHA-256 tu **`linux-x86_64` & `linux-arm64`** (Whisper portabel `GGML_NATIVE=OFF` + Konsol di bagasanna), `RELAY_API_KEY_FILE` (`chmod 600` / Docker secrets), dohot `RELAY_ENV_FILE`.

---

## 7. Benchmark Produksi Sintong (Uji Stabilitas 8 Jom Nonstop)

Diukur di produksi sintong (**2026-11-27/28**, 16 pamareksaan ganup 30 menit, `linux/amd64`, `--features whisper`, 1 akun WhatsApp aktif):

| Indikator | Hasil Pangukuran (8 Jom Nonstop) |
|---|---|
| **RAM kondisi stabil** | **31,7–32,1 MiB** (ndang adong memori bocor dung 8 jom) |
| **RAM puncak (Whisper `base` aktif)** | **286,4 MiB**, otomatis turun mulak tu **~32 MiB** tingki so adong ulaon |
| **Rata-rata CPU** | **0,04%–0,19%** |
| **Webhook tartongos (Bearer + HMAC)** | **1.083** (`0` gagal auth, `0` bocor `status@broadcast`) |
| **Resolusi `@lid` → nomor telepon** | **100% (`127/127`)** di chat pribadi dohot grup |
| **Transkripsi audio offline (CPU)** | **100% (`5/5`)**, sahat tu **4,5× umhatop sian tingki sintong** |
| **Eror kritis (`ERROR`) di 8 jom** | **`0`** (sambung torus umleleng: **6 jom 20 menit**) |

---

## 8. Pangurupion & Kontak

Porlu pangurupion khusus, integrasi kustom, manang rekayasa AI & WhatsApp?  
Buka **[softagon.com.br](https://softagon.com.br)** jala hubungi tim **Softagon Sistemas**.
