package life.openlife

import life.openlife.data.chat.ChatAction
import life.openlife.data.chat.ChatIntent
import life.openlife.data.chat.ChatTaskRef
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ChatIntentTest {
    @Test
    fun buyMilkCreatesTaskViaStub() {
        val result = ChatIntent.stub("Купити молоко", emptyList())
        assertEquals(listOf(ChatAction.CreateTask("Купити молоко")), result.actions)
        assertTrue(result.usedStub)
        assertTrue(result.reply.contains("Створив задачу «Купити молоко»"))
        assertTrue(result.reply.contains("сервер OpenLife інференс не запускає"))
    }

    @Test
    fun taskPrefixCreatesTask() {
        assertEquals(ChatAction.CreateTask("Помити авто"), ChatIntent.parse("задача: Помити авто"))
    }

    @Test
    fun listAndComplete() {
        val tasks = listOf(
            ChatTaskRef("1", "Купити молоко", false),
            ChatTaskRef("2", "Пошта", true),
        )
        assertEquals(ChatAction.ListTasks, ChatIntent.parse("задачі"))
        val done = ChatIntent.stub("заверши задачу молоко", tasks)
        assertEquals(listOf(ChatAction.CompleteTask("молоко")), done.actions)
        assertTrue(done.reply.contains("Купити молоко"))
    }
}
