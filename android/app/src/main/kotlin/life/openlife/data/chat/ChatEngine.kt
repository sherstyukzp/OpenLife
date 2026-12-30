package life.openlife.data.chat

import life.openlife.data.remote.LlmKeyResponse
import life.openlife.data.remote.OpenLifeClient
import life.openlife.data.session.LlmMode
import life.openlife.data.session.LlmSettings
import life.openlife.data.session.OwnProviderKind
import life.openlife.data.session.parseOwnProviderKind
import life.openlife.data.nlu.NluEngine
import life.openlife.data.nlu.NluToChat

class ChatEngine(
    private val provider: ChatProvider,
    private val client: OpenLifeClient,
    private val nlu: NluEngine? = null,
) {
    suspend fun complete(
        userText: String,
        history: List<ChatUiMessage>,
        catalog: ChatCatalog,
        settings: LlmSettings,
        host: String?,
        token: String?,
        apply: (suspend (ChatAction) -> Unit)? = null,
    ): ChatTurnResult {
        val stub = ChatIntent.stub(userText, catalog)
        val result = if (settings.mode == LlmMode.OnDevice) {
            val predicted = nlu?.predict(userText)
            if (predicted != null) {
                NluToChat.turn(userText, predicted, catalog)
            } else {
                stub
            }
        } else {
            val key = resolveKey(settings, host, token)
            if (key == null) {
                stub
            } else {
                runCatching {
                    val messages = buildList {
                        add("system" to ChatProvider.SYSTEM_PROMPT)
                        val prior = history.takeLast(20).toMutableList()
                        if (prior.lastOrNull()?.role == ChatRole.User && prior.lastOrNull()?.content == userText) {
                            prior.removeAt(prior.lastIndex)
                        }
                        prior.forEach { add(it.role.apiRole() to it.content) }
                        add("user" to userText)
                    }
                    val raw = provider.complete(
                        kind = key.kind,
                        baseUrl = key.baseUrl,
                        apiKey = key.apiKey,
                        model = key.model,
                        messages = messages,
                    )
                    ChatIntent.mergeProviderReply(raw, userText, catalog)
                }.getOrElse { stub }
            }
        }
        if (apply != null) {
            result.actions.forEach { apply(it) }
        }
        return result
    }

    private suspend fun resolveKey(
        settings: LlmSettings,
        host: String?,
        token: String?,
    ): ResolvedKey? {
        if (settings.apiKey.isNotBlank()) {
            return ResolvedKey(
                kind = settings.ownKind,
                baseUrl = settings.baseUrl,
                model = "",
                apiKey = settings.apiKey,
            )
        }
        if (host.isNullOrBlank() || token.isNullOrBlank()) return null
        val remote: LlmKeyResponse = runCatching { client.getLlmKey(host, token) }.getOrNull()
            ?: return null
        val apiKey = remote.apiKey?.takeIf { it.isNotBlank() } ?: return null
        if (remote.hasKey != true) return null
        return ResolvedKey(
            kind = parseOwnProviderKind(remote.kind),
            baseUrl = remote.baseUrl.orEmpty().ifBlank { settings.baseUrl },
            model = remote.model.orEmpty(),
            apiKey = apiKey,
        )
    }

    private data class ResolvedKey(
        val kind: OwnProviderKind,
        val baseUrl: String,
        val model: String,
        val apiKey: String,
    )
}

data class ChatUiMessage(
    val clientId: String,
    val channelId: String,
    val role: ChatRole,
    val content: String,
    val createdAt: String,
)

fun ChatRole.apiRole(): String = when (this) {
    ChatRole.User -> "user"
    ChatRole.Assistant -> "assistant"
}

fun parseChatRole(raw: String): ChatRole =
    if (raw.equals("assistant", ignoreCase = true) || raw.equals("ai", ignoreCase = true)) {
        ChatRole.Assistant
    } else {
        ChatRole.User
    }
