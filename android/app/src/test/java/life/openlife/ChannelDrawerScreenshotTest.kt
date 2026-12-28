package life.openlife

import app.cash.paparazzi.DeviceConfig
import app.cash.paparazzi.Paparazzi
import life.openlife.data.repo.ChannelIcon
import life.openlife.data.repo.ChannelItem
import life.openlife.data.repo.DEFAULT_CHANNEL_ID
import life.openlife.data.repo.DEFAULT_CHANNEL_NAME
import life.openlife.data.repo.DEFAULT_CHANNEL_SUBTITLE
import life.openlife.data.repo.DrawerUiState
import life.openlife.data.repo.FolderItem
import life.openlife.ui.drawer.ChannelDrawerOpenPreview
import life.openlife.ui.theme.OpenLifeTheme
import org.junit.Rule
import org.junit.Test

class ChannelDrawerScreenshotTest {
    @get:Rule
    val paparazzi = Paparazzi(
        deviceConfig = DeviceConfig.PIXEL_6,
        theme = "android:Theme.Material.Light.NoActionBar",
        showSystemUi = true,
    )

    @Test
    fun drawerShowsUseAndFolderOfChannels() {
        paparazzi.snapshot("android-drawer-use-and-folder") {
            OpenLifeTheme {
                ChannelDrawerOpenPreview(
                    state = DrawerUiState(
                        selectedChannelId = DEFAULT_CHANNEL_ID,
                        defaultChannel = ChannelItem(
                            id = DEFAULT_CHANNEL_ID,
                            name = DEFAULT_CHANNEL_NAME,
                            description = DEFAULT_CHANNEL_SUBTITLE,
                            icon = ChannelIcon.Layers,
                            isDefault = true,
                        ),
                        folders = listOf(
                            FolderItem(
                                id = "folder-projects",
                                name = "Проєкти",
                                expanded = true,
                                channels = listOf(
                                    ChannelItem(
                                        id = "ch-personal",
                                        name = "особисте",
                                        description = "Особисті задачі й нотатки",
                                        icon = ChannelIcon.Check,
                                    ),
                                    ChannelItem(
                                        id = "ch-work",
                                        name = "робота",
                                        description = "Проєкти та релізи",
                                        icon = ChannelIcon.Chat,
                                    ),
                                    ChannelItem(
                                        id = "ch-en",
                                        name = "english",
                                        description = null,
                                        icon = ChannelIcon.Globe,
                                    ),
                                ),
                            ),
                            FolderItem(
                                id = "folder-life",
                                name = "Сфери життя",
                                expanded = false,
                                channels = listOf(
                                    ChannelItem(
                                        id = "ch-health",
                                        name = "здоров’я",
                                        description = null,
                                        icon = ChannelIcon.Bolt,
                                    ),
                                ),
                            ),
                        ),
                    ),
                )
            }
        }
    }
}
