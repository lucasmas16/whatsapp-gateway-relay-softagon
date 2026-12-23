# Dokumentasi Rasmi — Softagon Relay (Bahasa Melayu)

> Bahasa: [Português (BR)](../pt-BR/README.md) · [English](../en/README.md) · [Español](../es/README.md) · [Français](../fr/README.md) · [Bahasa Indonesia](../id/README.md) · [Basa Betawi](../bew/README.md) · [Basa Sunda](../su/README.md) · [Basa Jawa](../jv/README.md) · [Hata Batak Toba](../bbc/README.md) · **Bahasa Melayu**

**Apakah itu Softagon Relay?**  
**Softagon Relay** ialah **gerbang HTTP API WhatsApp Web** sumber terbuka dan hos sendiri (self-hosted) yang dibina dalam **Rust** oleh **[Softagon Sistemas](https://softagon.com.br)**. Ia berjalan sebagai **satu bekas Docker (~55 MB)** atau **binari asli Linux (`x86_64` / `arm64`)** — kedua-duanya mempunyai **100% ciri yang sama**: **SQLite (WAL)** terbenam, **Konsol Web bergaya Raycast** di `/console`, storan media **Setempat atau S3/R2/MinIO**, **webhook bertandatangan HMAC-SHA256**, **OpenAPI 3.2.1**, dan **transkripsi nota suara berbilang bahasa luar talian** dikuasakan oleh `whisper.cpp` (didayakan secara lalai).

- **Laman Web Rasmi & Hubungi:** <https://softagon.com.br>
- **Docker Hub:** <https://hub.docker.com/r/softagon/relay> (`softagon/relay:latest`)
- **Kod Sumber (GitHub):** <https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon>
- **Changelog & Pelan Hala Tuju:** [CHANGELOG.md](../../CHANGELOG.md) *(termasuk **aplikasi Desktop Tauri** akan datang untuk Windows, Linux & macOS — [buka Isu](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/issues/new) jika anda memerlukannya!)*
- **Lesen:** Apache-2.0

---

## 1. Mula Pantas (Docker atau Binari Asli)

```bash
KEY="$(openssl rand -hex 32)" && echo "RELAY_API_KEY=$KEY" && docker run -d \
  --name softagon-relay \
  --restart unless-stopped \
  -p 127.0.0.1:8080:8080 \
  -v relay-data:/data \
  -e RELAY_API_KEY="$KEY" \
  softagon/relay:latest
```

Buka **Konsol Web** di `http://localhost:8080/console` (atau `/manager`, yang dialihkan secara automatik) dan masukkan `RELAY_API_KEY` anda.

### Docker Compose Diperkukuh
Gunakan [compose.yaml](../../compose.yaml) repositori (`read_only: true`, `cap_drop: ALL`, `no-new-privileges:true`, UID bukan root `10001`).

### Binari Asli (Tanpa Docker & Persekitaran Sandbox AI)
Menjalankan di Linux tanpa Docker, Raspberry Pi, atau **komputer awan / sandbox AI** (seperti **Meta Use AI / Muse** atau **Grok Bot**, yang hanya mengekalkan `~/workspace` atau `/workspace`)?

Setiap [GitHub Release](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/releases) menerbitkan binari asli yang disahkan untuk **`linux-x86_64`** dan **`linux-arm64`** (`.tar.gz` + `.sha256`) dengan **100% pariti ciri Docker** — **Whisper didayakan secara lalai** (dimuatkan atas permintaan dan dilepaskan semasa melahu), Konsol Web 10 bahasa, SQLite WAL, dan kesemua 30 alat MCP.

- Simpan binari, `.env`, kunci dalam fail `chmod 600` (`RELAY_API_KEY_FILE` bermula `v0.4.13`), SQLite, dan model Whisper dalam folder berterusan anda (`$HOME/workspace/softagon-relay` atau `/workspace/softagon-relay`), ikat ke `127.0.0.1`, kekalkan `MCP_ALLOW_DESTRUCTIVE=false`, dan jalankan dari mana-mana direktori dengan `RELAY_ENV_FILE`.
- Dalam persekitaran gelung balik (loopback) tanpa port awam, lengkapkan pemautan menggunakan **kod 8 aksara** (`POST /v1/sessions/{id}/pair-code` / MCP `request_pair_code`) atau `/pair/{token}/qr.png` (menyokong WhatsApp peribadi dan **WhatsApp Business / Coexistence**).
- Panduan lengkap langkah demi langkah: **[Native Binary & AI Sandboxes](../native-and-sandboxes.md)**.

---

## 2. Panduan Visual Konsol Web (`/console`)

Konsol Web terbenam direka dalam susun atur keutamaan papan kekunci **berinspirasi Raycast**, menyokong penukaran bahasa serta-merta (**10 bahasa:** `PT / EN / ES / FR / ID / BEW / SU / JV / BTK / MS`) dan tema **Cerah / Gelap**.

### 2.1 Log Masuk (`/console/login`)
Masukkan hanya kunci yang dikonfigurasikan dalam `RELAY_API_KEY` (tiada nama pengguna atau e-mel diperlukan). Ia dihantar sebagai token `Bearer` dan boleh diingati secara pilihan dalam pelayar anda.

![Skrin Log Masuk Softagon Relay](../images/ms/login.png)

### 2.2 Utama & Bar Arahan (`/console`)
Semak kesihatan pelayan secara langsung (`Sihat · N sesi`), lompat ke senarai sesi dengan satu klik, atau taip sebarang nombor WhatsApp dan tekan `↵` untuk memulakan pemautan.

![Utama dan Bar Arahan Softagon Relay](../images/ms/home.png)

### 2.3 Sambung Nombor Baharu melalui Kod QR atau Kod 8 Aksara (`/console/connect`)
Setelah sesi dicipta, kod QR SVG langsung muncul dengan kira detik muat semula automatik (tekan `r` untuk menjana semula serta-merta), bersama tab **kod 8 aksara** untuk memaut terus dari telefon tanpa kamera. Pada telefon anda, buka **WhatsApp → Peranti terpaut → Pautkan peranti** (menyokong akaun peribadi dan **WhatsApp Business / Coexistence** melalui `whatsapp-rust 0.8.0`). Ralat protokol dipaparkan dalam kesemua 10 bahasa Console dan peranti terpaut dipaparkan sebagai **Softagon Relay**.

![Skrin Pemautan Kod QR Softagon Relay](../images/ms/connect.png)

### 2.4 Pengurusan Sesi & Mesej Ujian (`/console/sessions`)
Urus semua akaun WhatsApp yang disambungkan dari satu tempat:
- Salin **ID** dan **JID** sesi dengan satu klik.
- Pantau status **Integrasi** secara langsung (lencana Whisper setempat, storan media, webhook, dan pintasan terus ke **Pelayan MCP**).
- Klik **Hantar mesej** untuk menghantar mesej ujian langsung dengan pengesahan nombor antarabangsa dan resolusi automatik digit mudah alih bagi Brazil, Mexico, dan Argentina (BR/MX/AR).
- Buka **Tindakan (`⌘K` / `Ctrl+K`)** untuk memulakan semula, menyambung semula, log keluar, atau **memadam sesi yang terputus** (sesi yang sedang disambungkan dilindungi daripada pemadaman tidak sengaja).

![Skrin Pengurusan Sesi Softagon Relay](../images/ms/session.png)

### 2.5 Acara & Webhook (`/console/events`)
Daftar URL webhook untuk menerima acara masa nyata merentas semua **12 jenis acara** (`session.status`, `session.disconnected`, `message.received`, `message.sent`, `message.edited`, `message.revoked`, `message.ack`, `message.transcription.completed`, `message.transcription.failed`, `group.updated`, `chat.presence`, `chat.archived`). Relay menjana rahsia HMAC-SHA256 secara automatik dan mengesahkan pengepala pengesahan tersuai lebih awal.

![Skrin Acara dan Webhook Softagon Relay](../images/ms/events.png)

### 2.6 Rujukan API Interaktif (`/console/api`)
Dijana secara langsung daripada `/openapi.yaml` (juga tersedia di **`/openapi.json`** untuk ejen AI, n8n, Postman, dan SDK). Tapis titik akhir, salin petikan kod **cURL, JavaScript, Python, dan PHP**, dan jalankan permintaan sebenar (`⌘↵` / `Ctrl+↵`).

![Skrin Rujukan API Interaktif Softagon Relay](../images/ms/api.png)

### 2.7 Dokumentasi Pelayan MCP (`/console/mcp`)
Tukar antara **API** dan **MCP** terus daripada penukar di bahagian atas (atau tekan `g` kemudian `m`). Salin konfigurasi JSON sedia guna untuk **Streamable HTTP**, **stdio (Docker)**, dan **stdio (Binari)** (dengan pilihan memaparkan kunci semasa) dan cari kesemua **30 alat MCP natif** bersama lencana keselamatan, parameter, dan contoh muatan.

![Skrin Dokumentasi Pelayan MCP Softagon Relay](../images/ms/mcp.png)

### Pintasan Papan Kekunci
| Pintasan | Tindakan |
|---|---|
| `⌘K` / `Ctrl+K` | Buka bar arahan atau panel tindakan sesi |
| `/` | Fokus carian |
| `n` | Sambung nombor baharu |
| `g` kemudian `s` / `e` / `a` / `m` | Pergi ke Sesi / Acara / API / MCP |
| `r` | Jana semula Kod QR di skrin Sambung |
| `?` | Paparkan helaian pintasan |

---

## 3. API HTTP (`/v1`) & Pengesahan

Semua laluan `/v1/*` (kecuali `GET /v1/health` awam) memerlukan:

```http
Authorization: Bearer <RELAY_API_KEY>
```

| Kaedah | Titik Akhir | Tujuan |
|---|---|---|
| `GET` | `/v1/health` | Semakan kesihatan pelayan (awam) |
| `GET` / `POST` | `/v1/sessions` | Senarai atau cipta sesi |
| `GET` / `DELETE` | `/v1/sessions/{id}` | Butiran atau padam sesi terputus (`409` jika bersambung) |
| `GET` | `/v1/sessions/{id}/qr` · `/qr.svg` | Muatan QR pemautan (JSON atau SVG) |
| `GET` | `/v1/sessions/{id}/status` | Status sambungan langsung |
| `POST` | `/v1/sessions/{id}/reconnect` | Mula semula dan mulakan kitaran QR baharu |
| `POST` | `/v1/sessions/{id}/logout` | Nyahpaut peranti WhatsApp |
| `POST` | `/v1/sessions/{id}/messages/text` | Hantar teks (menyokong `Idempotency-Key`) |
| `POST` | `/v1/sessions/{id}/messages/media` | Hantar imej, video, audio, atau dokumen |
| `GET` | `/v1/messages/{id}` | Dapatkan status & metadata mesej |
| `GET` | `/v1/sessions/{id}/chats` | Senaraikan perbualan (baca sahaja) |
| `GET` | `/v1/sessions/{id}/chats/{chat_jid}/messages` | Baca sejarah tersimpan (baca sahaja; MCP `get_chat_messages`) |
| `GET` | `/v1/sessions/{id}/messages/search` | Cari mesej tersimpan (baca sahaja; MCP `search_messages`) |
| `GET` / `POST` | `/v1/messages/{id}/transcription` | Dapatkan atau cuba semula transkripsi Whisper |
| `GET` / `POST` | `/v1/webhooks` | Senarai atau cipta langganan webhook |
| `GET` / `PATCH` / `DELETE` | `/v1/webhooks/{id}` | Periksa, kemas kini, atau padam webhook |

> Jadual ini menunjukkan titik akhir utama. Senarai lengkap (kenalan, kumpulan, reaksi, lokasi, media, metrik dan pemautan) terdapat dalam `/openapi.yaml` atau `/docs` pada instans anda, dan dalam [versi bahasa Inggeris](../en/README.md).

---

## 4. Webhook Bertandatangan (HMAC-SHA256)

Acara: `session.status`, `session.disconnected`, `message.received`, `message.sent`, `message.edited`, `message.revoked`, `message.ack`, `message.transcription.completed`, `message.transcription.failed`, `group.updated`, `chat.presence`, `chat.archived`.

Pengepala pada setiap penghantaran (**at-least-once** dengan exponential backoff + jitter):
- `X-Relay-Event-Id`: ID acara UUIDv7 stabil untuk penyahduplikasian
- `X-Relay-Event-Type`: nama acara
- `X-Relay-Timestamp`: cap masa Unix dalam saat
- `X-Relay-Signature`: `sha256=<hex(HMAC-SHA256(secret, "{timestamp}.{raw_body}"))>`

Apabila acara `message.received` atau `message.sent` membawa media, `data` juga merangkumi `mime_type`, `filename`, `size` (bait), `media_id` dan `caption`. Nilai yang tiada kekal `null`. Langganan lalai ialah `message.received`, `message.sent` dan `session.disconnected`; langgan `message.transcription.completed` / `message.transcription.failed` (atau `*`) untuk menerima transkripsi.

---

## 5. Transkripsi Setempat (Whisper) & Storan S3

- **Nota Suara:** dinyahkod dalam Rust tulen (Symphonia + `symphonia-opus` + Rubato 16 kHz mono, tanpa FFmpeg) dan ditranskripsi secara setempat dengan `whisper.cpp` (model `base` berbilang bahasa). Audio masuk, termasuk nota suara dalam sembang dengan diri sendiri akaun terpaut, dimasukkan ke baris gilir secara automatik. Langgan `message.transcription.completed` (atau `*`) untuk menerima transkripsi bersama `message_id`, `chat_jid`, `from_me` dan `source`.
- **S3 / R2 / MinIO:** tetapkan `MEDIA_STORAGE=s3`, `S3_BUCKET`, `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY`, dan `S3_ENDPOINT_URL`.

---

## 6. Pelayan MCP Setempat untuk Ejen AI (`v0.3.0+`)

Softagon Relay disertakan dengan **MCP Server (Model Context Protocol)** Rust natif dikuasakan oleh `rmcp`:

- **STDIO (mod setempat lalai):** jalankan `softagon-relay mcp` (atau `softagon-relay mcp --stdio`). Semua log dihalakan ke `stderr` supaya `stdout` kekal bersih untuk JSON-RPC.
- **Streamable HTTP:** jalankan `softagon-relay mcp --http` atau dayakan `MCP_HTTP_ENABLED=true` bersama `softagon-relay serve` — ikat ke `127.0.0.1:8091/mcp` secara lalai (dalam Docker di sebalik `-p 127.0.0.1:8091:8091`, tetapkan `MCP_HTTP_HOST=0.0.0.0` + `MCP_ALLOW_CONTAINER_BIND=true`), sentiasa menguatkuasakan pengesahan `Host`/`Origin` loopback dan `Authorization: Bearer <RELAY_API_KEY>`.
- **Alat (Tools):** `list_sessions`, `create_session`, `create_pairing_link`, `request_pair_code`, `get_session_status`, `list_chats`, `search_messages`, `get_chat_messages`, `get_message_transcription`, `get_contact`, `list_contacts`, `save_contact`, `sync_contacts`, `check_whatsapp`, `get_profile_picture`, `list_groups`, `get_group_info`, `subscribe_presence`, `send_chat_presence`, `archive_chat`, `mark_read`, `send_text_message`, `send_media_message`, `send_reaction`, `send_location`, `send_contact`, `edit_message`, `revoke_message`, serta `logout_session` / `delete_session` (**dinyahdayakan secara lalai** melainkan `MCP_ALLOW_DESTRUCTIVE=true` + `confirm: true`).
- **Jejak audit:** setiap pemanggilan alat MCP direkodkan ke `mcp_audit_log` dalam SQLite.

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
        "RELAY_API_KEY": "<tampal-kunci-anda>"
      }
    }
  }
}
```

> Untuk STDIO **kendiri** (apabila tiada bekas `serve` sedang berjalan), tambah `"-e", "MCP_RESTORE_SESSIONS=true"` pada `args`. Jika bekas pelayan sedang berjalan, gunakan **Streamable HTTP** dalam bekas yang sama (`-p 127.0.0.1:8091:8091 -e MCP_HTTP_ENABLED=true -e MCP_HTTP_HOST=0.0.0.0 -e MCP_ALLOW_CONTAINER_BIND=true`).

### 6.2 Grok Bot, Pemautan Tanpa Log Masuk & Ciri Ejen (`v0.3.8+`)

- **Kit Sedia Guna Grok Bot:** import 1 klik dengan **[Tambah ke Grok Bot](https://x.ai/bot/Xe4LpCGaepuE-J2BYH363)** atau lihat [`docs/grok-bot.md`](../grok-bot.md) dan [`integrations/grok-bot/TEMPLATE.md`](../../integrations/grok-bot/TEMPLATE.md) untuk memasang binari asli di `/workspace/softagon-relay`.
- **Pautan Pemautan Sementara (`/pair/{token}`):** `POST /v1/sessions/{id}/pair-link` (atau MCP `create_pairing_link`) membuka **Kod QR** terus tanpa log masuk atau mendedahkan `RELAY_API_KEY`, memperbaharui kitaran QR tamat tempoh secara automatik sehingga 10 minit, serta menyediakan `qr.png` dan **kod 8 aksara** (`POST /v1/sessions/{id}/pair-code` / MCP `request_pair_code`).
- **Webhook Bearer & Pengepala Tersuai:** hantarkan `bearer_token` atau `auth_header_name`/`auth_header_value` pada `POST`/`PATCH /v1/webhooks`. Respons `401`/`403` menghentikan cubaan semula serta-merta.
- **Konteks Perbualan Lengkap:** merangkumi `sender_name`, `sender_phone` (termasuk resolusi `@lid`), balasan pasukan daripada telefon (`from_me: true`, `source: "device_sync"`), cap masa sebenar tanpa mencetuskan webhook bagi `is_history_sync`, serta mesej `sticker`, `reaction`, `location` dan `contact`.
- **Alat MCP, Titik Akhir REST & Naik Taraf Enjin (`v0.4.0`–`v0.5.0`):** `reply_to_message_id`, `send_reaction`, `send_chat_presence`, `archive_chat`, `subscribe_presence`, `as_voice_note` (PTT), `sticker`, `send_location`, `send_contact`, `edit_message`, `revoke_message`, direktori kenalan berterusan (`list_contacts`, `save_contact`, `sync_contacts` dengan penyegerakan bersih selepas pemautan), `check_whatsapp`, `get_profile_picture`, `list_groups` (dengan senarai peserta penuh), `get_group_info`, `GET /v1/media/{media_id}`, `MEDIA_RETENTION_DAYS`, sandaran dwi-DB `softagon-relay backup`, metrik Prometheus `GET /v1/metrics`, amaran `session.disconnected`, migrasi automatik sejarah `@lid`, fallback SQLite `quoted.text`, penggabungan mesej berturutan `WEBHOOK_COALESCE_SECONDS` (lalai global `0`; `4s` dalam kit Grok Bot), pautan `/pair/{token}` kekal dalam SQLite selepas mula semula (hash SHA-256 + pengepala keselamatan), versi dipaparkan pada `/v1/health` & UI, ralat protokol setempat dalam 10 bahasa, halaman `/console/mcp` khusus, enjin **`whatsapp-rust 0.8.0`** dengan sokongan penuh **WhatsApp Business / Coexistence**, binari asli yang disahkan SHA-256 untuk **`linux-x86_64` & `linux-arm64`** (Whisper mudah alih `GGML_NATIVE=OFF` + Konsol terbenam), `RELAY_API_KEY_FILE` (`chmod 600` / rahsia Docker), dan `RELAY_ENV_FILE`.

---

## 7. Penanda Aras Pengeluaran Sebenar (Ujian Ketahanan 8 Jam Berterusan)

Diukur dalam pengeluaran sebenar (**2026-11-27/28**, 16 semakan setiap 30 minit, `linux/amd64`, `--features whisper`, 1 akaun WhatsApp aktif):

| Metrik | Keputusan Diukur (8 Jam Berterusan) |
|---|---|
| **RAM keadaan stabil** | **31.7–32.1 MiB** (sifar kebocoran memori selepas 8 jam) |
| **RAM puncak (Whisper `base` aktif)** | **286.4 MiB** dengan pelepasan automatik semasa melahu kembali ke **~32 MiB** |
| **Purata CPU** | **0.04%–0.19%** |
| **Webhook dihantar (Bearer + HMAC)** | **1,083** (`0` kegagalan auth, `0` kebocoran `status@broadcast`) |
| **Resolusi `@lid` → nombor telefon** | **100% (`127/127`)** merentas sembang peribadi dan kumpulan |
| **Transkripsi audio luar talian (CPU)** | **100% (`5/5`)**, sehingga **4.5× lebih pantas daripada masa nyata** |
| **Ralat kritikal (`ERROR`) dalam 8 jam** | **`0`** (sambungan berterusan paling lama: **6 jam 20 minit**) |

---

## 8. Sokongan & Hubungi

Perlukan sokongan khusus, integrasi tersuai, atau kejuruteraan AI & pemesejan?  
Layari **[softagon.com.br](https://softagon.com.br)** dan berhubung dengan pasukan **Softagon Sistemas**.
