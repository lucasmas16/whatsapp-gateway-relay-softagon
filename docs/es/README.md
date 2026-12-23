# Documentación Oficial — Softagon Relay (Español)

> Idiomas: [Português (BR)](../pt-BR/README.md) · [English](../en/README.md) · **Español** · [Français](../fr/README.md) · [Bahasa Indonesia](../id/README.md) · [Basa Betawi](../bew/README.md) · [Basa Sunda](../su/README.md) · [Basa Jawa](../jv/README.md) · [Hata Batak Toba](../bbc/README.md) · [Bahasa Melayu](../ms/README.md)

**¿Qué es Softagon Relay?**  
**Softagon Relay** es un **gateway WhatsApp Web open-source y self-hosted** desarrollado en **Rust** por **[Softagon Sistemas](https://softagon.com.br)**. Funciona como **contenedor Docker (~55 MB)** o **binario nativo de Linux (`x86_64` / `arm64`)** — ambos con 100% de paridad de funciones: **SQLite (WAL)** integrado, **Consola Web estilo Raycast** en `/console`, almacenamiento de medios **Local o S3/R2/MinIO**, **webhooks firmados con HMAC-SHA256**, **OpenAPI 3.2.1** y **transcripción offline multilingüe de notas de voz** con `whisper.cpp` (habilitada por defecto).

- **Sitio Web Oficial y Contacto:** <https://softagon.com.br>
- **Docker Hub:** <https://hub.docker.com/r/softagon/relay> (`softagon/relay:latest`)
- **Código fuente (GitHub):** <https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon>
- **Changelog y Roadmap:** [CHANGELOG.md](../../CHANGELOG.md) *(incluyendo próxima versión **Desktop en Tauri** para Windows, Linux y macOS — ¡[abre un Issue](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/issues/new) si la necesitas!)*
- **Licencia:** Apache-2.0

---

## 1. Inicio Rápido (Docker o Binario Nativo)

```bash
KEY="$(openssl rand -hex 32)" && echo "RELAY_API_KEY=$KEY" && docker run -d \
  --name softagon-relay \
  --restart unless-stopped \
  -p 127.0.0.1:8080:8080 \
  -v relay-data:/data \
  -e RELAY_API_KEY="$KEY" \
  softagon/relay:latest
```

Abre la **Consola Web** en `http://localhost:8080/console` (o `/manager`, que redirige automáticamente) e ingresa tu `RELAY_API_KEY`.

### Docker Compose Endurecido
Usa el [compose.yaml](../../compose.yaml) del repositorio (`read_only: true`, `cap_drop: ALL`, `no-new-privileges:true`, usuario no-root UID `10001`).

### Binario Nativo (Sin Docker y Sandboxes de IA)
¿Ejecutas en Linux sin Docker, Raspberry Pi o un **entorno/sandbox de IA** (como **Meta Use AI / Muse** o **Grok Bot**, donde solo persiste `~/workspace` o `/workspace`)?

Cada [GitHub Release](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/releases) publica binarios nativos verificados para **`linux-x86_64`** y **`linux-arm64`** (`.tar.gz` + `.sha256`) con **100% de paridad con Docker** — **Whisper habilitado por defecto** (carga bajo demanda con descarga automática en inactividad), Consola Web en 10 idiomas, SQLite WAL y las 30 herramientas MCP.

- Guarda el binario, `.env`, la clave en archivo `chmod 600` (`RELAY_API_KEY_FILE` en `v0.4.13+`), SQLite y los modelos de Whisper en tu carpeta persistente (`$HOME/workspace/softagon-relay` o `/workspace/softagon-relay`), enlaza a `127.0.0.1`, mantén `MCP_ALLOW_DESTRUCTIVE=false` e inicia desde cualquier directorio con `RELAY_ENV_FILE`.
- En entornos solo-loopback sin puertos públicos, vincula mediante **código de 8 caracteres** (`POST /v1/sessions/{id}/pair-code` / MCP `request_pair_code`) o `/pair/{token}/qr.png` (compatible con cuentas personales y **WhatsApp Business / Coexistence**).
- Guía completa paso a paso: **[Native Binary & AI Sandboxes](../native-and-sandboxes.md)**.

---

## 2. Guía Visual de la Consola Web (`/console`)

La Consola Web integrada sigue un diseño estilo **Raycast** orientado al teclado, con cambio instantáneo de idioma (**10 idiomas:** `PT / EN / ES / FR / ID / BEW / SU / JV / BTK / MS`) y tema (**Claro / Oscuro**).

### 2.1 Inicio de Sesión (`/console/login`)
Ingresa únicamente la clave configurada en `RELAY_API_KEY` (sin usuario ni correo). Se envía como token `Bearer` y puede recordarse opcionalmente en el navegador.

![Pantalla de Inicio de Sesión de Softagon Relay en Español](../images/es/login.png)

### 2.2 Inicio y Barra de Comandos (`/console`)
Consulta el estado del servidor en vivo (`Saludable · N sesiones`), abre la lista de sesiones con un clic o escribe cualquier número de WhatsApp (con formato y validación internacional automática) y pulsa `↵` para iniciar la vinculación.

![Pantalla de Inicio y Barra de Comandos de Softagon Relay en Español](../images/es/home.png)

### 2.3 Conectar Nuevo Número con Código QR o Código de 8 Caracteres (`/console/connect`)
Al crear la sesión, se muestra el código QR SVG en vivo con contador de renovación automática (pulsa `r` para regenerarlo al instante), junto con la pestaña de **código de 8 caracteres** para vincular directamente desde el teléfono sin cámara. En el dispositivo, abre **WhatsApp → Dispositivos vinculados → Vincular un dispositivo** (compatible con cuentas personales y **WhatsApp Business / Coexistence** mediante `whatsapp-rust 0.8.0`). Los errores de protocolo se muestran traducidos en los 10 idiomas y el dispositivo aparece como **Softagon Relay**.

![Pantalla de Vinculación por Código QR de Softagon Relay en Español](../images/es/connect.png)

### 2.4 Gestión de Sesiones y Mensaje de Prueba (`/console/sessions`)
Administra todas tus sesiones desde un solo lugar:
- Copia el **ID** y el **JID** de la sesión con un clic.
- Consulta en **Integraciones** el estado traducido de Whisper, almacenamiento de medios, webhooks y el acceso directo al **Servidor MCP**.
- Pulsa **Enviar mensaje** para probar el envío con validación internacional y resolución automática del dígito móvil (BR/MX/AR).
- Abre **Acciones (`⌘K` / `Ctrl+K`)** para reiniciar, reconectar, cerrar sesión o **eliminar sesiones desconectadas** (las sesiones activas están protegidas contra eliminación accidental).

![Pantalla de Gestión de Sesión de Softagon Relay en Español](../images/es/session.png)

### 2.5 Eventos y Webhooks (`/console/events`)
Registra URLs para recibir eventos en tiempo real en los **12 tipos de evento** (`session.status`, `session.disconnected`, `message.received`, `message.sent`, `message.edited`, `message.revoked`, `message.ack`, `message.transcription.completed`, `message.transcription.failed`, `group.updated`, `chat.presence`, `chat.archived`). Relay genera automáticamente el secreto HMAC-SHA256, valida las cabeceras personalizadas al crear y permite activar, pausar o eliminar suscripciones.

![Pantalla de Eventos y Webhooks de Softagon Relay en Español](../images/es/events.png)

### 2.6 Referencia Interactiva de la API (`/console/api`)
Generada en vivo desde `/openapi.yaml` (también disponible en **`/openapi.json`** para integración directa con agentes de IA, n8n, Postman y SDKs). Filtra endpoints, copia ejemplos listos en **cURL, JavaScript, Python y PHP** y ejecuta peticiones reales contra tu servidor (`⌘↵` / `Ctrl+↵`).

![Referencia Interactiva de la API de Softagon Relay en Español](../images/es/api.png)

### 2.7 Documentación del Servidor MCP (`/console/mcp`)
Alterna entre **API** y **MCP** directamente desde el selector superior (o pulsa `g` luego `m`). Copia configuraciones JSON listas para **Streamable HTTP**, **stdio (Docker)** y **stdio (Binario)** (con opción de mostrar la clave actual) y explora las **30 herramientas MCP nativas** con insignias de seguridad, parámetros y ejemplos de payload.

![Documentación del Servidor MCP de Softagon Relay en Español](../images/es/mcp.png)

### Atajos de teclado
| Atajo | Acción |
|---|---|
| `⌘K` / `Ctrl+K` | Abrir barra de comandos o panel de acciones |
| `/` | Enfocar búsqueda |
| `n` | Conectar nuevo número |
| `g` luego `s` / `e` / `a` / `m` | Ir a Sesiones / Eventos / API / MCP |
| `r` | Generar nuevo QR en la pantalla de conexión |
| `?` | Ver hoja de atajos |

---

## 3. API HTTP (`/v1`) y Autenticación

Todas las rutas `/v1/*` (excepto `GET /v1/health`, que es pública) requieren:

```http
Authorization: Bearer <RELAY_API_KEY>
```

| Método | Endpoint | Función |
|---|---|---|
| `GET` | `/v1/health` | Estado del servidor (público) |
| `GET` / `POST` | `/v1/sessions` | Listar o crear sesión |
| `GET` / `DELETE` | `/v1/sessions/{id}` | Detalles o eliminar sesión desconectada (`409` si está conectada) |
| `GET` | `/v1/sessions/{id}/qr` · `/qr.svg` | Código QR en JSON o SVG |
| `GET` | `/v1/sessions/{id}/status` | Estado de conexión en vivo |
| `POST` | `/v1/sessions/{id}/reconnect` | Reiniciar y generar nuevo ciclo de QR |
| `POST` | `/v1/sessions/{id}/logout` | Desvincular dispositivo de WhatsApp |
| `POST` | `/v1/sessions/{id}/messages/text` | Enviar texto (soporta `Idempotency-Key` y resolución móvil BR/MX/AR) |
| `POST` | `/v1/sessions/{id}/messages/media` | Enviar imagen, video, audio o documento |
| `GET` | `/v1/messages/{id}` | Consultar estado/detalles del mensaje |
| `GET` | `/v1/sessions/{id}/chats` | Listar conversaciones (solo lectura) |
| `GET` | `/v1/sessions/{id}/chats/{chat_jid}/messages` | Leer historial persistido (solo lectura; MCP `get_chat_messages`) |
| `GET` | `/v1/sessions/{id}/messages/search` | Buscar mensajes persistidos (solo lectura; MCP `search_messages`) |
| `GET` / `POST` | `/v1/messages/{id}/transcription` | Consultar o reintentar transcripción Whisper |
| `GET` / `POST` | `/v1/webhooks` | Listar o crear webhooks |
| `GET` / `PATCH` / `DELETE` | `/v1/webhooks/{id}` | Inspeccionar, actualizar o eliminar webhook |

> Esta tabla muestra los endpoints principales. La lista completa (contactos, grupos, reacciones, ubicación, medios, métricas y vinculación) está en `/openapi.yaml` o `/docs` de tu instancia y en la [versión en inglés](../en/README.md).

---

## 4. Webhooks Firmados (HMAC-SHA256)

Eventos: `session.status`, `session.disconnected`, `message.received`, `message.sent`, `message.edited`, `message.revoked`, `message.ack`, `message.transcription.completed`, `message.transcription.failed`, `group.updated`, `chat.presence`, `chat.archived`.

Cabeceras en cada entrega (**at-least-once** con backoff exponencial + jitter):
- `X-Relay-Event-Id`: ID único UUIDv7 para deduplicación
- `X-Relay-Event-Type`: tipo de evento
- `X-Relay-Timestamp`: marca de tiempo Unix en segundos
- `X-Relay-Signature`: `sha256=<hex(HMAC-SHA256(secret, "{timestamp}.{raw_body}"))>`

Cuando un evento `message.received` o `message.sent` incluye medios, `data` también trae `mime_type`, `filename`, `size` (bytes), `media_id` y `caption`. Los valores ausentes quedan en `null`. La suscripción predeterminada es `message.received`, `message.sent` y `session.disconnected`; suscríbete a `message.transcription.completed` / `message.transcription.failed` (o `*`) para recibir transcripciones.

---

## 5. Transcripción Local (Whisper) y Almacenamiento S3

- **Notas de voz:** decodificadas en Rust puro (Symphonia + `symphonia-opus` + Rubato 16 kHz mono, sin FFmpeg) y transcritas localmente con `whisper.cpp` (modelo `base` multilingüe con carga diferida y descarga automática por inactividad). El audio entrante, incluidas las notas de voz del chat consigo mismo de la cuenta vinculada, entra en la cola automáticamente. Suscríbete a `message.transcription.completed` (o `*`) para recibir la transcripción junto con `message_id`, `chat_jid`, `from_me` y `source`.
- **S3 / R2 / MinIO:** configura `MEDIA_STORAGE=s3`, `S3_BUCKET`, `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY` y `S3_ENDPOINT_URL`.

---

## 6. Servidor MCP Local para Agentes de IA (`v0.3.0+`)

Softagon Relay incluye un **MCP Server (Model Context Protocol)** nativo en Rust (`rmcp`) conectado directamente a `RelayService` (sin depender del HTTP REST):

- **STDIO (modo local predeterminado):** ejecuta `softagon-relay mcp` (o `softagon-relay mcp --stdio`). Los logs se envían a `stderr` para mantener `stdout` limpio para JSON-RPC.
- **Streamable HTTP:** ejecuta `softagon-relay mcp --http` o activa `MCP_HTTP_ENABLED=true` junto con `softagon-relay serve` — escucha en `127.0.0.1:8091/mcp` por defecto (en Docker detrás de `-p 127.0.0.1:8091:8091`, usa `MCP_HTTP_HOST=0.0.0.0` + `MCP_ALLOW_CONTAINER_BIND=true`), siempre con validación de `Host`/`Origin` (anti-DNS rebinding) y `Authorization: Bearer <RELAY_API_KEY>`.
- **Herramientas:** `list_sessions`, `create_session`, `create_pairing_link`, `request_pair_code`, `get_session_status`, `list_chats`, `search_messages`, `get_chat_messages`, `get_message_transcription`, `get_contact`, `list_contacts`, `save_contact`, `sync_contacts`, `check_whatsapp`, `get_profile_picture`, `list_groups`, `get_group_info`, `subscribe_presence`, `send_chat_presence`, `archive_chat`, `mark_read`, `send_text_message`, `send_media_message`, `send_reaction`, `send_location`, `send_contact`, `edit_message`, `revoke_message` y (deshabilitadas por defecto) `logout_session` / `delete_session` (`MCP_ALLOW_DESTRUCTIVE=true` y `confirm: true`).
- **Auditoría:** cada invocación MCP se registra en `mcp_audit_log` en SQLite.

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
        "RELAY_API_KEY": "<pega-tu-clave-generada>"
      }
    }
  }
}
```

> Para uso **standalone** sin otro contenedor `softagon-relay` en ejecución, añade `"-e", "MCP_RESTORE_SESSIONS=true"` en `args`. Con el servidor principal activo, prefiere **Streamable HTTP** dentro del mismo contenedor (`-p 127.0.0.1:8091:8091 -e MCP_HTTP_ENABLED=true -e MCP_HTTP_HOST=0.0.0.0 -e MCP_ALLOW_CONTAINER_BIND=true`).

### 6.2 Grok Bot, Vinculación sin Inicio de Sesión y Funciones para Agentes (`v0.3.8+`)

- **Kit listo para Grok Bot:** impórtalo en 1 clic con **[Añadir a Grok Bot](https://x.ai/bot/Xe4LpCGaepuE-J2BYH363)** o consulta [`docs/grok-bot.md`](../grok-bot.md) e [`integrations/grok-bot/TEMPLATE.md`](../../integrations/grok-bot/TEMPLATE.md) para instalar el binario nativo en `/workspace/softagon-relay`.
- **Enlace temporal de vinculación (`/pair/{token}`):** `POST /v1/sessions/{id}/pair-link` (o MCP `create_pairing_link`) abre el **código QR** sin pedir `RELAY_API_KEY`, renueva automáticamente ciclos expirados hasta 10 minutos e incluye `qr.png` nativo y **código de 8 caracteres** (`POST /v1/sessions/{id}/pair-code` / MCP `request_pair_code`).
- **Webhooks con Bearer o cabecera personalizada:** pasa `bearer_token` o `auth_header_name`/`auth_header_value` en `POST`/`PATCH /v1/webhooks` para conectar directo a rutinas sin proxy. Las respuestas `401`/`403` detienen los reintentos.
- **Contexto completo de atención:** incluye `sender_name`, `sender_phone` (resuelto incluso para `@lid`), respuestas enviadas desde el móvil del equipo (`from_me: true`, `source: "device_sync"`), marca de tiempo real sin alertas por `is_history_sync`, además de `sticker`, `reaction`, `location` y `contact`.
- **Herramientas MCP, endpoints REST y mejoras del motor (`v0.4.0`–`v0.5.0`):** `reply_to_message_id`, `send_reaction`, `send_chat_presence`, `archive_chat`, `subscribe_presence`, `as_voice_note` (PTT), `sticker`, `send_location`, `send_contact`, `edit_message`, `revoke_message`, directorio persistente de contactos (`list_contacts`, `save_contact`, `sync_contacts` con sincronización limpia post-vinculación), `check_whatsapp`, `get_profile_picture`, `list_groups` (con participantes completos), `get_group_info`, `GET /v1/media/{media_id}`, `MEDIA_RETENTION_DAYS`, respaldo doble `softagon-relay backup`, métricas Prometheus `GET /v1/metrics`, alertas `session.disconnected`, migración automática de historial `@lid`, fallback SQLite para `quoted.text`, agrupación de ráfagas `WEBHOOK_COALESCE_SECONDS` (predeterminado global `0`; `4s` en el kit Grok Bot), enlaces `/pair/{token}` persistentes en SQLite tras reinicios (hash SHA-256 + cabeceras de seguridad), versión visible en `/v1/health` e interfaz, errores localizados en los 10 idiomas, referencia `/console/mcp` dedicada, **`whatsapp-rust 0.8.0`** con soporte completo para **WhatsApp Business / Coexistence**, binarios nativos verificados con SHA-256 para **`linux-x86_64` y `linux-arm64`** (Whisper portátil `GGML_NATIVE=OFF` + Consola integrados), `RELAY_API_KEY_FILE` (`chmod 600` / Docker secrets) y `RELAY_ENV_FILE`.

---

## 7. Benchmark Real de Producción (Prueba Continua de 8 Horas)

Medido en producción real (**2026-11-27/28**, 16 controles cada 30 min, `linux/amd64`, `--features whisper`, 1 cuenta real de WhatsApp conectada):

| Indicador | Resultado Medido (8h Continuas) |
|---|---|
| **RAM en estado estable** | **31,7–32,1 MiB** (sin fugas de memoria tras 8h) |
| **RAM pico (Whisper `base` activo)** | **286,4 MiB** con descarga automática en reposo de vuelta a **~32 MiB** |
| **CPU promedio** | **0,04%–0,19%** |
| **Webhooks entregados (Bearer + HMAC)** | **1.083** (`0` fallos de auth, `0` filtraciones de `status@broadcast`) |
| **Resolución `@lid` → teléfono** | **100% (`127/127`)** en chats privados y grupos |
| **Transcripción offline de audio (CPU)** | **100% (`5/5`)**, hasta **4,5× más rápido que en tiempo real** |
| **Errores críticos (`ERROR`) en 8h** | **`0`** (mayor racha continua conectada: **6h20**) |

---

## 8. Soporte y Contacto

¿Necesitas soporte dedicado, integraciones a medida o consultoría en IA y mensajería?  
Visita **[softagon.com.br](https://softagon.com.br)** y habla con el equipo de **Softagon Sistemas**.
