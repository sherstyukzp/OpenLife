package life.openlife

import life.openlife.ui.Dest
import life.openlife.ui.connect.AuthTab
import life.openlife.ui.connect.actionUk
import life.openlife.ui.connect.labelUk
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class DestNoHomeTest {
    @Test
    fun signedInDestinationsAreChatSettingsAndConnect() {
        assertEquals(listOf(Dest.Chat, Dest.Settings, Dest.Connect), Dest.entries.toList())
    }

    @Test
    fun authTabsAreLoginRegisterAndPair() {
        assertEquals(
            listOf("Вхід", "Реєстрація", "Пристрій"),
            AuthTab.entries.map { it.labelUk() },
        )
        assertEquals("Увійти", AuthTab.Login.actionUk())
        assertEquals("Зареєструватися", AuthTab.Register.actionUk())
        AuthTab.entries.forEach { tab ->
            assertFalse(tab.labelUk().contains("Дім"))
            assertFalse(tab.actionUk().contains("Дім"))
        }
    }
}
