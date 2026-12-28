package life.openlife

import life.openlife.data.session.LlmMode
import life.openlife.data.session.OwnProviderKind
import life.openlife.data.session.parseLlmMode
import life.openlife.data.session.parseOwnProviderKind
import life.openlife.data.session.storageKey
import org.junit.Assert.assertEquals
import org.junit.Test

class LlmModeTest {
    @Test
    fun defaultIsOnDevice() {
        assertEquals(LlmMode.OnDevice, parseLlmMode(null))
        assertEquals("on_device", LlmMode.OnDevice.storageKey())
        assertEquals(LlmMode.LanSidecar, parseLlmMode("lan"))
        assertEquals(LlmMode.OwnProvider, parseLlmMode("own"))
    }

    @Test
    fun ownProviderKindsRoundTrip() {
        OwnProviderKind.entries.forEach { kind ->
            assertEquals(kind, parseOwnProviderKind(kind.storageKey()))
        }
    }
}
