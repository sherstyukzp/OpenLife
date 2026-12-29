package life.openlife

import life.openlife.data.chat.ChatAction
import life.openlife.data.chat.ChatCatalog
import life.openlife.data.chat.ChatEntityKind
import life.openlife.data.chat.ChatIntent
import life.openlife.data.chat.ChatNamedItem
import life.openlife.data.chat.ChatVerb
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ChatIntentTest {
    @Test
    fun buyMilkCreatesTaskViaStub() {
        val result = ChatIntent.stub("Купити молоко", ChatCatalog.EMPTY)
        assertEquals(
            listOf(ChatAction.create(ChatEntityKind.Task, "Купити молоко")),
            result.actions,
        )
        assertTrue(result.usedStub)
        assertTrue(result.reply.contains("Створив задачу «Купити молоко»"))
        assertTrue(result.reply.contains("сервер OpenLife інференс не запускає"))
    }

    @Test
    fun taskPrefixCreatesTask() {
        assertEquals(
            ChatAction.create(ChatEntityKind.Task, "Помити авто"),
            ChatIntent.parse("задача: Помити авто"),
        )
    }

    @Test
    fun listAndComplete() {
        val catalog = ChatCatalog(
            listOf(
                ChatNamedItem(ChatEntityKind.Task, "1", "Купити молоко", mapOf("completed" to "false")),
                ChatNamedItem(ChatEntityKind.Task, "2", "Пошта", mapOf("completed" to "true")),
            ),
        )
        assertEquals(ChatAction(ChatEntityKind.Task, ChatVerb.List, ""), ChatIntent.parse("задачі"))
        val done = ChatIntent.stub("заверши задачу молоко", catalog)
        assertEquals(
            listOf(ChatAction(ChatEntityKind.Task, ChatVerb.Complete, "молоко")),
            done.actions,
        )
        assertTrue(done.reply.contains("Купити молоко"))
    }

    @Test
    fun goalAndTaskPhrases() {
        assertEquals(ChatEntityKind.Goal, ChatIntent.parse("ціль: chat-goal-1")?.entity)
        assertEquals("chat-goal-1", ChatIntent.parse("ціль: chat-goal-1")?.name)
        assertEquals(ChatEntityKind.Task, ChatIntent.parse("задача: chat-task-1")?.entity)
        assertEquals(ChatEntityKind.Project, ChatIntent.parse("створи проєкт Home")?.entity)
        assertEquals(ChatEntityKind.Habit, ChatIntent.parse("звичка: Біг")?.entity)
        assertEquals(ChatEntityKind.Note, ChatIntent.parse("нотатка: Ідея")?.entity)
        assertEquals(ChatEntityKind.Book, ChatIntent.parse("книга: Особиста")?.entity)
        assertEquals(ChatEntityKind.Account, ChatIntent.parse("рахунок: Картка")?.entity)
        assertEquals(ChatEntityKind.Category, ChatIntent.parse("категорія: Їжа")?.entity)
        assertEquals(ChatEntityKind.Budget, ChatIntent.parse("бюджет: Грудень")?.entity)
        assertEquals(ChatEntityKind.Transaction, ChatIntent.parse("витрата 100 кава")?.entity)
        assertEquals(ChatVerb.List, ChatIntent.parse("цілі")?.verb)
        assertEquals(ChatVerb.Delete, ChatIntent.parse("видали ціль chat-goal-1")?.verb)
        assertEquals(ChatVerb.Update, ChatIntent.parse("онови ціль chat-goal-1 на chat-goal-2")?.verb)
    }

    @Test
    fun twoLinesCreateGoalAndTask() {
        val actions = ChatIntent.parseAll("ціль: chat-goal-1\nзадача: chat-task-1")
        assertEquals(2, actions.size)
        assertEquals(ChatEntityKind.Goal, actions[0].entity)
        assertEquals("chat-goal-1", actions[0].name)
        assertEquals(ChatEntityKind.Task, actions[1].entity)
        assertEquals("chat-task-1", actions[1].name)
    }

    @Test
    fun providerJsonCreatesGoal() {
        val raw = """
            ```openlife
            {"reply":"Ок","actions":[{"op":"create_goal","name":"chat-goal-1"}]}
            ```
        """.trimIndent()
        val result = ChatIntent.mergeProviderReply(raw, "ціль", ChatCatalog.EMPTY)
        assertEquals(ChatEntityKind.Goal, result.actions.first().entity)
        assertEquals("chat-goal-1", result.actions.first().name)
        assertFalse(result.usedStub)
    }
}
