# OpenLife LAN backend

Axum + SQLite home server for productivity (goals, projects, habits, tasks, notes) and finance (books, accounts, categories, transactions, budgets). CLI `openlife` and MCP stdio (`openlife mcp`) are thin HTTP clients of the same `/v1` API.

This tree lives in the [OpenLife](https://github.com/sherstyukzp/OpenLife) monorepo.

## Run (no Docker)

```bash
cp .env.example .env
# set SECRET_KEY (openssl rand -hex 32)
cargo run -p openlife-server
```

Listens on `0.0.0.0:8787`. Data: `./data/openlife.sqlite3`. Backup copies go to `./data/backups/` (`POST /v1/backup` while signed in, plus a daily copy). Voice and command/NLU artifacts live in `./data/models/` (`GET`/`PUT`/`DELETE /v1/models…`). The process stores and serves those files; it does not train or run them. On-device inference for phones is implemented in `crates/openlife-nlu` (shared decode/mapper logic) and mobile `NluEngine` (ONNX Runtime + tokenizer).

- Health: `GET /health`
- Ready: `GET /readyz`
- Models UI: `GET /` and `GET /models` (login, then list, multi-file PUT, delete file or version)
- OpenAPI: `/docs` and `/openapi.json`
- Meta: `GET /v1/meta` (`setup_required`; `has_admin` is true once any user exists)
- First user creates the house: `POST /v1/auth/register`
- Later users register the same way (no invite). Every registered user has the same rights.
- Pairing (second device of the same user): `POST /v1/auth/pair/start` then `POST /v1/auth/pair/complete`
- LAN discovery: mDNS `_openlife._tcp` as `openlife.local`
- CLI: `cargo run -p openlife-cli` (interactive prompt) or `cargo run -p openlife-cli -- health` / `tasks list`
- MCP: `openlife mcp` (stdio JSON-RPC; `OPENLIFE_URL` + `OPENLIFE_API_KEY`)

iOS App Transport Security: allow HTTP for `openlife.local` or put TLS in front.

The server does **not** run an LLM. `POST /v1/chat/completions` and `POST /v1/speech` return 501. `GET /v1/ai/config` says inference is on the client. `GET`/`PUT`/`DELETE /v1/ai/key` stores an optional provider API key for phones to fetch. HTTP MCP `POST /v1/mcp` is a 501 placeholder; use stdio.

On-device models (any signed-in user):

- Browser: open `http://127.0.0.1:8787/models`, sign in, pick kind/version/format/level/role, upload files, or delete a file/version from the catalog
- `GET /v1/models` — versioned catalog (`command` and `voice`)
- `GET /v1/models/{kind}/{version}/{filename}` — download
- `PUT /v1/models/{kind}/{version}/{filename}` — upload/replace (optional headers `x-openlife-format`, `x-openlife-level`, `x-openlife-role`)
- `DELETE /v1/models/{kind}/{version}/{filename}` — remove one file
- `DELETE /v1/models/{kind}/{version}` — remove a whole version
- CLI: `openlife models list`, `openlife models put command light_2026.12.29 ./nlu.int8.onnx`, `openlife models get … -o ./out`

## systemd (default on Ubuntu mini-PC)

Copy `openlife.service` and `/etc/openlife.env` (`SECRET_KEY`, `DATA_DIR=/var/lib/openlife`). See the repo Ubuntu deploy notes. Do not publish port 8787 on the WAN.
