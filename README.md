# OpenLife

Home LAN app. **One repository** for the server and every client (Android, iOS, later chat/TTS). All new work belongs here.

## Layout

```
.
├── openlife-server/   # LAN backend + `openlife` CLI / MCP stdio
├── android/           # Android client (local SQLite + sync)
├── ios/               # iOS client (local SQLite, pairing, delta sync)
└── clients/           # other clients — chat/TTS
```

| Path | What |
|------|------|
| [`openlife-server/`](openlife-server/) | Equal users, pairing, productivity CRUD, delta sync, finance, voice/command model files, `openlife` CLI. See its README to run. |
| [`android/`](android/) | Native Android client: local SQLite, channel chat, mutation queue, pairing, LLM picker. |
| [`ios/`](ios/) | Native iOS client: local SQLite, channel chat, pairing, `/v1` sync, on-device LLM picker. |
| [`clients/`](clients/) | Extra clients (chat, TTS) that are not the phone apps. |
