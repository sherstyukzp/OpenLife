package life.openlife

import app.cash.paparazzi.DeviceConfig
import app.cash.paparazzi.Paparazzi
import life.openlife.data.chat.ChatRole
import life.openlife.data.chat.ChatUiMessage
import life.openlife.data.repo.ChannelIcon
import life.openlife.data.repo.ChannelItem
import life.openlife.data.repo.DEFAULT_CHANNEL_ID
import life.openlife.data.repo.DEFAULT_CHANNEL_NAME
import life.openlife.data.repo.DEFAULT_CHANNEL_SUBTITLE
import life.openlife.ui.chat.ChannelChatScreen
import life.openlife.ui.theme.OpenLifeTheme
import org.junit.Rule
import org.junit.Test

class ChannelChatIsolationScreenshotTest {
    @get:Rule
    val paparazzi = Paparazzi(
        deviceConfig = DeviceConfig.PIXEL_6,
        theme = "android:Theme.Material.Light.NoActionBar",
        showSystemUi = true,
    )

    private val onlyInA = ChatUiMessage(
        clientId = "msg-a",
        channelId = "channel-a",
        role = ChatRole.User,
        content = "only-in-A",
        createdAt = "2026-12-29T00:00:00Z",
    )

    @Test
    fun namedChannelShowsItsMessage() {
        paparazzi.snapshot("android-channel-a-has-message") {
            OpenLifeTheme {
                ChannelChatScreen(
                    channel = ChannelItem(
                        id = "channel-a",
                        name = "tacticmap-ua",
                        description = "Канал A",
                        icon = ChannelIcon.Chat,
                    ),
                    messages = listOf(
                        onlyInA,
                        ChatUiMessage(
                            clientId = "msg-a-ai",
                            channelId = "channel-a",
                            role = ChatRole.Assistant,
                            content = "reply-in-A",
                            createdAt = "2026-12-29T00:00:01Z",
                        ),
                    ),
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

    @Test
    fun useAndOtherChannelDoNotShowThatMessage() {
        paparazzi.snapshot("android-use-without-channel-a-message") {
            OpenLifeTheme {
                ChannelChatScreen(
                    channel = ChannelItem(
                        id = DEFAULT_CHANNEL_ID,
                        name = DEFAULT_CHANNEL_NAME,
                        description = DEFAULT_CHANNEL_SUBTITLE,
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
        paparazzi.snapshot("android-channel-b-without-channel-a-message") {
            OpenLifeTheme {
                ChannelChatScreen(
                    channel = ChannelItem(
                        id = "channel-b",
                        name = "english",
                        description = "Канал B",
                        icon = ChannelIcon.Globe,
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
