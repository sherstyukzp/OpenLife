package life.openlife

import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import life.openlife.data.chat.ChatEngine
import life.openlife.data.chat.ChatProvider
import life.openlife.data.remote.EmailPasswordBody
import life.openlife.data.remote.OpenLifeClient
import life.openlife.data.remote.PushRecord
import life.openlife.data.remote.PushRequest
import life.openlife.data.repo.EntityRepository
import life.openlife.data.repo.TaskRepository
import life.openlife.data.session.LlmSettings
import okhttp3.OkHttpClient
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import java.util.UUID
import java.util.concurrent.TimeUnit

class ChatCrudLiveTest {
    @Test
    fun chatMessagesCreateGoalAndTaskOnServer() = runTest {
        val host = System.getenv("OPENLIFE_URL")?.trim()?.trimEnd('/')
        assumeTrue("OPENLIFE_URL not set", !host.isNullOrBlank())

        val json = Json {
            ignoreUnknownKeys = true
            encodeDefaults = true
            explicitNulls = false
        }
        val http = OkHttpClient.Builder()
            .connectTimeout(5, TimeUnit.SECONDS)
            .readTimeout(20, TimeUnit.SECONDS)
            .build()
        val client = OpenLifeClient(json, http)
        val token = client.register(
            host!!,
            EmailPasswordBody(
                email = "chat-crud-${UUID.randomUUID()}@home.local",
                password = "secret1",
                displayName = "Chat CRUD",
            ),
        ).accessToken

        val mutations = MemMutationDao()
        val tasks = TaskRepository(MemTaskDao(), mutations, json)
        val repo = EntityRepository(MemLifeDao(), mutations, tasks, json)
        val engine = ChatEngine(ChatProvider(http, json), client)
        val settings = LlmSettings()

        engine.complete(
            userText = "ціль: chat-goal-1",
            history = emptyList(),
            catalog = repo.catalog(),
            settings = settings,
            host = host,
            token = token,
            apply = { repo.apply(it) },
        )
        engine.complete(
            userText = "задача: chat-task-1",
            history = emptyList(),
            catalog = repo.catalog(),
            settings = settings,
            host = host,
            token = token,
            apply = { repo.apply(it) },
        )

        val pending = mutations.listPending()
        assertTrue(pending.any { it.entityType == "goal" })
        assertTrue(pending.any { it.entityType == "task" })
        val deviceId = UUID.randomUUID().toString()
        val records = pending.map { row ->
            val payload = json.parseToJsonElement(row.payloadJson)
            PushRecord(
                entityType = row.entityType,
                clientId = row.clientId,
                updatedAt = row.createdAt,
                isArchived = row.isArchived,
                version = row.version,
                baseVersion = row.baseVersion,
                deviceId = deviceId,
                mutationId = row.mutationId,
                payload = payload as? JsonObject ?: JsonObject(emptyMap()),
            )
        }
        client.push(
            host,
            token,
            PushRequest(deviceId = deviceId, mutationId = UUID.randomUUID().toString(), records = records),
        )

        val goals = client.getText(host, "/v1/goals", token)
        val tasksJson = client.getText(host, "/v1/tasks", token)
        assertTrue("goals missing chat-goal-1: $goals", goals.contains("chat-goal-1"))
        assertTrue("tasks missing chat-task-1: $tasksJson", tasksJson.contains("chat-task-1"))
        println("GET /v1/goals $goals")
        println("GET /v1/tasks $tasksJson")
    }
}
