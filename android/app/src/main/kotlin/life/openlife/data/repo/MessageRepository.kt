package life.openlife.data.repo

import java.time.Instant
import java.util.UUID
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive
import life.openlife.data.chat.ChatRole
import life.openlife.data.chat.ChatUiMessage
import life.openlife.data.chat.apiRole
import life.openlife.data.chat.parseChatRole
import life.openlife.data.local.ChannelMessageDao
import life.openlife.data.local.ChannelMessageEntity
import life.openlife.data.local.MutationDao
import life.openlife.data.local.PendingMutationEntity

class MessageRepository(
    private val messageDao: ChannelMessageDao,
    private val mutationDao: MutationDao,
) {
    fun observe(channelId: String): Flow<List<ChatUiMessage>> = combine(
        messageDao.observeInChannel(channelId),
        mutationDao.observePendingClientIds(),
    ) { rows, _ ->
        rows.map { row ->
            ChatUiMessage(
                clientId = row.clientId,
                channelId = row.channelClientId,
                role = parseChatRole(row.role),
                content = row.body,
                createdAt = row.createdAt,
            )
        }
    }

    suspend fun append(channelId: String, role: String, content: String): ChatUiMessage {
        val entity = create(channelId, content, parseChatRole(role))
        return ChatUiMessage(
            clientId = entity.clientId,
            channelId = entity.channelClientId,
            role = parseChatRole(entity.role),
            content = entity.body,
            createdAt = entity.createdAt,
        )
    }

    suspend fun create(
        channelClientId: String,
        body: String,
        role: ChatRole = ChatRole.User,
    ): ChannelMessageEntity {
        val trimmed = body.trim()
        require(trimmed.isNotEmpty()) { "empty message" }
        val now = Instant.now().toString()
        val clientId = UUID.randomUUID().toString()
        val mutationId = UUID.randomUUID().toString()
        val entity = ChannelMessageEntity(
            clientId = clientId,
            channelClientId = channelClientId,
            role = role.apiRole(),
            body = trimmed,
            version = 1,
            baseVersion = 0,
            createdAt = now,
            updatedAt = now,
        )
        messageDao.upsert(entity)
        mutationDao.upsert(
            PendingMutationEntity(
                mutationId = mutationId,
                entityType = "channel_message",
                clientId = clientId,
                payloadJson = payload(entity).toString(),
                version = 1,
                baseVersion = 0,
                isArchived = false,
                createdAt = now,
                status = "pending",
            ),
        )
        return entity
    }

    suspend fun deleteForChannel(channelId: String) {
        messageDao.deleteForChannel(channelId)
    }

    suspend fun markAccepted(mutationId: String, clientId: String, serverVersion: Long) {
        val row = messageDao.get(clientId)
        if (row != null) {
            messageDao.upsert(
                row.copy(
                    version = serverVersion,
                    baseVersion = serverVersion,
                ),
            )
        }
        mutationDao.delete(mutationId)
    }

    suspend fun markConflicted(mutationId: String) {
        mutationDao.setStatus(mutationId, "conflicted")
    }

    suspend fun applyPulled(
        clientId: String,
        payload: JsonObject,
        version: Long,
        archived: Boolean,
    ) {
        if (archived) {
            messageDao.delete(clientId)
            return
        }
        val body = payload["body"]?.jsonPrimitive?.contentOrNull?.trim().orEmpty()
        val channelId = payload["channel_client_id"]?.jsonPrimitive?.contentOrNull?.trim().orEmpty()
        if (body.isEmpty() || channelId.isEmpty()) return
        val role = parseChatRole(payload["role"]?.jsonPrimitive?.contentOrNull ?: "user").apiRole()
        val now = Instant.now().toString()
        val existing = messageDao.get(clientId)
        messageDao.upsert(
            ChannelMessageEntity(
                clientId = clientId,
                channelClientId = channelId,
                role = role,
                body = body,
                version = version,
                baseVersion = version,
                createdAt = payload["created_at"]?.jsonPrimitive?.contentOrNull
                    ?: existing?.createdAt
                    ?: now,
                updatedAt = payload["updated_at"]?.jsonPrimitive?.contentOrNull ?: now,
            ),
        )
    }

    fun payload(entity: ChannelMessageEntity): JsonObject = buildJsonObject {
        put("body", JsonPrimitive(entity.body))
        put("channel_client_id", JsonPrimitive(entity.channelClientId))
        put("role", JsonPrimitive(entity.role))
    }
}
