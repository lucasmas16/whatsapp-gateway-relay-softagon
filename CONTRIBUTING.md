# Contributing to Softagon Relay

Thank you for your interest in contributing to **Softagon Relay**!

## Development Setup

### Prerequisites
- **Rust** `1.94+` (`rustup`)
- **Bun** `1.4+` (recommended, Bun-first with committed `console/bun.lock`) — or Node.js `20+` as local fallback for the embedded Web Console (`console/`)
- **Docker** (optional, required for full container builds with `whisper.cpp`)

> **Note on `whisper-rs`:** Local `cargo test` compiles without `cmake`/`clang` by default. The `whisper` Cargo feature is enabled in `Dockerfile` (or locally with `--features whisper` when `cmake` and `clang` are installed).

### Local Git Hooks (Required)
Run the quality checks locally via `.githooks/pre-push` (fast feedback before pushing):

```bash
git config core.hooksPath .githooks
```

Before pushing, the hook automatically runs:
1. `bun scripts/check-i18n-docs.mjs` (10-language key parity, version sync, PII check, and localized doc screenshots)
2. `bun scripts/check-migration-checksums.mjs` (released SQLx files stay byte-identical and LF-only)
3. `cd console && bun run build` (`vue-tsc -b && vite build`)
4. `cargo fmt --check`
5. `cargo clippy --all-targets -- -D warnings`
6. `cargo test`

The same checks (plus `bun audit --prod --audit-level=high` and `cargo audit`) run in GitHub Actions (`.github/workflows/ci.yml`) on every PR, push to `main`, and release tag, so a skipped hook (`--no-verify`) is still caught. Standard runners are free for public repositories.

## Architecture Guidelines

- **Shared domain layer (`src/core/service.rs`):** Both the REST API (`src/api/`) and the MCP server (`src/mcp/`) must call `RelayService` directly. Do not couple MCP handlers to HTTP REST endpoints.
- **MCP safety defaults:** STDIO is the default local transport (all logs to `stderr`). Streamable HTTP binds to loopback by default; non-loopback only with the explicit `MCP_ALLOW_CONTAINER_BIND=true` Docker opt-in, always keeping `Origin` validation and Bearer authentication. Destructive tools remain disabled by default unless `MCP_ALLOW_DESTRUCTIVE=true` and `confirm: true`.
- **Single-container simplicity:** Avoid introducing mandatory external services (PostgreSQL, Redis, Chromium, FFmpeg).
- **SQLx migrations are append-only:** never edit a file under `migrations/` after it has shipped. Add `migrations/00XX_*.sql` instead. Keep those files LF-only (`.gitattributes` sets `eol=lf`) because SQLx checksums hash the raw bytes.
- **10-language Web Console:** Keep `console/src/i18n/{pt-BR,en,es,fr,id,bew,su,jv,bbc,ms}.json` in sync when adding UI strings. In `vue-i18n` v11, escape literal braces containing spaces as `"{'{'}"` and `"{'}'}"`.

## Good Ways to Contribute

- Check open [`good first issue`](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/labels/good%20first%20issue) tickets.
- Add webhook signature verification examples, workflow templates (e.g. n8n), or new UI/documentation translations.
- Report bugs or propose features via [GitHub Issues](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/issues) or [Discussions](https://github.com/SoftagonSistemas/whatsapp-gateway-relay-softagon/discussions).

## Pull Request Checklist

- [ ] Code formatted (`cargo fmt`) and passes `cargo clippy --all-targets -- -D warnings`
- [ ] All tests pass (`cargo test`) and new behavior includes unit/integration tests
- [ ] Console builds cleanly (`cd console && npm run build`) if frontend files changed
- [ ] No real phone numbers, API keys, or `.env` files included
- [ ] Updated `CHANGELOG.md` / relevant docs when adding user-facing features
