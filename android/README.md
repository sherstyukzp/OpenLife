# Android

Native OpenLife client. **UI writes to local SQLite first.** Sync push/pull runs when the home host is reachable (LAN `openlife.local:8787` or a stored Tailscale URL) — the same `/v1`, not a second backend.

## What this client does

| Piece | Where |
|---|---|
| Tasks, mutation queue, pull cursor | Room (`openlife.db`) |
| JWT, `device_id`, host URLs, own-provider LLM key | EncryptedSharedPreferences |
| Register / login / pairing | `POST /v1/auth/register`, `/token`, `/pair/complete` |
| Delta sync | `POST /v1/sync/push` then `GET /v1/sync/pull` |
| LLM picker | On-device NLU when command pack synced (else phrase stub) / LAN stored key / own keys. LLM inference is never in Axum. |
| Channels | Top-left menu opens a drawer. Default chat «Усе»; extra channels live in folders. |

**Усе** is a chat with AI, not a task form. Send a message; with **На пристрої** and a synced format-7 command pack (`filesDir/models/command/<version>/`), `NluEngine` runs `nlu.int8.onnx` and maps intents to chat CRUD; otherwise the phrase stub replies. Cloud modes use a provider key. Entity CRUD happens from that turn and syncs via `/v1`.

Offline at work: create a task from chat → it is queued locally with «очікує sync». At home (or with Tailscale up) the queue is pushed.

## Run

Android Studio: open the `android/` folder (not the repo root).

```bash
cd android
# sdk.dir in local.properties, or ANDROID_HOME
./gradlew :app:assembleDebug
./gradlew :app:testDebugUnitTest
```

minSdk 26, compileSdk 35. Cleartext HTTP is allowed for the LAN host.

## LLM picker

One active mode, chosen explicitly:

1. **На пристрої** — default. No weights yet → stub reply on the phone. Axum is not called.
2. **LAN** — fetch the household provider key from `GET /v1/ai/key`. Inference still runs on the phone.
3. **Власний провайдер** — OpenRouter / OpenAI / Anthropic or an OpenAI-compatible URL. The key stays on the phone and can be copied to the LAN key store.
