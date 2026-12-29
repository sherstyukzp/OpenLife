package life.openlife.data.repo

import java.time.Instant
import java.util.UUID
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import life.openlife.data.chat.ChatUiMessage
import life.openlife.data.chat.parseChatRole
import life.openlife.data.local.ChatMessageDao
import life.openlife.data.local.ChatMessageEntity

class MessageRepository(
    private val dao: ChatMessageDao,
) {
    fun observe(channelId: String): Flow<List<ChatUiMessage>> =
        dao.observeInChannel(channelId).map { rows -> rows.map { it.toUi() } }

    suspend fun append(channelId: String, role: String, content: String): ChatUiMessage {
        val now = Instant.now().toString()
        val entity = ChatMessageEntity(
            clientId = UUID.randomUUID().toString(),
            channelId = channelId,
            role = role,
            content = content.trim(),
            createdAt = now,
        )
        dao.upsert(entity)
        return entity.toUi()
    }

    private fun ChatMessageEntity.toUi() = ChatUiMessage(
        clientId = clientId,
        channelId = channelId,
        role = parseChatRole(role),
        content = content,
        createdAt = createdAt,
    )
}
