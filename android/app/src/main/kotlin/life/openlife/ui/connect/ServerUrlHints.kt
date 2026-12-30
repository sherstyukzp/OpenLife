package life.openlife.ui.connect

object ServerUrlHints {
    const val EMULATOR_LAN = "http://10.0.2.2:8787"
    const val LAN_PLACEHOLDER = "http://192.168.1.10:8787"
    const val MDNS_EXAMPLE = "http://openlife.local:8787"
    const val TAILSCALE_PLACEHOLDER = "http://openlife.tailnet.ts.net:8787"

    val lanSupportingText: String =
        "Адреса OpenLife на Mac у вашій Wi‑Fi: IP (напр. 192.168.1.10:8787). " +
            "Якщо mDNS працює — $MDNS_EXAMPLE. На емуляторі Android — $EMULATOR_LAN."
}