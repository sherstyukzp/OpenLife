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
import life.openlife.data.local.ChannelMessageDao
import life.openlife.data.local.ChannelMessageEntity
import life.openlife.data.local.MutationDao
import life.openlife.data.local.PendingMutationEntity

enum class ChatRole {
    User,
    Assistant,
}

fun parseChatRole(raw: String?): ChatRole =
    if (raw.equals("assistant", ignoreCase = true) || raw.equals("ai", ignoreCase = true)) {
        ChatRole.Assistant
    } else {
        ChatRole.User
    }

fun ChatRole.wireName(): String = when (this) {
    ChatRole.User -> "user"
    ChatRole.Assistant -> "assistant"
}

data class ChannelMessage(
    val clientId: String,
    val channelClientId: String,
    val role: ChatRole,
    val body: String,
    val pending: Boolean,
    val createdAt: String,
)

class MessageRepository(
    private val messageDao: ChannelMessageDao,
    private val mutationDao: MutationDao,
) {
    fun observe(channelId: String): Flow<List<ChannelMessage>> = combine(
        messageDao.observeInChannel(channelId),
        mutationDao.observePendingClientIds(),
    ) { rows, pendingIds ->
        val pending = pendingIds.toSet()
        rows.map { row ->
            ChannelMessage(
                clientId = row.clientId,
                channelClientId = row.channelClientId,
                role = parseChatRole(row.role),
                body = row.body,
                pending = row.clientId in pending,
                createdAt = row.createdAt,
            )
        }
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
            role = role.wireName(),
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
        val role = parseChatRole(payload["role"]?.jsonPrimitive?.contentOrNull).wireName()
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
