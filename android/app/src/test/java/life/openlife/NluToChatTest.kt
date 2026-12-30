package life.openlife

import life.openlife.data.chat.ChatCatalog
import life.openlife.data.chat.ChatEntityKind
import life.openlife.data.nlu.NluResult
import life.openlife.data.nlu.NluToChat
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Test

class NluToChatTest {
    @Test
    fun goalCreateMapsToChatAction() {
        val nlu = NluResult(
            intent = "goal_create",
            confidence = 0.91f,
            slots = JsonObject(mapOf("NAME" to JsonPrimitive("пробіжка"))),
        )
        val turn = NluToChat.turn("створи ціль пробіжка", nlu, ChatCatalog.EMPTY)
        assertEquals(false, turn.usedStub)
        assertEquals(ChatEntityKind.Goal, turn.actions.single().entity)
        assertEquals("пробіжка", turn.actions.single().name)
    }
}