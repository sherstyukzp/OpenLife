# iOS

Native SwiftUI client for the OpenLife LAN backend. Source of truth on the phone is **local SQLite**; the home server is the canon after delta sync.

Open `ios/OpenLife.xcodeproj` in Xcode 16+ (iOS 17). Bundle id `com.ukropsoft.OpenLife`.

## What this client does

- **Duet-style drawer.** Top-left menu opens the sidebar. Default chat is **Усе**. Extra workspaces are channels grouped in folders; a channel can be edited or deleted (Усе cannot).
- **Chat with AI.** Every channel, including **Усе**, is a conversation. The composer sends a message; the on-device stub (or a cloud provider key) replies. Entity CRUD happens from that turn and syncs via `/v1`. Messages stay on the channel they were written in.
- **First install.** With no session, the app opens **Підключення**: server address, **Реєстрація** (name, email, password) and **Вхід** (email, password). Register is open; there is no invite code.
- **Pairing.** Log in, or complete a pairing code on `/v1/auth/pair/complete`. JWT and `device_id` live in Keychain.
- **Sync.** One engine for LAN (`http://openlife.local:8787`) and Tailscale MagicDNS. Push the mutation queue, then pull. Unreachable host → queue stays, UI stays usable.
- **LLM picker** (TacticMap contract): **on-device** (NLU command pack when synced; else phrase stub) / **LAN** (fetch the provider key from `GET /v1/ai/key`) / **own provider**. LLM inference never runs on OpenLife. **Command NLU** (`nlu.int8.onnx`, format 7) runs on the phone after **Налаштування → Оновити моделі**.
- **On-device NLU (format 7).** Models land under Application Support `OpenLife/Models/command/<version>/`. Chat in **На пристрої** mode calls `NluEngine` (ONNX + tokenizer). Enable ONNX in Xcode: add SPM packages `onnxruntime-swift-package-manager` + `swift-transformers`, set `OPENLIFE_NLU_ORT=1` in Active Compilation Conditions.

ATS allows HTTP for `openlife.local` and `*.ts.net`, plus local networking. Prefer TLS later.

## Run

```bash
cd ios
xcodebuild -scheme OpenLife -destination 'platform=iOS Simulator,name=iPhone 16' test
```

`--ui-testing-connect` clears the session so UI tests see the first-install connect screen. `--ui-testing-offline` skips pairing so UI tests can open the chat with no home server. `--ui-testing-open-settings` and `--ui-testing-edit-channel` open those sheets for screenshots.
