# iOS

Native SwiftUI client for the OpenLife LAN backend. Source of truth on the phone is **local SQLite**; the home server is the canon after delta sync.

Open `ios/OpenLife.xcodeproj` in Xcode 16+ (iOS 17). Bundle id `com.ukropsoft.OpenLife`.

## What this client does

- **Duet-style drawer.** Top-left menu opens the sidebar. Default chat is **Усе**. Extra workspaces are channels (they look like projects) grouped in folders.
- **Offline-first tasks.** Creating a task writes `tasks` + `pending_mutations` immediately. The UI does not wait for the network.
- **Pairing.** Register the first admin, log in, or complete a pairing code on `/v1/auth/pair/complete`. JWT and `device_id` live in Keychain.
- **Sync.** One engine for LAN (`http://openlife.local:8787`) and Tailscale MagicDNS. Push the mutation queue, then pull. Unreachable host → queue stays, UI stays usable.
- **LLM picker** (TacticMap contract, not TacticMap hosted SaaS): **on-device** (default) / **LAN sidecar** / **own provider**. Explicit choice, no autofailover. MCP is not a picker item. Own-provider keys stay in Keychain and are not synced.

ATS allows HTTP for `openlife.local` and `*.ts.net`, plus local networking. Prefer TLS later.

## Run

```bash
cd ios
xcodebuild -scheme OpenLife -destination 'platform=iOS Simulator,name=iPhone 16' test
```

`--ui-testing-offline` skips pairing so UI tests can create a task with no home server.
