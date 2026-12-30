package life.openlife

import app.cash.paparazzi.DeviceConfig
import app.cash.paparazzi.Paparazzi
import life.openlife.data.session.LlmSettings
import life.openlife.ui.settings.SettingsScreen
import life.openlife.ui.settings.SettingsUiState
import life.openlife.ui.theme.OpenLifeTheme
import org.junit.Rule
import org.junit.Test

class SettingsAuthScreenshotTest {
    @get:Rule
    val paparazzi = Paparazzi(
        deviceConfig = DeviceConfig.PIXEL_6,
        theme = "android:Theme.Material.Light.NoActionBar",
        showSystemUi = true,
    )

    @Test
    fun offlineSettingsShowsSignInEntry() {
        paparazzi.snapshot("settings-offline-auth-entry") {
            OpenLifeTheme {
                SettingsScreen(
                    state = SettingsUiState(
                        lanUrl = "http://10.0.2.2:8787",
                        llm = LlmSettings(),
                    ),
                    signedIn = false,
                    onMode = {},
                    onKind = {},
                    onApiKey = {},
                    onBaseUrl = {},
                    onLanUrl = {},
                    onTailscaleUrl = {},
                    onSignOut = {},
                    onOpenConnect = {},
                )
            }
        }
    }
}