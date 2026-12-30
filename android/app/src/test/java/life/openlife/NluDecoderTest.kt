package life.openlife

import life.openlife.data.nlu.slotsFromTags
import life.openlife.data.nlu.softmaxArgmax
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class NluDecoderTest {
    @Test
    fun softmaxPicksHighest() {
        val (idx, conf) = softmaxArgmax(floatArrayOf(0.1f, 2f, 0.2f))
        assertEquals(1, idx)
        assertTrue(conf > 0.9f)
    }

    @Test
    fun bioNameSlot() {
        val slots = slotsFromTags(
            "goal: run",
            listOf(0 to 4, 5 to 9),
            listOf("O", "B-NAME"),
        )
        assertEquals("run", slots["NAME"].toString().trim('"'))
    }
}