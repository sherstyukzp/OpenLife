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

class UseComposerScreenshotTest {
    @get:Rule
    val paparazzi = Paparazzi(
        deviceConfig = DeviceConfig.PIXEL_6,
        theme = "android:Theme.Material.Light.NoActionBar",
        showSystemUi = true,
    )

    @Test
    fun useChannelHasUserMessageAndAiReply() {
        paparazzi.snapshot("use-with-message-composer") {
            OpenLifeTheme {
                ChannelChatScreen(
                    channel = ChannelItem(
                        id = DEFAULT_CHANNEL_ID,
                        name = DEFAULT_CHANNEL_NAME,
                        description = DEFAULT_CHANNEL_SUBTITLE,
                        icon = ChannelIcon.Layers,
                        isDefault = true,
                    ),
                    messages = listOf(
                        ChatUiMessage(
                            clientId = "u1",
                            channelId = DEFAULT_CHANNEL_ID,
                            role = ChatRole.User,
                            content = "Купити молоко",
                            createdAt = "2026-12-29T00:00:00Z",
                        ),
                        ChatUiMessage(
                            clientId = "a1",
                            channelId = DEFAULT_CHANNEL_ID,
                            role = ChatRole.Assistant,
                            content = "Створив задачу «Купити молоко». Збережу на хості при sync.\nВідповідь з заглушки на пристрої — сервер OpenLife інференс не запускає.",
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
}
