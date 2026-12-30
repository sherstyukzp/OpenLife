# iOS

Native SwiftUI client for the OpenLife LAN backend. Source of truth on the phone is **local SQLite**; the home server is the canon after delta sync.

Open `ios/OpenLife.xcodeproj` in Xcode 16+ (iOS 17). Bundle id `com.ukropsoft.OpenLife`.

## What this client does

- **Duet-style drawer.** Top-left menu opens the sidebar. Default chat is **Усе**. Extra workspaces are channels grouped in folders; a channel can be edited or deleted (Усе cannot). A folder can be deleted; its channels stay, unfiled. Tap the chat title to edit a channel or clear its history.
- **Chat with AI.** Every channel, including **Усе**, is a conversation. The composer sends a message; the on-device stub (or a cloud provider key) replies. Entity CRUD happens from that turn and syncs via `/v1`. Messages stay on the channel they were written in.
- **First install.** With no session, the app opens **Підключення**: server address, **Реєстрація** (name, email, password) and **Вхід** (email, password). Register is open; there is no invite code.
- **Pairing.** Log in, or complete a pairing code on `/v1/auth/pair/complete`. Access and refresh JWTs plus `device_id` live in Keychain. A 401 retries once with `POST /v1/auth/refresh`.
- **Sync.** One engine for LAN (`http://openlife.local:8787`) and Tailscale MagicDNS. Push the mutation queue, then pull. Unreachable host → queue stays, UI stays usable.
- **LLM picker** (TacticMap contract): **on-device** (NLU command pack when synced; else phrase stub) / **LAN** (fetch the provider key from `GET /v1/ai/key`) / **own provider**. LLM inference never runs on OpenLife. **Command NLU** (`nlu.int8.onnx`, format 7) runs on the phone after **Налаштування → Оновити моделі**.
- **On-device NLU (format 7).** Models land under Application Support `OpenLife/Models/command/<version>/`. Chat in **На пристрої** mode calls `NluEngine` (ONNX + tokenizer). The Xcode project links SPM ([`CrispStrobe/onnxruntime-spm`](https://github.com/CrispStrobe/onnxruntime-spm) 1.24.2 — mirror while Microsoft's official ONNX SPM repo is unavailable — plus `swift-transformers`) and defines `OPENLIFE_NLU_ORT` on the **OpenLife** target. After cloning, resolve packages once (File → Packages → Resolve Package Versions).

ATS allows HTTP for `openlife.local` and `*.ts.net`, plus local networking. Prefer TLS later.

## Run

```bash
cd ios
xcodebuild -scheme OpenLife \
  -destination 'platform=iOS Simulator,name=iPhone 16' \
  -only-testing:OpenLifeTests/NluDecoderTests \
  -only-testing:OpenLifeTests/CommandPackLocatorTests \
  test
```

## Verify on-device NLU (Mac)

1. Run **openlife-server** on the LAN with a format-7 **command** pack published (models page or `models/catalog.json`).
2. Open the app on simulator or device; complete **Підключення** (register or login).
3. **Налаштування → Оновити з сервера** (or run a full **Синхронізувати**). Confirm **Моделі** lists `command/<version>` and **Command NLU** shows **Готово (version)**.
4. Set LLM mode to **На пристрої**; in **Усе** send e.g. `створи ціль пробіжка`. The assistant reply should mention intent `goal_create` and slots, not only the phrase stub.
5. If **Command NLU** fails, check Application Support `OpenLife/Models/command/<version>/` for `nlu.int8.onnx`, `tokenizer.json`, `labels.json`, and `lineage.json` (format 7). After **Оновити з сервера**, the row should show **Готово (version)** once ONNX loads; a generic message before opening Settings usually means the engine has not warmed up yet.

`--ui-testing-connect` clears the session so UI tests see the first-install connect screen. `--ui-testing-offline` skips pairing so UI tests can open the chat with no home server. `--ui-testing-open-settings` and `--ui-testing-edit-channel` open those sheets for screenshots.
