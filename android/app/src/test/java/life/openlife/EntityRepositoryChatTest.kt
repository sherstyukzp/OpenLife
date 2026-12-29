package life.openlife

import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.Json
import life.openlife.data.chat.ChatIntent
import life.openlife.data.repo.EntityRepository
import life.openlife.data.repo.TaskRepository
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class EntityRepositoryChatTest {
    @Test
    fun chatCreatesGoalAndTaskPendingMutations() = runTest {
        val json = Json { encodeDefaults = true }
        val mutations = MemMutationDao()
        val tasks = TaskRepository(MemTaskDao(), mutations, json)
        val repo = EntityRepository(MemLifeDao(), mutations, tasks, json)

        val goal = ChatIntent.parse("ціль: chat-goal-1")!!
        repo.apply(goal)
        val task = ChatIntent.parse("задача: chat-task-1")!!
        repo.apply(task)

        val catalog = repo.catalog()
        assertEquals("chat-goal-1", catalog.of(life.openlife.data.chat.ChatEntityKind.Goal).single().name)
        assertEquals("chat-task-1", catalog.of(life.openlife.data.chat.ChatEntityKind.Task).single().name)
        val types = mutations.listPending().map { it.entityType }.toSet()
        assertTrue(types.contains("goal"))
        assertTrue(types.contains("task"))
    }
}
