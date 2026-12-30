package life.openlife

import app.cash.paparazzi.DeviceConfig
import app.cash.paparazzi.Paparazzi
import life.openlife.ui.connect.AuthTab
import life.openlife.ui.connect.ConnectScreen
import life.openlife.ui.connect.ConnectUiState
import life.openlife.ui.theme.OpenLifeTheme
import org.junit.Rule
import org.junit.Test

class FirstRunScreenshotTest {
    @get:Rule
    val paparazzi = Paparazzi(
        deviceConfig = DeviceConfig.PIXEL_6,
        theme = "android:Theme.Material.Light.NoActionBar",
        showSystemUi = true,
    )

    @Test
    fun firstInstallShowsLoginOrRegisterAndServerAddress() {
        paparazzi.snapshot("first-install-login-register") {
            OpenLifeTheme {
                ConnectScreen(
                    state = ConnectUiState(
                        lanUrl = "http://10.0.2.2:8787",
                    ),
                    authTab = AuthTab.Login,
                    onAuthTab = {},
                    onServerUrl = {},
                    onTailscaleUrl = {},
                    onEmail = {},
                    onPassword = {},
                    onPairCode = {},
                    onDisplayName = {},
                    onSubmit = {},
                    onWorkOffline = {},
                )
            }
        }
    }
}
