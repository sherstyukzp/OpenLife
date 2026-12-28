# OpenLife

Home LAN app. **One repository** for the server and every client (Android, iOS, later chat/TTS). New work belongs here, not in [kaizen-server](https://github.com/sherstyukzp/kaizen-server).

## Layout

```
.
├── openlife-server/   # v1 LAN backend (Axum + SQLite)
├── android/           # Android client (not started)
├── ios/               # iOS client (not started)
└── clients/           # other clients — chat/TTS, CLI (not started)
```

| Path | What |
|------|------|
| [`openlife-server/`](openlife-server/) | Pairing, productivity CRUD, delta sync, finance. See its README to run. |
| [`android/`](android/) | Native Android client against `/v1`. |
| [`ios/`](ios/) | Native iOS client against `/v1`. |
| [`clients/`](clients/) | Extra clients (chat, TTS, CLI) that are not the phone apps. |

The LAN backend tree was copied from [kaizen-server#3](https://github.com/sherstyukzp/kaizen-server/pull/3) (`openlife-server/` on `cursor/rust-lan-backend-34ef`).
