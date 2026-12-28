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
    fun firstAdminOmitsInviteCode() {
        val body = EmailPasswordBody(
            email = "admin@home.local",
            password = "secret1",
            displayName = "Ярослав",
            inviteCode = null,
        )
        val encoded = json.encodeToString(body)
        assertFalse(encoded.contains("invite_code"))
    }

    @Test
    fun extraUserSendsInviteCode() {
        val body = EmailPasswordBody(
            email = "member@home.local",
            password = "secret1",
            inviteCode = "J5N9XDUY",
        )
        val encoded = json.encodeToString(body)
        assertTrue(encoded.contains("\"invite_code\":\"J5N9XDUY\""))
    }
}
