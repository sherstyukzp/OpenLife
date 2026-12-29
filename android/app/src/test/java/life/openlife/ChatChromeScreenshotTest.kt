package life.openlife

import app.cash.paparazzi.DeviceConfig
import app.cash.paparazzi.Paparazzi
import life.openlife.data.repo.ChannelIcon
import life.openlife.data.repo.ChannelItem
import life.openlife.data.repo.DEFAULT_CHANNEL_ID
import life.openlife.data.repo.DEFAULT_CHANNEL_NAME
import life.openlife.ui.chat.ChannelChatScreen
import life.openlife.ui.theme.OpenLifeTheme
import org.junit.Rule
import org.junit.Test

class ChatChromeScreenshotTest {
    @get:Rule
    val paparazzi = Paparazzi(
        deviceConfig = DeviceConfig.PIXEL_6,
        theme = "android:Theme.Material.Light.NoActionBar",
        showSystemUi = true,
    )

    @Test
    fun chatTopBarSitsBelowStatusBarWithNoTabsOrHome() {
        paparazzi.snapshot("chat-top-bar-below-status") {
            OpenLifeTheme {
                ChannelChatScreen(
                    channel = ChannelItem(
                        id = DEFAULT_CHANNEL_ID,
                        name = DEFAULT_CHANNEL_NAME,
                        description = "Ваш основний канал",
                        icon = ChannelIcon.Layers,
                        isDefault = true,
                    ),
                    messages = emptyList(),
                    draft = "",
                    sending = false,
                    hostReachable = false,
                    syncing = false,
                    error = null,
                    onDraftChange = {},
                    onSend = {},
                    onSync = {},
                    onOpenDrawer = {},
                )
            }
        }
    }
}
