package life.openlife

import life.openlife.data.chat.ChatCatalog
import life.openlife.data.chat.ChatEntityKind
import life.openlife.data.chat.ChatVerb
import life.openlife.data.nlu.NluResult
import life.openlife.data.nlu.NluToChat
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class NluToChatTest {
    private fun nlu(intent: String, slots: Map<String, String> = emptyMap()): NluResult =
        NluResult(
            intent = intent,
            confidence = 0.9f,
            slots = JsonObject(slots.mapValues { JsonPrimitive(it.value) }),
        )

    private fun actions(intent: String, slots: Map<String, String> = emptyMap()) =
        NluToChat.mapToActions(nlu(intent, slots))

    @Test
    fun goalCreateMapsToChatAction() {
        val predicted = nlu("goal_create", mapOf("NAME" to "пробіжка"))
        val turn = NluToChat.turn("створи ціль пробіжка", predicted, ChatCatalog.EMPTY)
        assertEquals(false, turn.usedStub)
        assertEquals(ChatEntityKind.Goal, turn.actions.single().entity)
        assertEquals("пробіжка", turn.actions.single().name)
    }

    @Test
    fun openLifePackCrudMapsToChatActions() {
        val cases = listOf(
            Triple("goal_create", ChatEntityKind.Goal, ChatVerb.Create),
            Triple("goal_list", ChatEntityKind.Goal, ChatVerb.List),
            Triple("goal_update", ChatEntityKind.Goal, ChatVerb.Update),
            Triple("goal_delete", ChatEntityKind.Goal, ChatVerb.Delete),
            Triple("project_create", ChatEntityKind.Project, ChatVerb.Create),
            Triple("project_list", ChatEntityKind.Project, ChatVerb.List),
            Triple("habit_create", ChatEntityKind.Habit, ChatVerb.Create),
            Triple("habit_complete", ChatEntityKind.Habit, ChatVerb.Complete),
            Triple("habit_log", ChatEntityKind.Habit, ChatVerb.Complete),
            Triple("task_create", ChatEntityKind.Task, ChatVerb.Create),
            Triple("task_complete", ChatEntityKind.Task, ChatVerb.Complete),
            Triple("note_create", ChatEntityKind.Note, ChatVerb.Create),
            Triple("book_create", ChatEntityKind.Book, ChatVerb.Create),
            Triple("account_create", ChatEntityKind.Account, ChatVerb.Create),
            Triple("category_create", ChatEntityKind.Category, ChatVerb.Create),
            Triple("transaction_create", ChatEntityKind.Transaction, ChatVerb.Create),
            Triple("budget_create", ChatEntityKind.Budget, ChatVerb.Create),
            Triple("budget_list", ChatEntityKind.Budget, ChatVerb.List),
        )
        for ((intent, entity, verb) in cases) {
            val mapped = actions(intent, mapOf("NAME" to "x", "QUERY" to "x", "NEW_NAME" to "y"))
            assertEquals(intent, 1, mapped.size)
            assertEquals(intent, entity, mapped.first().entity)
            assertEquals(intent, verb, mapped.first().verb)
        }
    }

    @Test
    fun incomeAndExpenseBecomeTransactions() {
        val income = actions("income_create", mapOf("NOTE" to "зарплата", "AMOUNT" to "100"))
        assertEquals(ChatEntityKind.Transaction, income.first().entity)
        assertEquals(ChatVerb.Create, income.first().verb)
        assertEquals("зарплата", income.first().name)
        assertEquals("income", income.first().fields["type"])
        assertEquals("100", income.first().fields["amount"])

        val expense = actions("expense_create", mapOf("NOTE" to "кава", "AMOUNT" to "40"))
        assertEquals("expense", expense.first().fields["type"])
        assertEquals("40", expense.first().fields["amount"])
    }

    @Test
    fun tagsPeopleFolderChannelHaveNoAndroidBackend() {
        assertTrue(actions("tag_create", mapOf("NAME" to "робота")).isEmpty())
        assertTrue(actions("person_create", mapOf("NAME" to "Іван")).isEmpty())
        assertTrue(actions("folder_create", mapOf("NAME" to "робота")).isEmpty())
        assertTrue(actions("channel_create", mapOf("NAME" to "чат")).isEmpty())
    }

    @Test
    fun confirmAndOtherAreNoop() {
        assertTrue(actions("confirm_yes").isEmpty())
        assertTrue(actions("confirm_no").isEmpty())
        assertTrue(actions("cancel").isEmpty())
        assertTrue(actions("other", mapOf("NAME" to "привіт")).isEmpty())
    }
}
