# iOS

Native SwiftUI client for the OpenLife LAN backend. Source of truth on the phone is **local SQLite**; the home server is the canon after delta sync.

Open `ios/OpenLife.xcodeproj` in Xcode 16+ (iOS 17). Bundle id `com.ukropsoft.OpenLife`.

## What this client does

- **Duet-style drawer.** Top-left menu opens the sidebar. Default chat is **Усе**. Extra workspaces are channels grouped in folders; a channel can be edited or deleted (Усе cannot).
- **Chat composer.** Every channel, including **Усе**, has the same message field. There is no + on Усе — type in the composer.
- **First install.** With no session, the app opens **Підключення**: server address, **Реєстрація** (email, password, display name) and **Вхід**. First register needs no invite; later users enter **Код запрошення** (`invite_code` on `POST /v1/auth/register`).
- **Pairing.** Log in, or complete a pairing code on `/v1/auth/pair/complete`. JWT and `device_id` live in Keychain.
- **Sync.** One engine for LAN (`http://openlife.local:8787`) and Tailscale MagicDNS. Push the mutation queue, then pull. Unreachable host → queue stays, UI stays usable.
- **LLM picker** (TacticMap contract, not TacticMap hosted SaaS): **on-device** (default) / **LAN sidecar** / **own provider**. Explicit choice, no autofailover. MCP is not a picker item. Own-provider keys stay in Keychain and are not synced.

ATS allows HTTP for `openlife.local` and `*.ts.net`, plus local networking. Prefer TLS later.

## Run

```bash
cd ios
xcodebuild -scheme OpenLife -destination 'platform=iOS Simulator,name=iPhone 16' test
```

`--ui-testing-connect` clears the session so UI tests see the first-install connect screen. `--ui-testing-offline` skips pairing so UI tests can open the chat with no home server. `--ui-testing-open-settings` and `--ui-testing-edit-channel` open those sheets for screenshots.
