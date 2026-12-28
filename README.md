# OpenLife

Home LAN app. **One repository** for the server and every client (Android, iOS, later chat/TTS). All new work belongs here.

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
