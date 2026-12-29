# Android

Native OpenLife client. **UI writes to local SQLite first.** Sync push/pull runs when the home host is reachable (LAN `openlife.local:8787` or a stored Tailscale URL) — the same `/v1`, not a second backend.

## What this client does

| Piece | Where |
|---|---|
| Tasks, mutation queue, pull cursor | Room (`openlife.db`) |
| JWT, `device_id`, host URLs, own-provider LLM key | EncryptedSharedPreferences |
| Register / login / pairing | `POST /v1/auth/register`, `/token`, `/pair/complete` |
| Delta sync | `POST /v1/sync/push` then `GET /v1/sync/pull` |
| LLM picker | On-device (default) / LAN sidecar / own keys. No autofailover. |
| Channels | Top-left menu opens a drawer. Default chat «Усе»; extra channels live in folders. |

Offline at work: add a task → it shows in the local list with «очікує sync». At home (or with Tailscale up) the queue is pushed.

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

1. **На пристрої** — default, works without Axum.
2. **LAN sidecar** — `POST /v1/chat/completions` on the same host as sync. If the host is down, the app errors; it does not switch modes.
3. **Власний провайдер** — OpenRouter / OpenAI / Anthropic or an OpenAI-compatible URL. The key stays on the phone.
