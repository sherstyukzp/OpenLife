# OpenLife LAN backend

Axum + SQLite home server for productivity (goals, projects, habits, tasks, notes) and finance (books, accounts, categories, transactions, budgets). CLI `openlife` and MCP stdio (`openlife mcp`) are thin HTTP clients of the same `/v1` API.

This tree lives in the [OpenLife](https://github.com/sherstyukzp/OpenLife) monorepo.

## Run (no Docker)

```bash
cp .env.example .env
# set SECRET_KEY (openssl rand -hex 32)
cargo run -p openlife-server
```

Listens on `0.0.0.0:8787`. Data: `./data/openlife.sqlite3`. Backup copies go to `./data/backups/` (`POST /v1/backup` while signed in, plus a daily copy).

- Health: `GET /health`
- Ready: `GET /readyz`
- OpenAPI: `/docs` and `/openapi.json`
- Meta: `GET /v1/meta` (`setup_required`, `has_admin`)
- First user (admin): `POST /v1/auth/register` with no invite
- Later users: admin `POST /v1/auth/invite`, then `POST /v1/auth/register` with `invite_code`
- Pairing (second device of the same user): `POST /v1/auth/pair/start` then `POST /v1/auth/pair/complete`
- LAN discovery: mDNS `_openlife._tcp` as `openlife.local`
- CLI: `cargo run -p openlife-cli` (interactive prompt) or `cargo run -p openlife-cli -- health` / `tasks list`
- MCP: `openlife mcp` (stdio JSON-RPC; `OPENLIFE_URL` + `OPENLIFE_API_KEY`)

On the mini-PC, `openlife-server invite` prints an invite code without HTTP (needs an admin already).

iOS App Transport Security: allow HTTP for `openlife.local` or put TLS in front.

Chat (`POST /v1/chat/completions`) and speech (`POST /v1/speech`) return 501 in v1. HTTP MCP `POST /v1/mcp` is a 501 placeholder; use stdio.

## systemd (default on Ubuntu mini-PC)

Copy `openlife.service` and `/etc/openlife.env` (`SECRET_KEY`, `DATA_DIR=/var/lib/openlife`). See the repo Ubuntu deploy notes. Do not publish port 8787 on the WAN.
