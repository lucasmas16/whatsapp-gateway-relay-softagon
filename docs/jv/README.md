# Dokumèntasi Resmi — Softagon Relay (Basa Jawa)

> Basa: [Português (BR)](../pt-BR/README.md) · [English](../en/README.md) · [Español](../es/README.md) · [Français](../fr/README.md) · [Bahasa Indonesia](../id/README.md) · [Basa Betawi](../bew/README.md) · [Basa Sunda](../su/README.md) · **Basa Jawa** · [Hata Batak Toba](../bbc/README.md) · [Bahasa Melayu](../ms/README.md)

**Apa kuwi Softagon Relay?**  
**Softagon Relay** yaiku **gateway HTTP API WhatsApp Web** open-source lan self-hosted sing digawé nganggo **Rust** déning **[Softagon Sistemas](https://softagon.com.br)**. Mlaku minangka **siji container Docker (~55 MB)** utawa **binèr natif Linux (`x86_64` / `arm64`)** — loro-loroné nduwèni **100% fitur sing padha**: **SQLite (WAL)** ing njeroné, **Konsol Wèb gaya Raycast** ing `/console`, panyimpenan média **Lokal utawa S3/R2/MinIO**, **webhook ditandatangani HMAC-SHA256**, **OpenAPI 3.2.1**, lan **transkripsi pesen swara multibasa offline** nganggo `whisper.cpp` (aktif sacara gawan).

- **Situs Resmi & Kontak:** <https://softagon.com.br>
- **Docker Hub:** <https://hub.docker.com/r/softagon/relay> (`softagon/relay:latest`)
- **Kode Sumber (GitHub):** <https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon>
- **Changelog & Roadmap:** [CHANGELOG.md](../../CHANGELOG.md) *(kalebu rencana **aplikasi Desktop Tauri** kanggo Windows, Linux & macOS — [bukak Issue](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/issues/new) yen sampeyan butuh!)*
- **Lisénsi:** Apache-2.0

---

## 1. Wiwitan Cepet (Docker utawa Binèr Natif)

```bash
KEY="$(openssl rand -hex 32)" && echo "RELAY_API_KEY=$KEY" && docker run -d \
  --name softagon-relay \
  --restart unless-stopped \
  -p 127.0.0.1:8080:8080 \
  -v relay-data:/data \
  -e RELAY_API_KEY="$KEY" \
  softagon/relay:latest
```

Bukak **Konsol Wèb** ing `http://localhost:8080/console` (utawa `/manager`, sing dialihaké otomatis) banjur lebokaké `RELAY_API_KEY` sampeyan.

### Docker Compose Aman
Gunakaké [compose.yaml](../../compose.yaml) saka répositori (`read_only: true`, `cap_drop: ALL`, `no-new-privileges:true`, UID non-root `10001`).

### Binèr Natif (Tanpa Docker & Sandbox AI)
Nglakokaké ing Linux tanpa Docker, Raspberry Pi, utawa **komputer cloud / sandbox AI** (kaya **Meta Use AI / Muse** utawa **Grok Bot**, sing mung nyimpen `~/workspace` utawa `/workspace`)?

Saben [GitHub Release](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/releases) nyedhiyakaké binèr natif sing wis diverifikasi kanggo **`linux-x86_64`** lan **`linux-arm64`** (`.tar.gz` + `.sha256`) kanthi **100% fitur padha karo Docker** — **Whisper aktif sacara gawan** (dimuat mung nalika perlu lan diresiki nalika nganggur), Konsol Wèb 10 basa, SQLite WAL, lan kabèh 30 alat MCP.

- Simpen binèr, `.env`, kunci ing berkas `chmod 600` (`RELAY_API_KEY_FILE` wiwit `v0.4.13`), SQLite, lan modhèl Whisper ing folder awèt sampeyan (`$HOME/workspace/softagon-relay` utawa `/workspace/softagon-relay`), iket menyang `127.0.0.1`, jaga `MCP_ALLOW_DESTRUCTIVE=false`, lan lakokaké saka dirèktori endi waé nganggo `RELAY_ENV_FILE`.
- Ing lingkungan loopback tanpa port publik, sambungaké WhatsApp nganggo **kodhe 8 karakter** (`POST /v1/sessions/{id}/pair-code` / MCP `request_pair_code`) utawa `/pair/{token}/qr.png` (ndhukung WhatsApp pribadi lan **WhatsApp Business / Coexistence**).
- Pandhuan lengkap langkah demi langkah: **[Native Binary & AI Sandboxes](../native-and-sandboxes.md)**.

---

## 2. Pandhuan Visual Konsol Wèb (`/console`)

Konsol Wèb dirancang nganggo tata letak keyboard-first **gaya Raycast**, ndhukung ganti basa langsung (**10 basa:** `PT / EN / ES / FR / ID / BEW / SU / JV / BTK / MS`) lan téma **Padhang / Peteng**.

### 2.1 Mlebu (`/console/login`)
Lebokaké mung kunci sing diatur ing `RELAY_API_KEY` (ora perlu jeneng panganggo utawa email). Kunci dikirim minangka token `Bearer` lan bisa disimpen ing browser sampeyan.

![Layar Mlebu Softagon Relay](../images/jv/login.png)

### 2.2 Ngarep & Bar Préntah (`/console`)
Priksa kaséhatan sèrver langsung (`Séhat · N sèsi`), bukak dhaptar sèsi nganggo sak klik, utawa ketik nomer WhatsApp banjur pencèt `↵` kanggo miwiti nggandhèngaké.

![Ngarep lan Bar Préntah Softagon Relay](../images/jv/home.png)

### 2.3 Sambungaké Nomer Anyar liwat Kode QR utawa Kode 8 Karakter (`/console/connect`)
Sawisé sèsi digawé, kode QR SVG langsung katon nganggo itungan mundur otomatis (pencèt `r` kanggo nggawé manèh langsung), bareng tab **kode 8 karakter** kanggo nyambung langsung saka HP tanpa kaméra. Ing HP sampeyan, bukak **WhatsApp → Piranti kagandhèng → Gandhèngaké piranti** (ndhukung akun pribadi lan **WhatsApp Business / Coexistence** nganggo `whatsapp-rust 0.8.0`). Pesen éror protokol wis diterjemahaké ing 10 basa Console lan piranti katon minangka **Softagon Relay**.

![Layar Gandhèng Kode QR Softagon Relay](../images/jv/connect.png)

### 2.4 Manajemèn Sèsi & Pesen Uji (`/console/sessions`)
Atur kabèh akun WhatsApp sing nyambung saka siji panggonan:
- Salin **ID** lan **JID** sèsi nganggo sak klik.
- Deleng status **Integrasi** langsung (lencana Whisper basa lokal, panyimpenan média, webhook, lan pintasan menyang **Sèrver MCP**).
- Klik **Kirim pesen** kanggo ngirim pesen uji langsung kanthi validasi nomer internasional lan résolusi otomatis digit sélulèr kanggo Brasil, Mèksiko, lan Argèntina (BR/MX/AR).
- Bukak **Aksi (`⌘K` / `Ctrl+K`)** kanggo miwiti manèh, nyambung manèh, metu, utawa **mbusak sèsi sing pedhot** (sèsi sing isih nyambung direksa supaya ora kebusak tanpa sengaja).

![Layar Manajemèn Sèsi Softagon Relay](../images/jv/session.png)

### 2.5 Kedadéan & Webhook (`/console/events`)
Daftaraké URL webhook kanggo nampa kedadéan sacara real-time ing kabèh **12 jinis kedadéan** (`session.status`, `session.disconnected`, `message.received`, `message.sent`, `message.edited`, `message.revoked`, `message.ack`, `message.transcription.completed`, `message.transcription.failed`, `group.updated`, `chat.presence`, `chat.archived`). Relay otomatis nggawé secret HMAC-SHA256 lan mriksa header auth kustom wiwit awal.

![Layar Kedadéan lan Webhook Softagon Relay](../images/jv/events.png)

### 2.6 Réferènsi API Interaktif (`/console/api`)
Digawé langsung saka `/openapi.yaml` (uga ana ing **`/openapi.json`** kanggo agèn AI, n8n, Postman, lan SDK). Saring endpoint, salin conto **cURL, JavaScript, Python, lan PHP**, banjur lakokaké panjalukan langsung (`⌘↵` / `Ctrl+↵`).

![Layar Réferènsi API Interaktif Softagon Relay](../images/jv/api.png)

### 2.7 Dhokumèntasi Sèrver MCP (`/console/mcp`)
Ganti antara **API** lan **MCP** langsung saka tombol ndhuwur (utawa pencèt `g` banjur `m`). Salin konfigurasi JSON siap anggo kanggo **Streamable HTTP**, **stdio (Docker)**, lan **stdio (Binèr)** (kanthi pilihan nuduhaké kunci saiki) lan golèki kabèh **30 alat MCP asli** lengkap karo lencana kaamanan, paramèter, lan conto payload.

![Layar Dhokumèntasi Sèrver MCP Softagon Relay](../images/jv/mcp.png)

### Pintasan Keyboard
| Pintasan | Aksi |
|---|---|
| `⌘K` / `Ctrl+K` | Bukak bar préntah utawa panel aksi sèsi |
| `/` | Fokus panggolèkan |
| `n` | Sambungaké nomer anyar |
| `g` banjur `s` / `e` / `a` / `m` | Bukak Sèsi / Kedadéan / API / MCP |
| `r` | Gawé manèh Kode QR ing layar Sambungaké |
| `?` | Tuduhaké dhaptar pintasan |

---

## 3. API HTTP (`/v1`) & Autèntikasi

Kabèh rute `/v1/*` (kajaba `GET /v1/health` sing publik) mbutuhaké:

```http
Authorization: Bearer <RELAY_API_KEY>
```

| Métode | Endpoint | Guna |
|---|---|---|
| `GET` | `/v1/health` | Priksa kaséhatan sèrver (publik) |
| `GET` / `POST` | `/v1/sessions` | Dhaptar utawa gawé sèsi |
| `GET` / `DELETE` | `/v1/sessions/{id}` | Rincian utawa busak sèsi pedhot (`409` yen nyambung) |
| `GET` | `/v1/sessions/{id}/qr` · `/qr.svg` | Payload QR tautan (JSON utawa SVG) |
| `GET` | `/v1/sessions/{id}/status` | Status sambungan langsung |
| `POST` | `/v1/sessions/{id}/reconnect` | Wiwiti manèh lan siklus QR anyar |
| `POST` | `/v1/sessions/{id}/logout` | Pedhot tautan piranti WhatsApp |
| `POST` | `/v1/sessions/{id}/messages/text` | Kirim tèks (ndhukung `Idempotency-Key`) |
| `POST` | `/v1/sessions/{id}/messages/media` | Kirim gambar, vidéo, audio, utawa dokumèn |
| `GET` | `/v1/messages/{id}` | Jupuk status & métadata pesen |
| `GET` | `/v1/sessions/{id}/chats` | Dhaptar obrolan (maca wae) |
| `GET` | `/v1/sessions/{id}/chats/{chat_jid}/messages` | Maca riwayat kang kasimpen (maca wae; MCP `get_chat_messages`) |
| `GET` | `/v1/sessions/{id}/messages/search` | Golèki pesen kang kasimpen (maca wae; MCP `search_messages`) |
| `GET` / `POST` | `/v1/messages/{id}/transcription` | Jupuk utawa coba manèh transkripsi Whisper |
| `GET` / `POST` | `/v1/webhooks` | Dhaptar utawa gawé langganan webhook |
| `GET` / `PATCH` / `DELETE` | `/v1/webhooks/{id}` | Priksa, ubah, utawa busak webhook |

> Tabel iki isine endpoint utama wae. Dhaftar lengkap (kontak, grup, réaksi, lokasi, média, métrik, lan pairing) ana ing `/openapi.yaml` utawa `/docs` ing instance sampeyan, lan ing [versi Inggris](../en/README.md).

---

## 4. Webhook Ditandatangani (HMAC-SHA256)

Kedadéan: `session.status`, `session.disconnected`, `message.received`, `message.sent`, `message.edited`, `message.revoked`, `message.ack`, `message.transcription.completed`, `message.transcription.failed`, `group.updated`, `chat.presence`, `chat.archived`.

Header ing saben pangiriman (**at-least-once** kanthi exponential backoff + jitter):
- `X-Relay-Event-Id`: ID kedadéan UUIDv7 stabil kanggo déduplikasi
- `X-Relay-Event-Type`: jeneng kedadéan
- `X-Relay-Timestamp`: timestamp Unix ing detik
- `X-Relay-Signature`: `sha256=<hex(HMAC-SHA256(secret, "{timestamp}.{raw_body}"))>`

Yen kedadéan `message.received` utawa `message.sent` nggawa média, `data` uga ngemu `mime_type`, `filename`, `size` (bita), `media_id`, lan `caption`. Nilai kang ora ana tetep `null`. Langganan gawané `message.received`, `message.sent`, lan `session.disconnected`; langganan `message.transcription.completed` / `message.transcription.failed` (utawa `*`) kanggo nampa transkripsi.

---

## 5. Transkripsi Lokal (Whisper) & Panyimpenan S3

- **Pesen Swara:** didékode murni ing Rust (Symphonia + `symphonia-opus` + Rubato 16 kHz mono, tanpa FFmpeg) lan ditranskripsi lokal nganggo `whisper.cpp` (modèl `base` multibasa). Audio mlebu, kalebu pesen swara ing obrolan karo awake dhewe akun kang dipasang, mlebu antrian kanthi otomatis. Langganan `message.transcription.completed` (utawa `*`) kanggo nampa transkripsi bebarengan `message_id`, `chat_jid`, `from_me`, lan `source`.
- **S3 / R2 / MinIO:** atur `MEDIA_STORAGE=s3`, `S3_BUCKET`, `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY`, lan `S3_ENDPOINT_URL`.

---

## 6. Sèrver MCP Lokal kanggo Agèn AI (`v0.3.0+`)

Softagon Relay nduwèni **MCP Server (Model Context Protocol)** Rust native nganggo `rmcp`:

- **STDIO (mode lokal baku):** lakokaké `softagon-relay mcp` (utawa `softagon-relay mcp --stdio`). Kabèh log diarahaké menyang `stderr` supaya `stdout` tetep resik kanggo JSON-RPC.
- **Streamable HTTP:** lakokaké `softagon-relay mcp --http` utawa aktifaké `MCP_HTTP_ENABLED=true` bareng `softagon-relay serve` — bind menyang `127.0.0.1:8091/mcp` kanthi baku (ing Docker ing mburi `-p 127.0.0.1:8091:8091`, atur `MCP_HTTP_HOST=0.0.0.0` + `MCP_ALLOW_CONTAINER_BIND=true`), tansah njaga validasi `Host`/`Origin` loopback lan `Authorization: Bearer <RELAY_API_KEY>`.
- **Tools:** `list_sessions`, `create_session`, `create_pairing_link`, `request_pair_code`, `get_session_status`, `list_chats`, `search_messages`, `get_chat_messages`, `get_message_transcription`, `get_contact`, `list_contacts`, `save_contact`, `sync_contacts`, `check_whatsapp`, `get_profile_picture`, `list_groups`, `get_group_info`, `subscribe_presence`, `send_chat_presence`, `archive_chat`, `mark_read`, `send_text_message`, `send_media_message`, `send_reaction`, `send_location`, `send_contact`, `edit_message`, `revoke_message`, lan `logout_session` / `delete_session` (**nonaktif kanthi baku** kajaba `MCP_ALLOW_DESTRUCTIVE=true` + `confirm: true`).
- **Cathetan audit:** saben pangundang tool MCP dicathet menyang `mcp_audit_log` ing SQLite.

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
        "RELAY_API_KEY": "<tempel-kunci-sampeyan>"
      }
    }
  }
}
```

> Kanggo STDIO **mandiri** (nalika ora ana container `serve` sing mlaku), tambahaké `"-e", "MCP_RESTORE_SESSIONS=true"` ing `args`. Yen container server lagi mlaku, gunakna **Streamable HTTP** ing container sing padha (`-p 127.0.0.1:8091:8091 -e MCP_HTTP_ENABLED=true -e MCP_HTTP_HOST=0.0.0.0 -e MCP_ALLOW_CONTAINER_BIND=true`).

### 6.2 Grok Bot, Pairing Tanpa Login & Fitur Agèn (`v0.3.8+`)

- **Kit Siap Anggo Grok Bot:** impor 1 klik nganggo **[Tambahaké menyang Grok Bot](https://x.ai/bot/Xe4LpCGaepuE-J2BYH363)** utawa deleng [`docs/grok-bot.md`](../grok-bot.md) lan [`integrations/grok-bot/TEMPLATE.md`](../../integrations/grok-bot/TEMPLATE.md) kanggo masang binèr lokal ing `/workspace/softagon-relay`.
- **Link Pairing Sauntara (`/pair/{token}`):** `POST /v1/sessions/{id}/pair-link` (utawa MCP `create_pairing_link`) mbukak **QR Code** tanpa login `RELAY_API_KEY`, nganyari QR otomatis nganti 10 menit, sarta ana `qr.png` lan **kode 8 karakter** (`POST /v1/sessions/{id}/pair-code` / MCP `request_pair_code`).
- **Webhook Bearer & Header Kustom:** lebokake `bearer_token` utawa `auth_header_name`/`auth_header_value` ing `POST`/`PATCH /v1/webhooks`. Tanggepan `401`/`403` langsung mandheg nyoba manèh.
- **Kontèks Obrolan Jangkep:** kalebu `sender_name`, `sender_phone` (kalebu résolusi `@lid`), wangsulan tim saka HP (`from_me: true`, `source: "device_sync"`), wektu asli tanpa micu webhook nalika `is_history_sync`, uga `sticker`, `reaction`, `location`, lan `contact`.
- **Alat MCP, REST & Pembaruan Mesin (`v0.4.0`–`v0.5.0`):** `reply_to_message_id`, `send_reaction`, `send_chat_presence`, `archive_chat`, `subscribe_presence`, `as_voice_note` (PTT), `sticker`, `send_location`, `send_contact`, `edit_message`, `revoke_message`, buku kontak persisten (`list_contacts`, `save_contact`, `sync_contacts` kanthi sinkronisasi resik sawisé pairing), `check_whatsapp`, `get_profile_picture`, `list_groups` (kalebu dhaptar anggota lengkap), `get_group_info`, `GET /v1/media/{media_id}`, `MEDIA_RETENTION_DAYS`, backup ganda `softagon-relay backup`, métrik Prometheus `GET /v1/metrics`, kabar `session.disconnected`, migrasi otomatis riwayat `@lid`, fallback SQLite `quoted.text`, nggabungaké pesen runtut `WEBHOOK_COALESCE_SECONDS` (default global `0`; `4s` ing kit Grok Bot), link `/pair/{token}` awèt ing SQLite sawisé restart (hash SHA-256 + header kaamanan), vèrsi katon ing `/v1/health` lan UI, pesen éror ing 10 basa, kaca `/console/mcp` khusus, mesin **`whatsapp-rust 0.8.0`** kanggo **WhatsApp Business / Coexistence**, binèr natif terverifikasi SHA-256 kanggo **`linux-x86_64` & `linux-arm64`** (Whisper portabel `GGML_NATIVE=OFF` + Konsol ing njeroné), `RELAY_API_KEY_FILE` (`chmod 600` / Docker secrets), lan `RELAY_ENV_FILE`.

---

## 7. Benchmark Produksi Nyata (Uji Stabilitas 8 Jam Nonstop)

Diukur ing produksi nyata (**2026-11-27/28**, 16 pamariksaan saben 30 menit, `linux/amd64`, `--features whisper`, 1 akun WhatsApp aktif):

| Indikator | Asil Pengukuran (8 Jam Nonstop) |
|---|---|
| **RAM kahanan stabil** | **31,7–32,1 MiB** (ora ana memori bocor sawise 8 jam) |
| **RAM puncak (Whisper `base` aktif)** | **286,4 MiB**, otomatis mudhun manèh menyang **~32 MiB** nalika nganggur |
| **Rata-rata CPU** | **0,04%–0,19%** |
| **Webhook kakirim (Bearer + HMAC)** | **1.083** (`0` gagal auth, `0` bocor `status@broadcast`) |
| **Résolusi `@lid` → nomer telpon** | **100% (`127/127`)** ing chat pribadi lan grup |
| **Transkripsi audio offline (CPU)** | **100% (`5/5`)**, nganti **4,5× luwih cepet tinimbang wektu nyata** |
| **Éror kritis (`ERROR`) sajrone 8 jam** | **`0`** (nyambung terus paling suwé: **6 jam 20 menit**) |

---

## 8. Dhukungan & Kontak

Butuh dhukungan khusus, integrasi kustom, utawa rékayasa AI & WhatsApp?  
Bukak **[softagon.com.br](https://softagon.com.br)** lan hubungi tim **Softagon Sistemas**.
