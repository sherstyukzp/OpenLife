package life.openlife

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import life.openlife.data.local.ChannelMessageDao
import life.openlife.data.local.ChannelMessageEntity
import life.openlife.data.local.MutationDao
import life.openlife.data.local.PendingMutationEntity
import life.openlife.data.chat.ChatRole
import life.openlife.data.repo.DEFAULT_CHANNEL_ID
import life.openlife.data.repo.MessageRepository
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class MessageRepositoryTest {
    @Test
    fun messageStaysOnItsChannelOnly() = runTest {
        val messages = FakeChannelMessageDao()
        val mutations = FakeMessageMutationDao()
        val repo = MessageRepository(messages, mutations)

        repo.create("channel-a", "only-in-A")
        repo.create("channel-a", "reply-in-A", ChatRole.Assistant)

        val inA = repo.observe("channel-a").first()
        assertEquals(listOf("only-in-A", "reply-in-A"), inA.map { it.content })
        assertEquals(listOf(ChatRole.User, ChatRole.Assistant), inA.map { it.role })
        assertTrue(repo.observe("channel-b").first().isEmpty())
        assertTrue(repo.observe(DEFAULT_CHANNEL_ID).first().isEmpty())

        val pending = mutations.listPending()
        assertEquals(2, pending.size)
        assertTrue(pending.all { it.entityType == "channel_message" })
        assertTrue(pending.any { it.payloadJson.contains("only-in-A") })
        assertTrue(pending.any { it.payloadJson.contains("assistant") })
    }

    @Test
    fun pulledMessageKeepsChannelMapping() = runTest {
        val messages = FakeChannelMessageDao()
        val repo = MessageRepository(messages, FakeMessageMutationDao())
        repo.create("channel-a", "only-in-A")
        repo.applyPulled(
            clientId = "pulled-b",
            payload = JsonObject(
                mapOf(
                    "body" to JsonPrimitive("only-in-B"),
                    "channel_client_id" to JsonPrimitive("channel-b"),
                ),
            ),
            version = 2,
            archived = false,
        )

        assertEquals(listOf("only-in-A"), repo.observe("channel-a").first().map { it.content })
        assertEquals(listOf("only-in-B"), repo.observe("channel-b").first().map { it.content })
        assertTrue(repo.observe(DEFAULT_CHANNEL_ID).first().isEmpty())
    }
}

private class FakeChannelMessageDao : ChannelMessageDao {
    private val rows = MutableStateFlow<Map<String, ChannelMessageEntity>>(emptyMap())

    override fun observeInChannel(channelId: String): Flow<List<ChannelMessageEntity>> =
        rows.map { map ->
            map.values.filter { it.channelClientId == channelId }.sortedBy { it.createdAt }
        }

    override suspend fun get(clientId: String): ChannelMessageEntity? = rows.value[clientId]

    override suspend fun upsert(message: ChannelMessageEntity) {
        rows.value = rows.value + (message.clientId to message)
    }

    override suspend fun delete(clientId: String) {
        rows.value = rows.value - clientId
    }

    override suspend fun deleteForChannel(channelId: String) {
        rows.value = rows.value.filterValues { it.channelClientId != channelId }
    }
}

private class FakeMessageMutationDao : MutationDao {
    private val rows = MutableStateFlow<Map<String, PendingMutationEntity>>(emptyMap())

    override fun observeAll(): Flow<List<PendingMutationEntity>> =
        rows.map { it.values.sortedBy { row -> row.createdAt } }

    override suspend fun listPending(): List<PendingMutationEntity> =
        rows.value.values.filter { it.status == "pending" }.sortedBy { it.createdAt }

    override fun observePendingClientIds(): Flow<List<String>> =
        rows.map { map -> map.values.map { it.clientId } }

    override suspend fun upsert(mutation: PendingMutationEntity) {
        rows.value = rows.value + (mutation.mutationId to mutation)
    }

    override suspend fun delete(id: String) {
        rows.value = rows.value - id
    }

    override suspend fun setStatus(id: String, status: String) {
        val current = rows.value[id] ?: return
        rows.value = rows.value + (id to current.copy(status = status))
    }
}
