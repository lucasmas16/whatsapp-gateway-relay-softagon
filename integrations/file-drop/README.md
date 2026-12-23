# File-drop sidecar

Authenticated HTTP service that stores WhatsApp receipts and ledger rows on disk. It never logs API keys or file contents.

`GET /health` is the only unauthenticated route. Every other route requires a Bearer key.

## Keys

| Variable | Meaning |
|---|---|
| `RELAY_API_KEY` | Always required. Used to download media from the relay. |
| `FILE_DROP_API_KEY` | Key callers send to this service. At least 16 characters and different from `RELAY_API_KEY`. When unset, callers use `RELAY_API_KEY`. |
| `FILE_DROP_ACCEPT_RELAY_KEY` | `true` also accepts `RELAY_API_KEY` while callers migrate. Defaults to `false`. |

Put the two `FILE_DROP_*` variables in `.env.file-drop`, not in `.env`. Compose passes `.env` to the relay too, so a change there makes the next `docker compose up` recreate `softagon-relay`.

## Run without recreating the relay

A full `docker compose up` can rebuild or replace `softagon-relay`. Start only this service:

```bash
mkdir -p ./whatsapp-files
# Windows example:
# mkdir C:\Users\Lucas\Documents\WhatsApp
# set FILE_DROP_HOST_DIR=C:/Users/Lucas/Documents/WhatsApp

docker compose up -d --no-deps --build file-drop
```

`FILE_DROP_HOST_DIR` defaults to `./whatsapp-files`. Point it at the host folder that should appear as `/files` in the container.

Equivalent `docker run` (same Compose network as the relay):

```bash
docker build -t softagon/file-drop:local ./integrations/file-drop
docker run -d --name file-drop --restart unless-stopped \
  --network whatsapp-gateway-relay-softagon_default \
  --env-file .env \
  --env-file .env.file-drop \
  -e FILES_ROOT=/files \
  -e RELAY_BASE_URL=http://softagon-relay:8080 \
  -v "${FILE_DROP_HOST_DIR:-$PWD/whatsapp-files}:/files" \
  softagon/file-drop:local
```

Do not publish this container on a public host port. Reach it on the Docker network (`http://file-drop:8080`) or through a TLS tunnel.

## API

```bash
curl -sS https://files.example.com/health

curl -sS -X POST https://files.example.com/files \
  -H "Authorization: Bearer $FILE_DROP_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"path":"Comprovantes/2026-12/nota.txt","text":"ok"}'

curl -sS -X POST https://files.example.com/files \
  -H "Authorization: Bearer $FILE_DROP_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"path":"Comprovantes/2026-12/foto.jpg","media_id":"<media_id>"}'

curl -sS -X POST https://files.example.com/ledger \
  -H "Authorization: Bearer $FILE_DROP_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"file":"Comprovantes/ledger.csv","row":{"data":"2026-12-22","valor":"23.50"}}'

curl -sS "https://files.example.com/files?prefix=Comprovantes" \
  -H "Authorization: Bearer $FILE_DROP_API_KEY"
```

`POST /files` accepts exactly one of `media_id`, `data_base64`, or `text`. `media_id` is downloaded from `GET /v1/media/{media_id}` on the relay. Paths are relative to `/files`. `..`, absolute paths, and Windows-invalid characters are rejected. Existing files get a `_1`, `_2`, … suffix unless `overwrite` is true. The body limit is 50 MB.
