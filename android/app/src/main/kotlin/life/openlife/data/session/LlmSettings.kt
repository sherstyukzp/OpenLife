package life.openlife.data.session

enum class LlmMode {
    OnDevice,
    LanSidecar,
    OwnProvider,
}

enum class OwnProviderKind {
    OpenRouter,
    OpenAi,
    Anthropic,
    CompatibleUrl,
}

data class LlmSettings(
    val mode: LlmMode = LlmMode.OnDevice,
    val ownKind: OwnProviderKind = OwnProviderKind.OpenRouter,
    val apiKey: String = "",
    val baseUrl: String = "",
)

fun LlmMode.labelUk(): String = when (this) {
    LlmMode.OnDevice -> "На пристрої"
    LlmMode.LanSidecar -> "LAN sidecar"
    LlmMode.OwnProvider -> "Власний провайдер"
}

fun OwnProviderKind.labelUk(): String = when (this) {
    OwnProviderKind.OpenRouter -> "OpenRouter"
    OwnProviderKind.OpenAi -> "OpenAI"
    OwnProviderKind.Anthropic -> "Anthropic"
    OwnProviderKind.CompatibleUrl -> "OpenAI-compatible URL"
}

fun parseLlmMode(raw: String?): LlmMode = when (raw) {
    "lan" -> LlmMode.LanSidecar
    "own" -> LlmMode.OwnProvider
    else -> LlmMode.OnDevice
}

fun LlmMode.storageKey(): String = when (this) {
    LlmMode.OnDevice -> "on_device"
    LlmMode.LanSidecar -> "lan"
    LlmMode.OwnProvider -> "own"
}

fun parseOwnProviderKind(raw: String?): OwnProviderKind = when (raw) {
    "openai" -> OwnProviderKind.OpenAi
    "anthropic" -> OwnProviderKind.Anthropic
    "compatible" -> OwnProviderKind.CompatibleUrl
    else -> OwnProviderKind.OpenRouter
}

fun OwnProviderKind.storageKey(): String = when (this) {
    OwnProviderKind.OpenRouter -> "openrouter"
    OwnProviderKind.OpenAi -> "openai"
    OwnProviderKind.Anthropic -> "anthropic"
    OwnProviderKind.CompatibleUrl -> "compatible"
}
