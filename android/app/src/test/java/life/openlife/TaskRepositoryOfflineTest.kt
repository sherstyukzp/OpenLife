package life.openlife

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.Json
import life.openlife.data.local.MutationDao
import life.openlife.data.local.PendingMutationEntity
import life.openlife.data.local.TaskDao
import life.openlife.data.local.TaskEntity
import life.openlife.data.chat.ChatEntityKind
import life.openlife.data.chat.ChatIntent
import life.openlife.data.repo.TaskRepository
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class TaskRepositoryOfflineTest {
    @Test
    fun createTaskAppearsInLocalListWithoutNetwork() = runTest {
        val tasks = FakeTaskDao()
        val mutations = FakeMutationDao()
        val repo = TaskRepository(tasks, mutations, Json { encodeDefaults = true })
        repo.createTask("Купити молоко")
        val listed = repo.observeTasks().first()
        assertEquals(1, listed.size)
        assertEquals("Купити молоко", listed.single().title)
        assertTrue(listed.single().pending)
        assertEquals(1L, listed.single().version)
        assertEquals(0L, listed.single().baseVersion)
        assertEquals(1, mutations.listPending().size)
        assertEquals("task", mutations.listPending().single().entityType)
    }

    @Test
    fun chatIntentCreateTaskQueuesPendingMutation() = runTest {
        val tasks = FakeTaskDao()
        val mutations = FakeMutationDao()
        val repo = TaskRepository(tasks, mutations, Json { encodeDefaults = true })
        val action = ChatIntent.parse("Купити молоко")!!
        assertEquals(ChatEntityKind.Task, action.entity)
        repo.createTask(action.name)
        val listed = repo.listActive()
        assertEquals("Купити молоко", listed.single().title)
        assertTrue(listed.single().pending)
        assertEquals("task", mutations.listPending().single().entityType)
    }
}

private class FakeTaskDao : TaskDao {
    private val rows = MutableStateFlow<Map<String, TaskEntity>>(emptyMap())

    override fun observeActive(): Flow<List<TaskEntity>> =
        rows.map { it.values.filter { row -> !row.isArchived }.toList() }

    override suspend fun listActive(): List<TaskEntity> =
        rows.value.values.filter { !it.isArchived }

    override suspend fun get(clientId: String): TaskEntity? = rows.value[clientId]

    override suspend fun upsert(task: TaskEntity) {
        rows.value = rows.value + (task.clientId to task)
    }

    override suspend fun delete(clientId: String) {
        rows.value = rows.value - clientId
    }
}

private class FakeMutationDao : MutationDao {
    private val rows = MutableStateFlow<Map<String, PendingMutationEntity>>(emptyMap())

    override fun observeAll(): Flow<List<PendingMutationEntity>> =
        rows.map { it.values.toList() }

    override suspend fun listPending(): List<PendingMutationEntity> =
        rows.value.values.filter { it.status == "pending" }

    override fun observePendingClientIds(): Flow<List<String>> =
        rows.map { it.values.map { row -> row.clientId } }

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
