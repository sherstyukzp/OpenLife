# OpenLife LAN backend

Axum + SQLite home server for productivity (goals, projects, habits, tasks, notes) and finance (books, accounts, categories, transactions, budgets).

This tree lives in the [OpenLife](https://github.com/sherstyukzp/OpenLife) monorepo. It was copied from [`openlife-server/` in kaizen-server#3](https://github.com/sherstyukzp/kaizen-server/pull/3).

## Run

```bash
cp .env.example .env
# set SECRET_KEY (openssl rand -hex 32)
cargo run -p openlife-server
```

Listens on `0.0.0.0:8787`. Data: `./data/openlife.sqlite3`. Backup copies go to `./data/backups/` (`POST /v1/backup` while signed in, plus a daily copy).

- Health: `GET /health`
- Ready: `GET /readyz`
- OpenAPI: `/docs` and `/openapi.json`
- First user: `POST /v1/auth/register`
- Pairing: `POST /v1/auth/pair/start` then `POST /v1/auth/pair/complete`
- LAN discovery: mDNS `_openlife._tcp` as `openlife.local`

iOS App Transport Security: allow HTTP for `openlife.local` or put TLS in front.

Chat (`POST /v1/chat/completions`) and speech (`POST /v1/speech`) return 501 in v1.

## Docker

```bash
docker compose up --build
```

## systemd

Copy `openlife.service` and `/etc/openlife.env` (`SECRET_KEY`, `DATA_DIR=/var/lib/openlife`).
