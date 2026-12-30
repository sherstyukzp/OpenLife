package life.openlife

import kotlinx.serialization.json.Json
import life.openlife.data.nlu.CommandPackLocator
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Test
import java.io.File

class CommandPackLocatorTest {
    private val json = Json { ignoreUnknownKeys = true }

    @Test
    fun loadsFormat7Pack() {
        val tmp = File.createTempFile("openlife-models", "").apply { delete(); mkdirs() }
        val ver = File(tmp, "command/light_test").apply { mkdirs() }
        File(ver, CommandPackLocator.MODEL_FILE).writeBytes(byteArrayOf(1))
        File(ver, CommandPackLocator.LABELS_FILE).writeText(
            """{"intents":["goal_create"],"tags":["O","B-NAME"],"terms":[]}""",
        )
        File(ver, CommandPackLocator.LINEAGE_FILE).writeText("""{"format":7,"app":"openlife"}""")
        val pack = CommandPackLocator.findLatest(tmp, json)
        assertNotNull(pack)
        assertEquals(7, pack!!.format)
        assertEquals("goal_create", pack.labels.intents.first())
        tmp.deleteRecursively()
    }
}