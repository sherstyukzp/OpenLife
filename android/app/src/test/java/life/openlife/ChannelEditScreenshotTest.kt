package life.openlife

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.ui.Modifier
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
import life.openlife.ui.drawer.ChannelEditDialog
import life.openlife.ui.theme.OpenLifeTheme
import org.junit.Rule
import org.junit.Test

class ChannelEditScreenshotTest {
    @get:Rule
    val paparazzi = Paparazzi(
        deviceConfig = DeviceConfig.PIXEL_6,
        theme = "android:Theme.Material.Light.NoActionBar",
        showSystemUi = true,
    )

    @Test
    fun channelCanBeEditedOrDeleted() {
        val channel = ChannelItem(
            id = "ch-personal",
            name = "особисте",
            description = "Особисті задачі й нотатки",
            icon = ChannelIcon.Check,
            folderId = "folder-projects",
        )
        paparazzi.snapshot("channel-edit-delete") {
            OpenLifeTheme {
                Box(Modifier.fillMaxSize()) {
                    ChannelDrawerOpenPreview(
                        state = DrawerUiState(
                            selectedChannelId = channel.id,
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
                                    channels = listOf(channel),
                                ),
                            ),
                        ),
                    )
                    ChannelEditDialog(
                        channel = channel,
                        folderName = "Проєкти",
                        onDismiss = {},
                        onSave = { _, _, _ -> },
                        onDelete = {},
                    )
                }
            }
        }
    }
}
