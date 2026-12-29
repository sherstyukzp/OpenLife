package life.openlife

import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import life.openlife.data.remote.EmailPasswordBody
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class InviteRegisterBodyTest {
    private val json = Json {
        encodeDefaults = true
        explicitNulls = false
    }

    @Test
    fun registerBodyHasNameEmailPasswordAndOmitsInviteCode() {
        val body = EmailPasswordBody(
            email = "user@home.local",
            password = "secret1",
            displayName = "Ярослав",
        )
        val encoded = json.encodeToString(body)
        assertFalse(encoded.contains("invite_code"))
        assertTrue(encoded.contains("\"email\":\"user@home.local\""))
        assertTrue(encoded.contains("\"display_name\":\"Ярослав\""))
        assertTrue(encoded.contains("\"password\":\"secret1\""))
    }
}
