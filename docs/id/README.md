# Dokumentasi Resmi — Softagon Relay (Bahasa Indonesia)

> Bahasa: [Português (BR)](../pt-BR/README.md) · [English](../en/README.md) · [Español](../es/README.md) · [Français](../fr/README.md) · **Bahasa Indonesia** · [Basa Betawi](../bew/README.md) · [Basa Sunda](../su/README.md) · [Basa Jawa](../jv/README.md) · [Hata Batak Toba](../bbc/README.md) · [Bahasa Melayu](../ms/README.md)

**Apa itu Softagon Relay?**  
**Softagon Relay** adalah **gateway HTTP API WhatsApp Web** open-source dan self-hosted yang dibangun dengan **Rust** oleh **[Softagon Sistemas](https://softagon.com.br)**. Berjalan sebagai **satu container Docker (~55 MB)** atau **biner Linux natif (`x86_64` / `arm64`)** — keduanya dengan **100% fitur yang sama**: **SQLite (WAL)** tertanam, **Konsol Web bergaya Raycast** di `/console`, penyimpanan media **Lokal atau S3/R2/MinIO**, **webhook bertanda tangan HMAC-SHA256**, **OpenAPI 3.2.1**, dan **transkripsi pesan suara multibahasa offline** bertenaga `whisper.cpp` (aktif secara default).

- **Situs Resmi & Kontak:** <https://softagon.com.br>
- **Docker Hub:** <https://hub.docker.com/r/softagon/relay> (`softagon/relay:latest`)
- **Kode Sumber (GitHub):** <https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon>
- **Changelog & Roadmap:** [CHANGELOG.md](../../CHANGELOG.md) *(termasuk rencana **aplikasi Desktop Tauri** untuk Windows, Linux & macOS — [buka Issue](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/issues/new) jika Anda membutuhkannya!)*
- **Lisensi:** Apache-2.0

---

## 1. Mulai Cepat (Docker atau Biner Natif)

```bash
KEY="$(openssl rand -hex 32)" && echo "RELAY_API_KEY=$KEY" && docker run -d \
  --name softagon-relay \
  --restart unless-stopped \
  -p 127.0.0.1:8080:8080 \
  -v relay-data:/data \
  -e RELAY_API_KEY="$KEY" \
  softagon/relay:latest
```

Buka **Konsol Web** di `http://localhost:8080/console` (atau `/manager`, yang dialihkan otomatis) dan masukkan `RELAY_API_KEY` Anda.

### Docker Compose Terproteksi
Gunakan [compose.yaml](../../compose.yaml) dari repositori (`read_only: true`, `cap_drop: ALL`, `no-new-privileges:true`, UID non-root `10001`).

### Biner Natif (Tanpa Docker & Sandbox AI)
Menjalankan di Linux tanpa Docker, Raspberry Pi, atau **komputer cloud / sandbox AI** (seperti **Meta Use AI / Muse** atau **Grok Bot**, di mana hanya `~/workspace` atau `/workspace` yang persisten)?

Setiap [GitHub Release](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/releases) menyertakan biner natif terverifikasi untuk **`linux-x86_64`** dan **`linux-arm64`** (`.tar.gz` + `.sha256`) dengan **100% paritas fitur Docker** — **Whisper aktif secara default** (dimuat sesuai permintaan dan dibersihkan saat idle), Konsol Web 10 bahasa, SQLite WAL, dan seluruh 30 alat MCP.

- Simpan biner, `.env`, kunci dalam file `chmod 600` (`RELAY_API_KEY_FILE` di `v0.4.13+`), SQLite, dan model Whisper di folder persisten Anda (`$HOME/workspace/softagon-relay` atau `/workspace/softagon-relay`), ikat ke `127.0.0.1`, biarkan `MCP_ALLOW_DESTRUCTIVE=false`, lalu jalankan dari direktori mana saja dengan `RELAY_ENV_FILE`.
- Di lingkungan loopback tanpa port publik, lakukan pairing lewat **kode 8 karakter** (`POST /v1/sessions/{id}/pair-code` / MCP `request_pair_code`) atau `/pair/{token}/qr.png` (mendukung WhatsApp pribadi dan **WhatsApp Business / Coexistence**).
- Panduan lengkap langkah demi langkah: **[Native Binary & AI Sandboxes](../native-and-sandboxes.md)**.

---

## 2. Panduan Visual Konsol Web (`/console`)

Konsol Web tertanam dirancang dengan tata letak keyboard-first **bergaya Raycast**, mendukung pergantian bahasa instan (**10 bahasa:** `PT / EN / ES / FR / ID / BEW / SU / JV / BTK / MS`) serta tema **Terang / Gelap**.

### 2.1 Masuk (`/console/login`)
Masukkan hanya kunci yang dikonfigurasi pada `RELAY_API_KEY` (tanpa nama pengguna atau email). Kunci dikirim sebagai token `Bearer` dan dapat disimpan secara opsional di browser Anda.

![Layar Masuk Softagon Relay](../images/id/login.png)

### 2.2 Beranda & Bilah Perintah (`/console`)
Pantau kesehatan server secara langsung (`Sehat · N sesi`), buka daftar sesi dengan satu klik, atau ketik nomor WhatsApp (dengan pemformatan & validasi internasional otomatis) lalu tekan `↵` untuk mulai menautkan.

![Beranda dan Bilah Perintah Softagon Relay](../images/id/home.png)

### 2.3 Hubungkan Nomor Baru via Kode QR atau Kode 8 Karakter (`/console/connect`)
Setelah sesi dibuat, kode QR SVG langsung tampil dengan hitung mundur pembaruan otomatis (tekan `r` untuk membuat ulang segera), bersama tab **kode 8 karakter** untuk menautkan langsung dari ponsel tanpa kamera. Di ponsel Anda, buka **WhatsApp → Perangkat tertaut → Tautkan perangkat** (mendukung WhatsApp pribadi dan **WhatsApp Business / Coexistence** melalui `whatsapp-rust 0.8.0`). Pesan kesalahan protokol ditampilkan dalam 10 bahasa Console dan perangkat tertaut muncul sebagai **Softagon Relay**.

![Layar Penautan Kode QR Softagon Relay](../images/id/connect.png)

### 2.4 Manajemen Sesi & Pesan Uji (`/console/sessions`)
Kelola seluruh akun WhatsApp yang terhubung dari satu tempat:
- Salin **ID** dan **JID** sesi dalam satu klik.
- Pantau status **Integrasi** secara langsung (badge Whisper terlokalisasi, penyimpanan media, webhook, dan pintasan langsung ke **Server MCP**).
- Klik **Kirim pesan** untuk mengirim pesan uji langsung dengan validasi nomor internasional dan resolusi otomatis digit seluler untuk Brasil, Meksiko, dan Argentina (BR/MX/AR).
- Buka **Aksi (`⌘K` / `Ctrl+K`)** untuk memulai ulang, menghubungkan kembali, keluar, atau **menghapus sesi yang terputus** (sesi aktif terlindungi dari penghapusan tidak sengaja).

![Layar Manajemen Sesi Softagon Relay](../images/id/session.png)

### 2.5 Event & Webhook (`/console/events`)
Daftarkan URL webhook untuk menerima event secara real-time di seluruh **12 jenis event** (`session.status`, `session.disconnected`, `message.received`, `message.sent`, `message.edited`, `message.revoked`, `message.ack`, `message.transcription.completed`, `message.transcription.failed`, `group.updated`, `chat.presence`, `chat.archived`). Relay otomatis membuat secret HMAC-SHA256, memvalidasi header autentikasi kustom sejak awal, dan memudahkan pengaktifan atau penghapusan langganan.

![Layar Event dan Webhook Softagon Relay](../images/id/events.png)

### 2.6 Referensi API Interaktif (`/console/api`)
Dihasilkan langsung dari `/openapi.yaml` (juga tersedia di **`/openapi.json`** untuk integrasi langsung dengan agen AI, n8n, Postman, dan SDK). Saring endpoint, salin potongan kode **cURL, JavaScript, Python, dan PHP**, lalu jalankan permintaan nyata ke instance Anda (`⌘↵` / `Ctrl+↵`).

![Layar Referensi API Interaktif Softagon Relay](../images/id/api.png)

### 2.7 Dokumentasi Server MCP (`/console/mcp`)
Beralih antara **API** dan **MCP** langsung dari bilah atas (atau tekan `g` lalu `m`). Salin konfigurasi JSON siap pakai untuk **Streamable HTTP**, **stdio (Docker)**, dan **stdio (Biner)** (dengan opsi menampilkan kunci saat ini), serta cari seluruh **30 alat MCP native** beserta lencana keamanan, parameter, dan contoh payload.

![Layar Dokumentasi Server MCP Softagon Relay](../images/id/mcp.png)

### Pintasan Keyboard
| Pintasan | Aksi |
|---|---|
| `⌘K` / `Ctrl+K` | Buka bilah perintah atau panel aksi sesi |
| `/` | Fokus pencarian |
| `n` | Hubungkan nomor baru |
| `g` lalu `s` / `e` / `a` / `m` | Buka Sesi / Event / API / MCP |
| `r` | Buat ulang Kode QR di layar Hubungkan |
| `?` | Tampilkan daftar pintasan |

---

## 3. API HTTP (`/v1`) & Autentikasi

Semua rute `/v1/*` (kecuali `GET /v1/health` yang bersifat publik) memerlukan:

```http
Authorization: Bearer <RELAY_API_KEY>
```

| Metode | Endpoint | Fungsi |
|---|---|---|
| `GET` | `/v1/health` | Pemeriksaan liveness/readiness server (publik) |
| `GET` / `POST` | `/v1/sessions` | Daftar atau buat sesi |
| `GET` / `DELETE` | `/v1/sessions/{id}` | Ambil detail atau hapus sesi terputus (`409` jika masih terhubung) |
| `GET` | `/v1/sessions/{id}/qr` · `/qr.svg` | Payload QR penautan (JSON atau SVG) |
| `GET` | `/v1/sessions/{id}/status` | Status koneksi langsung |
| `POST` | `/v1/sessions/{id}/reconnect` | Mulai ulang dan buat siklus QR baru |
| `POST` | `/v1/sessions/{id}/logout` | Putuskan tautan perangkat WhatsApp |
| `POST` | `/v1/sessions/{id}/messages/text` | Kirim teks (mendukung `Idempotency-Key`) |
| `POST` | `/v1/sessions/{id}/messages/media` | Kirim gambar, video, audio, atau dokumen |
| `GET` | `/v1/messages/{id}` | Ambil status & metadata pesan |
| `GET` | `/v1/sessions/{id}/chats` | Daftar percakapan (hanya-baca) |
| `GET` | `/v1/sessions/{id}/chats/{chat_jid}/messages` | Baca riwayat tersimpan (hanya-baca; MCP `get_chat_messages`) |
| `GET` | `/v1/sessions/{id}/messages/search` | Cari pesan tersimpan (hanya-baca; MCP `search_messages`) |
| `GET` / `POST` | `/v1/messages/{id}/transcription` | Ambil atau ulangi transkripsi Whisper |
| `GET` / `POST` | `/v1/webhooks` | Daftar atau buat langganan webhook |
| `GET` / `PATCH` / `DELETE` | `/v1/webhooks/{id}` | Periksa, ubah, atau hapus webhook |

> Tabel ini menampilkan endpoint utama. Daftar lengkap (kontak, grup, reaksi, lokasi, media, metrik, dan pairing) tersedia di `/openapi.yaml` atau `/docs` pada instance Anda, serta di [versi bahasa Inggris](../en/README.md).

---

## 4. Webhook Bertanda Tangan (HMAC-SHA256)

Event: `session.status`, `session.disconnected`, `message.received`, `message.sent`, `message.edited`, `message.revoked`, `message.ack`, `message.transcription.completed`, `message.transcription.failed`, `group.updated`, `chat.presence`, `chat.archived`.

Header pada setiap pengiriman (**at-least-once** dengan exponential backoff + jitter):
- `X-Relay-Event-Id`: ID event UUIDv7 stabil untuk deduplikasi
- `X-Relay-Event-Type`: nama event
- `X-Relay-Timestamp`: timestamp Unix dalam detik
- `X-Relay-Signature`: `sha256=<hex(HMAC-SHA256(secret, "{timestamp}.{raw_body}"))>`

Jika event `message.received` atau `message.sent` membawa media, `data` juga menyertakan `mime_type`, `filename`, `size` (bita), `media_id`, dan `caption`. Nilai yang tidak ada tetap `null`. Langganan default adalah `message.received`, `message.sent`, dan `session.disconnected`; berlangganan `message.transcription.completed` / `message.transcription.failed` (atau `*`) untuk menerima transkripsi.

---

## 5. Transkripsi Lokal (Whisper) & Penyimpanan S3

- **Pesan Suara:** didekode murni dalam Rust (Symphonia + `symphonia-opus` + Rubato 16 kHz mono, tanpa FFmpeg) dan ditranskripsi secara lokal dengan `whisper.cpp` (model `base` multibahasa, dimuat sesuai permintaan dan dibongkar setelah idle). Audio masuk, termasuk pesan suara di chat dengan diri sendiri pada akun yang tertaut, masuk antrean secara otomatis. Berlangganan `message.transcription.completed` (atau `*`) untuk menerima transkripsi bersama `message_id`, `chat_jid`, `from_me`, dan `source`.
- **S3 / R2 / MinIO:** atur `MEDIA_STORAGE=s3`, `S3_BUCKET`, `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY`, dan `S3_ENDPOINT_URL`.

---

## 6. Server MCP Lokal untuk Agen AI (`v0.3.0+`)

Softagon Relay menyertakan **MCP Server (Model Context Protocol)** Rust native bertenaga `rmcp`, memanggil `RelayService` bersama secara langsung (tanpa ketergantungan HTTP REST):

- **STDIO (mode lokal default):** jalankan `softagon-relay mcp` (atau `softagon-relay mcp --stdio`). Semua log diarahkan ke `stderr` agar `stdout` tetap bersih untuk JSON-RPC.
- **Streamable HTTP:** jalankan `softagon-relay mcp --http` atau aktifkan `MCP_HTTP_ENABLED=true` bersama `softagon-relay serve` — bind ke `127.0.0.1:8091/mcp` secara default (di Docker di balik `-p 127.0.0.1:8091:8091`, atur `MCP_HTTP_HOST=0.0.0.0` + `MCP_ALLOW_CONTAINER_BIND=true`), selalu menegakkan validasi `Host`/`Origin` loopback dan `Authorization: Bearer <RELAY_API_KEY>`.
- **Alat (Tools):** `list_sessions`, `create_session`, `create_pairing_link`, `request_pair_code`, `get_session_status`, `list_chats`, `search_messages`, `get_chat_messages`, `get_message_transcription`, `get_contact`, `list_contacts`, `save_contact`, `sync_contacts`, `check_whatsapp`, `get_profile_picture`, `list_groups`, `get_group_info`, `subscribe_presence`, `send_chat_presence`, `archive_chat`, `mark_read`, `send_text_message`, `send_media_message`, `send_reaction`, `send_location`, `send_contact`, `edit_message`, `revoke_message`, ditambah alat destruktif `logout_session` / `delete_session` (**nonaktif secara default** kecuali `MCP_ALLOW_DESTRUCTIVE=true` dan `confirm: true`).
- **Jejak audit:** setiap pemanggilan tool MCP dicatat ke `mcp_audit_log` di SQLite.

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
        "RELAY_API_KEY": "<tempel-kunci-anda>"
      }
    }
  }
}
```

> Untuk STDIO **mandiri** (saat tidak ada container `serve` yang berjalan), tambahkan `"-e", "MCP_RESTORE_SESSIONS=true"` pada `args`. Jika container server sedang berjalan, gunakan **Streamable HTTP** di dalam container yang sama (`-p 127.0.0.1:8091:8091 -e MCP_HTTP_ENABLED=true -e MCP_HTTP_HOST=0.0.0.0 -e MCP_ALLOW_CONTAINER_BIND=true`).

### 6.2 Grok Bot, Pairing Tanpa Login & Fitur Agen (`v0.3.8+`)

- **Kit Siap Pakai Grok Bot:** impor 1 klik dengan **[Tambahkan ke Grok Bot](https://x.ai/bot/Xe4LpCGaepuE-J2BYH363)** atau lihat [`docs/grok-bot.md`](../grok-bot.md) dan [`integrations/grok-bot/TEMPLATE.md`](../../integrations/grok-bot/TEMPLATE.md) untuk instalasi biner lokal di `/workspace/softagon-relay`.
- **Tautan Pairing Sementara (`/pair/{token}`):** `POST /v1/sessions/{id}/pair-link` (atau MCP `create_pairing_link`) membuka **QR Code** tanpa login atau mengekspos `RELAY_API_KEY`, memperbarui otomatis siklus QR hingga 10 menit, serta menyediakan `qr.png` dan **kode 8 karakter** (`POST /v1/sessions/{id}/pair-code` / MCP `request_pair_code`).
- **Webhook Bearer & Header Kustom:** kirim `bearer_token` atau `auth_header_name`/`auth_header_value` pada `POST`/`PATCH /v1/webhooks`. Respons `401`/`403` langsung menghentikan percobaan ulang.
- **Konteks Percakapan Lengkap:** mencakup `sender_name`, `sender_phone` (termasuk resolusi `@lid`), balasan tim dari ponsel (`from_me: true`, `source: "device_sync"`), timestamp asli tanpa memicu webhook saat `is_history_sync`, serta pesan `sticker`, `reaction`, `location`, dan `contact`.
- **Alat MCP, Endpoint REST & Pembaruan Mesin (`v0.4.0`–`v0.5.0`):** `reply_to_message_id`, `send_reaction`, `send_chat_presence`, `archive_chat`, `subscribe_presence`, `as_voice_note` (PTT), `sticker`, `send_location`, `send_contact`, `edit_message`, `revoke_message`, direktori kontak persisten (`list_contacts`, `save_contact`, `sync_contacts` dengan sinkronisasi bersih pasca-pairing), `check_whatsapp`, `get_profile_picture`, `list_groups` (dengan daftar peserta lengkap), `get_group_info`, `GET /v1/media/{media_id}`, `MEDIA_RETENTION_DAYS`, backup ganda `softagon-relay backup`, metrik Prometheus `GET /v1/metrics`, peringatan `session.disconnected`, migrasi otomatis riwayat `@lid`, fallback SQLite `quoted.text`, penggabungan pesan beruntun `WEBHOOK_COALESCE_SECONDS` (default global `0`; `4s` di kit Grok Bot), tautan `/pair/{token}` persisten di SQLite setelah restart (hash SHA-256 + header keamanan), versi terlihat di `/v1/health` & UI, pesan error terlokalisasi di 10 bahasa, halaman `/console/mcp` khusus, mesin **`whatsapp-rust 0.8.0`** dengan dukungan penuh **WhatsApp Business / Coexistence**, biner natif terverifikasi SHA-256 untuk **`linux-x86_64` & `linux-arm64`** (Whisper portabel `GGML_NATIVE=OFF` + Konsol tertanam), `RELAY_API_KEY_FILE` (`chmod 600` / Docker secrets), dan `RELAY_ENV_FILE`.

---

## 7. Benchmark Produksi Nyata (Uji Stabilitas 8 Jam Nonstop)

Diukur di produksi nyata (**2026-11-27/28**, 16 pemeriksaan tiap 30 menit, `linux/amd64`, `--features whisper`, 1 akun WhatsApp aktif):

| Indikator | Hasil Terukur (8 Jam Nonstop) |
|---|---|
| **RAM kondisi stabil** | **31,7–32,1 MiB** (nol kebocoran memori setelah 8 jam) |
| **RAM puncak (Whisper `base` aktif)** | **286,4 MiB** dengan pelepasan otomatis saat idle kembali ke **~32 MiB** |
| **Rata-rata CPU** | **0,04%–0,19%** |
| **Webhook terkirim (Bearer + HMAC)** | **1.083** (`0` gagal autentikasi, `0` kebocoran `status@broadcast`) |
| **Resolusi `@lid` → nomor telepon** | **100% (`127/127`)** di chat pribadi dan grup |
| **Transkripsi audio offline (CPU)** | **100% (`5/5`)**, hingga **4,5× lebih cepat dari waktu nyata** |
| **Error kritis (`ERROR`) dalam 8 jam** | **`0`** (koneksi terpanjang tanpa putus: **6 jam 20 menit**) |

---

## 8. Dukungan & Kontak

Butuh dukungan khusus, integrasi kustom, atau rekayasa AI & pesan?  
Kunjungi **[softagon.com.br](https://softagon.com.br)** dan hubungi tim **Softagon Sistemas**.
