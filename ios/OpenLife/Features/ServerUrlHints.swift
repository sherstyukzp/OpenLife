import Foundation

enum ServerUrlHints {
    static let emulatorLan = "http://127.0.0.1:8787"
    static let lanPlaceholder = "http://192.168.1.10:8787"
    static let mdnsExample = "http://openlife.local:8787"
    static let tailscalePlaceholder = "http://openlife.tailnet.ts.net:8787"

    static let lanSupportingText =
        "Адреса OpenLife на Mac у вашій Wi‑Fi: IP (напр. 192.168.1.10:8787). " +
        "Якщо mDNS працює — \(mdnsExample). У симуляторі — \(emulatorLan)."
}