# Documentação Oficial — Softagon Relay (Português)

> Idiomas: **Português (BR)** · [English](../en/README.md) · [Español](../es/README.md) · [Français](../fr/README.md) · [Bahasa Indonesia](../id/README.md) · [Basa Betawi](../bew/README.md) · [Basa Sunda](../su/README.md) · [Basa Jawa](../jv/README.md) · [Hata Batak Toba](../bbc/README.md) · [Bahasa Melayu](../ms/README.md)

**O que é o Softagon Relay?**  
O **Softagon Relay** é um **gateway WhatsApp Web open-source e self-hosted** desenvolvido em **Rust** pela **[Softagon Sistemas](https://softagon.com.br)**. Ele roda como **container Docker (~55 MB)** ou **binário nativo Linux (`x86_64` / `arm64`)** — ambos com 100% das mesmas funcionalidades: **SQLite (WAL)** embutido, **Console Web estilo Raycast** em `/console`, armazenamento de mídia **Local ou S3/R2/MinIO**, **webhooks assinados com HMAC-SHA256**, **OpenAPI 3.2.1** e **transcrição offline multilíngue de áudios** com `whisper.cpp` (habilitada por padrão).

- **Site Oficial & Contato:** <https://softagon.com.br>
- **Docker Hub:** <https://hub.docker.com/r/softagon/relay> (`softagon/relay:latest`)
- **Código-fonte (GitHub):** <https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon>
- **Changelog & Roadmap:** [CHANGELOG.md](../../CHANGELOG.md) *(incluindo futura versão **Desktop em Tauri** para Windows, Linux e macOS — [abra uma Issue](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/issues/new) se precisar!)*
- **Licença:** Apache-2.0

---

## 1. Instalação Rápida (Docker ou Binário Nativo)

```bash
KEY="$(openssl rand -hex 32)" && echo "RELAY_API_KEY=$KEY" && docker run -d \
  --name softagon-relay \
  --restart unless-stopped \
  -p 127.0.0.1:8080:8080 \
  -v relay-data:/data \
  -e RELAY_API_KEY="$KEY" \
  softagon/relay:latest
```

Acesse o **Console Web** em `http://localhost:8080/console` (ou `/manager`, que redireciona automaticamente) e informe sua `RELAY_API_KEY`.

### Perfil endurecido com Docker Compose
Use o [compose.yaml](../../compose.yaml) do repositório (`read_only: true`, `cap_drop: ALL`, `no-new-privileges:true`, usuário não-root UID `10001`).

### Instalação Sem Docker (Binário Nativo Linux & Sandboxes de IA)
Prefere rodar sem Docker — em servidores Linux, Raspberry Pi ou **sandboxes/computadores de IA** (como **Meta Use AI / Muse** e **Grok Bot**, onde apenas `~/workspace` ou `/workspace` persiste)?

Cada [GitHub Release](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/releases) publica o binário nativo pré-compilado para **`linux-x86_64`** e **`linux-arm64`** (`.tar.gz` + `.sha256`) com **100% das mesmas funcionalidades do Docker**: **Whisper habilitado por padrão** (`whisper.cpp` carregado sob demanda e descarregado em idle), Console Web nos 10 idiomas embutido, SQLite WAL e todas as 30 ferramentas MCP.

```bash
RELAY_HOME="${RELAY_HOME:-$HOME/workspace/softagon-relay}"
mkdir -p "$RELAY_HOME/bin" "$RELAY_HOME/data/media" "$RELAY_HOME/data/models" "$RELAY_HOME/results"

ARCH="$(uname -m | sed 's/aarch64/arm64/')"
REPO="SoftagonSistemas/whatsapp-gateway-relay-softagon"
VERSION="${VERSION:-$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | grep -m1 '"tag_name"' | cut -d'"' -f4)}"
TARBALL="softagon-relay-${VERSION}-linux-${ARCH}.tar.gz"

curl -fsSL "https://github.com/${REPO}/releases/download/${VERSION}/${TARBALL}" -o "/tmp/${TARBALL}"
curl -fsSL "https://github.com/${REPO}/releases/download/${VERSION}/${TARBALL}.sha256" -o "/tmp/${TARBALL}.sha256"
(cd /tmp && sha256sum -c "${TARBALL}.sha256")
tar -xzf "/tmp/${TARBALL}" -C "$RELAY_HOME/bin" && chmod +x "$RELAY_HOME/bin/softagon-relay"
rm -f "/tmp/${TARBALL}" "/tmp/${TARBALL}.sha256"
```

- **Segurança & Whisper por padrão:** grave a chave aleatória em arquivo `chmod 600` (`RELAY_API_KEY_FILE` a partir da `v0.4.13` ou `.env` protegido), vincule ao loopback (`APP_HOST=127.0.0.1`, `MCP_HTTP_HOST=127.0.0.1`), mantenha `MCP_ALLOW_DESTRUCTIVE=false` e `TRANSCRIPTION_ENABLED=true` (`TRANSCRIPTION_MODEL=base`, `TRANSCRIPTION_PRELOAD=false`, `TRANSCRIPTION_THREADS=1`). Use `RELAY_ENV_FILE="$RELAY_HOME/.env"` para iniciar de qualquer diretório.
- **Pareamento sem porta pública (só loopback):** gere um **código de 8 caracteres** (`POST /v1/sessions/{id}/pair-code` ou MCP `request_pair_code`) para digitar no celular, ou baixe a imagem `/pair/{token}/qr.png` (compatível com WhatsApp Pessoal e **WhatsApp Business / Coexistence**).
- Guia completo passo a passo: **[Native Binary & AI Sandboxes](../native-and-sandboxes.md)**.

---

## 2. Guia Visual do Console Web (`/console`)

O Console Web foi desenhado no estilo **Raycast** para operação rápida — inclusive sem mouse — com alternância instantânea de idioma (**10 idiomas:** `PT / EN / ES / FR / ID / BEW / SU / JV / BTK / MS`) e tema (**Claro / Escuro**).

### 2.1 Login (`/console/login`)
Informe apenas a chave definida em `RELAY_API_KEY` (não há usuário nem e-mail). A chave é enviada como `Bearer` token e, opcionalmente, lembrada no navegador.

![Tela de Login do Softagon Relay em Português](../images/pt-BR/login.png)

### 2.2 Início e Barra de Comando (`/console`)
Na tela inicial você vê o status do servidor em tempo real (`Saudável · N sessões`), acessa a lista de sessões com um clique ou digita diretamente qualquer número de WhatsApp (com máscara e validação internacional automática) e pressiona `↵` para iniciar o pareamento.

![Tela Inicial e Barra de Comando do Softagon Relay em Português](../images/pt-BR/home.png)

### 2.3 Conectar Novo Número via QR Code ou Código de 8 Caracteres (`/console/connect`)
Ao criar a sessão, o QR Code SVG aparece ao vivo com contador de renovação automática (pressione `r` para gerar um novo QR imediatamente), junto com a aba de **código de 8 caracteres** para parear direto pelo celular sem câmera. No aparelho, abra **WhatsApp → Aparelhos conectados → Conectar aparelho** (compatível com contas pessoais e **WhatsApp Business / Coexistence** via `whatsapp-rust 0.8.0`). Erros de protocolo e conexão são exibidos já traduzidos nos 10 idiomas e o dispositivo aparece como **Softagon Relay**.

![Tela de Pareamento por QR Code do Softagon Relay em Português](../images/pt-BR/connect.png)

### 2.4 Gerenciamento de Sessões e Envio de Teste (`/console/sessions`)
Gerencie todas as suas conexões em um só lugar:
- Copie **ID** e **JID** da sessão com um clique.
- Acompanhe em **Integrações** o status traduzido do Whisper, armazenamento de mídia, webhooks e o atalho direto para a documentação do **Servidor MCP**.
- Clique em **Enviar mensagem** para testar o envio diretamente pela interface (com validação internacional e resolução automática do 9º dígito para Brasil, México e Argentina).
- Use o menu **Ações (`⌘K` / `Ctrl+K`)** para reiniciar, reconectar, fazer logout ou **excluir sessões desconectadas** (sessões conectadas são protegidas contra exclusão acidental).

![Tela de Gerenciamento de Sessão do Softagon Relay em Português](../images/pt-BR/session.png)

### 2.5 Eventos e Webhooks (`/console/events`)
Cadastre URLs para receber eventos em tempo real nos **12 tipos de evento** (`session.status`, `session.disconnected`, `message.received`, `message.sent`, `message.edited`, `message.revoked`, `message.ack`, `message.transcription.completed`, `message.transcription.failed`, `group.updated`, `chat.presence`, `chat.archived`). O Relay gera automaticamente um segredo HMAC-SHA256, valida cabeçalhos customizados na criação e permite ativar, pausar ou remover assinaturas.

![Tela de Eventos e Webhooks do Softagon Relay em Português](../images/pt-BR/events.png)

### 2.6 Referência Interativa da API (`/console/api`)
Gerada dinamicamente a partir do contrato `/openapi.yaml` (também disponível em **`/openapi.json`** para integração direta com agentes de IA, n8n, Postman e SDKs), permite filtrar endpoints, copiar exemplos prontos em **cURL, JavaScript, Python e PHP** e executar chamadas reais contra o servidor (`⌘↵` / `Ctrl+↵`).

![Referência Interativa da API do Softagon Relay em Português](../images/pt-BR/api.png)

### 2.7 Documentação do Servidor MCP (`/console/mcp`)
Alterne entre **API** e **MCP** diretamente pelo seletor no topo (ou pressione `g` depois `m`). Copie configurações JSON prontas para **Streamable HTTP**, **stdio (Docker)** e **stdio (Binário)** (com revelação opcional da chave atual) e pesquise todas as **30 ferramentas MCP nativas** com selos de segurança, parâmetros e exemplos de payload.

![Documentação do Servidor MCP do Softagon Relay em Português](../images/pt-BR/mcp.png)

### Atalhos de teclado
| Atalho | Ação |
|---|---|
| `⌘K` / `Ctrl+K` | Abre a barra de comando ou o painel de ações da sessão |
| `/` | Foca a busca |
| `n` | Conectar novo número |
| `g` depois `s` / `e` / `a` / `m` | Ir para Sessões / Eventos / API / MCP |
| `r` | Gerar novo QR Code na tela de conexão |
| `?` | Exibir folha de atalhos |

---

## 3. API HTTP (`/v1`) & Autenticação

Todas as rotas `/v1/*` (exceto `GET /v1/health`) exigem:

```http
Authorization: Bearer <RELAY_API_KEY>
```

| Método | Endpoint | Função |
|---|---|---|
| `GET` | `/v1/health` | Saúde do servidor (público) |
| `GET` / `POST` | `/v1/sessions` | Listar ou criar sessão |
| `GET` / `DELETE` | `/v1/sessions/{id}` | Detalhes ou excluir sessão desconectada (`409` se conectada) |
| `GET` | `/v1/sessions/{id}/qr` · `/qr.svg` | QR Code em JSON ou SVG |
| `GET` | `/v1/sessions/{id}/status` | Estado de conexão ao vivo |
| `POST` | `/v1/sessions/{id}/reconnect` | Reiniciar e gerar novo ciclo de QR |
| `POST` | `/v1/sessions/{id}/logout` | Desconectar aparelho do WhatsApp |
| `POST` | `/v1/sessions/{id}/messages/text` | Enviar texto (aceita `Idempotency-Key` e resolve 9º dígito BR/MX/AR) |
| `POST` | `/v1/sessions/{id}/messages/media` | Enviar imagem, vídeo, áudio ou documento |
| `GET` | `/v1/messages/{id}` | Consultar status/detalhes da mensagem |
| `GET` | `/v1/sessions/{id}/chats` | Listar conversas recentes (somente leitura) |
| `GET` | `/v1/sessions/{id}/chats/{chat_jid}/messages` | Ler histórico persistido da conversa (somente leitura; MCP `get_chat_messages`) |
| `GET` | `/v1/sessions/{id}/messages/search` | Buscar mensagens persistidas (somente leitura; MCP `search_messages`) |
| `GET` / `POST` | `/v1/messages/{id}/transcription` | Consultar ou reprocessar transcrição Whisper |
| `POST` | `/v1/sessions/{id}/chats/archive` | Arquivar ou desarquivar conversa (via App State Sync) |
| `GET` / `POST` | `/v1/webhooks` | Listar ou criar webhook |
| `GET` / `PATCH` / `DELETE` | `/v1/webhooks/{id}` | Inspecionar, atualizar ou remover webhook |

> Esta tabela mostra os endpoints principais. A lista completa (contatos, grupos, reações, localização, mídia, métricas e pareamento) está em `/openapi.yaml` ou `/docs` na sua instância e na [versão em inglês](../en/README.md).

---

## 4. Webhooks Assinados (HMAC-SHA256)

Eventos emitidos: `session.status`, `session.disconnected`, `message.received`, `message.sent`, `message.edited`, `message.revoked`, `message.ack`, `message.transcription.completed`, `message.transcription.failed`, `group.updated`, `chat.presence`, `chat.archived`.

Cabeçalhos enviados em cada entrega (**at-least-once** com backoff exponencial + jitter):
- `X-Relay-Event-Id`: ID único UUIDv7 para deduplicação
- `X-Relay-Event-Type`: tipo do evento
- `X-Relay-Timestamp`: Unix timestamp em segundos
- `X-Relay-Signature`: `sha256=<hex(HMAC-SHA256(secret, "{timestamp}.{raw_body}"))>`

Quando um evento `message.received` ou `message.sent` traz mídia, `data` também inclui `mime_type`, `filename`, `size` (bytes), `media_id` e `caption`. Valores ausentes permanecem `null`. A inscrição padrão é `message.received`, `message.sent` e `session.disconnected`; inscreva-se em `message.transcription.completed` / `message.transcription.failed` (ou `*`) para receber transcrições.

---

## 5. Transcrição Local (Whisper) e Storage S3

- **Áudios:** decodificados em Rust puro (Symphonia + `symphonia-opus` + Rubato 16 kHz mono, sem FFmpeg) e transcritos localmente com `whisper.cpp` (modelo `base` multilíngue carregado sob demanda e descarregado após inatividade). Áudios recebidos, inclusive notas de voz no chat consigo mesmo da conta pareada, entram na fila automaticamente. Inscreva-se em `message.transcription.completed` (ou `*`) para receber a transcrição junto com `message_id`, `chat_jid`, `from_me` e `source`. Os campos já existentes do payload permanecem iguais.
- **Mídia S3/R2/MinIO:** defina `MEDIA_STORAGE=s3`, `S3_BUCKET`, `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY` e `S3_ENDPOINT_URL`.

---

## 6. Servidor MCP Local para Agentes de IA (`v0.3.0+`)

O Softagon Relay inclui um **MCP Server (Model Context Protocol)** nativo em Rust (`rmcp`) conectado diretamente à camada interna `RelayService` (sem depender do HTTP REST):

- **STDIO (padrão local):** execute `softagon-relay mcp` (ou `softagon-relay mcp --stdio`). Logs vão estritamente para `stderr`, mantendo `stdout` limpo para JSON-RPC.
- **Streamable HTTP:** execute `softagon-relay mcp --http` ou ative `MCP_HTTP_ENABLED=true` junto com `softagon-relay serve` — escuta em `127.0.0.1:8091/mcp` por padrão (no Docker, atrás de `-p 127.0.0.1:8091:8091`, use `MCP_HTTP_HOST=0.0.0.0` + `MCP_ALLOW_CONTAINER_BIND=true`), sempre com validação de `Host`/`Origin` contra DNS rebinding e `Authorization: Bearer <RELAY_API_KEY>`.
- **Ferramentas disponíveis:** `list_sessions`, `create_session`, `create_pairing_link`, `request_pair_code`, `get_session_status`, `list_chats`, `search_messages`, `get_chat_messages`, `get_message_transcription`, `get_contact`, `list_contacts`, `save_contact`, `sync_contacts`, `check_whatsapp`, `get_profile_picture`, `list_groups`, `get_group_info`, `subscribe_presence`, `send_chat_presence`, `archive_chat`, `mark_read`, `send_text_message`, `send_media_message`, `send_reaction`, `send_location`, `send_contact`, `edit_message`, `revoke_message`, e (desabilitadas por padrão) `logout_session` / `delete_session` (exigem `MCP_ALLOW_DESTRUCTIVE=true` e `confirm: true`).
- **Auditoria:** todas as chamadas MCP são gravadas em `mcp_audit_log` no SQLite.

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
        "RELAY_API_KEY": "<cole-sua-chave-gerada>"
      }
    }
  }
}
```

> Para uso **standalone** sem outro container `softagon-relay` rodando, adicione `"-e", "MCP_RESTORE_SESSIONS=true"` em `args`. Com o container principal rodando, prefira **Streamable HTTP** no mesmo container (`-p 127.0.0.1:8091:8091 -e MCP_HTTP_ENABLED=true -e MCP_HTTP_HOST=0.0.0.0 -e MCP_ALLOW_CONTAINER_BIND=true`).

### 6.2 Grok Bot, Pareamento Sem Login e Recursos de Atendimento (`v0.3.8+`)

- **Grok Bot (Template 1 clique + Guia):** importe direto com **[Adicionar ao Grok Bot](https://x.ai/bot/Xe4LpCGaepuE-J2BYH363)** ou veja [`docs/grok-bot.md`](../grok-bot.md) e [`integrations/grok-bot/TEMPLATE.md`](../../integrations/grok-bot/TEMPLATE.md) para instalar o binário nativo em `/workspace/softagon-relay`.
- **Link temporário de pareamento (`/pair/{token}`):** `POST /v1/sessions/{id}/pair-link` (ou MCP `create_pairing_link`) abre o **QR Code** direto no navegador sem pedir `RELAY_API_KEY`, renova automaticamente ciclos expirados por até 10 min e oferece `qr.png` nativo e **código de 8 caracteres** (`POST /v1/sessions/{id}/pair-code` / MCP `request_pair_code`) como alternativa.
- **Webhooks com autenticação Bearer ou cabeçalho customizado:** passe `bearer_token` ou `auth_header_name`/`auth_header_value` em `POST`/`PATCH /v1/webhooks` (sem precisar de proxy para rotinas do Grok Bot). Respostas `401`/`403` interrompem retentativas automaticamente.
- **Contexto completo de atendimento:** webhooks e histórico incluem `sender_name` (nome no WhatsApp), `sender_phone` (resolvido inclusive para contatos `@lid`), mensagens enviadas pela equipe pelo celular (`from_me: true`, `source: "device_sync"`), timestamp real sem flood de `is_history_sync`, além de `sticker`, `reaction`, `location` e `contact`.
- **Novas ferramentas MCP, endpoints REST e melhorias do motor (`v0.4.0`–`v0.5.0`):** `reply_to_message_id`, `send_reaction`, `send_chat_presence`, `archive_chat`, `subscribe_presence`, `as_voice_note` (PTT), `sticker`, `send_location`, `send_contact`, `edit_message`, `revoke_message`, agenda persistente de contatos (`list_contacts`, `save_contact`, `sync_contacts` com sync limpo pós-pareamento), `check_whatsapp`, `get_profile_picture`, `list_groups` (com participantes completos), `get_group_info`, download direto `GET /v1/media/{media_id}`, retenção `MEDIA_RETENTION_DAYS`, backup online duplo `softagon-relay backup`, métricas Prometheus `GET /v1/metrics`, alertas `session.disconnected`, migração automática de histórico `@lid`, fallback SQLite para `quoted.text`, agrupamento de rajadas `WEBHOOK_COALESCE_SECONDS` (padrão global `0`; `4s` no kit Grok Bot), links `/pair/{token}` persistidos em SQLite após restart (hash SHA-256 + headers de segurança), versão visível em `/v1/health` e na interface, erros traduzidos nos 10 idiomas, página `/console/mcp` dedicada, motor **`whatsapp-rust 0.8.0`** com suporte completo a **WhatsApp Business / Coexistence**, binários nativos verificados via SHA-256 para **`linux-x86_64` e `linux-arm64`** (com Whisper portável `GGML_NATIVE=OFF` e Console embutidos), `RELAY_API_KEY_FILE` (`chmod 600` / Docker secrets) e `RELAY_ENV_FILE`.

---

## 7. Benchmark Real de Produção (Auditoria Contínua de 8 Horas)

Medido em produção real (**2026-11-27/28**, 16 checkpoints a cada 30 min, `linux/amd64`, `--features whisper`, 1 conta real de WhatsApp ativa):

| Indicador | Resultado Medido (8h Contínuas) |
|---|---|
| **RAM em regime estacionário** | **31,7–32,1 MiB** (sem vazamento de memória após 8h) |
| **RAM de pico (Whisper `base` ativo)** | **286,4 MiB** com descarga automática em idle de volta para **~32 MiB** |
| **CPU média** | **0,04%–0,19%** |
| **Webhooks entregues (Bearer + HMAC)** | **1.083** (`0` falhas de auth, `0` vazamentos de `status@broadcast`) |
| **Resolução `@lid` → telefone** | **100% (`127/127`)** em conversas privadas e grupos |
| **Transcrição offline de áudios (CPU)** | **100% (`5/5`)**, até **4,5× mais rápido que tempo real** |
| **Erros críticos (`ERROR`) em 8h** | **`0`** (maior sequência contínua conectada: **6h20**) |

---

## 8. Suporte e Contato

Precisa de suporte dedicado, integrações sob medida ou consultoria em IA e mensageria?  
Visite **[softagon.com.br](https://softagon.com.br)** e fale com a equipe da **Softagon Sistemas**.
