package life.openlife.data.repo

const val DEFAULT_CHANNEL_ID = "channel-use"
const val DEFAULT_CHANNEL_NAME = "Усе"
const val DEFAULT_CHANNEL_SUBTITLE = "Ваш основний канал"
const val DEFAULT_FOLDER_NAME = "Проєкти"

enum class ChannelIcon {
    Layers,
    Check,
    Chat,
    Globe,
    Bolt,
    Map,
}

fun parseChannelIcon(raw: String): ChannelIcon =
    ChannelIcon.entries.find { it.name.equals(raw, ignoreCase = true) } ?: ChannelIcon.Chat

data class ChannelItem(
    val id: String,
    val name: String,
    val description: String?,
    val icon: ChannelIcon,
    val isDefault: Boolean = false,
    val folderId: String? = null,
)

data class FolderItem(
    val id: String,
    val name: String,
    val expanded: Boolean,
    val channels: List<ChannelItem>,
)

data class DrawerUiState(
    val selectedChannelId: String = DEFAULT_CHANNEL_ID,
    val defaultChannel: ChannelItem = ChannelItem(
        id = DEFAULT_CHANNEL_ID,
        name = DEFAULT_CHANNEL_NAME,
        description = DEFAULT_CHANNEL_SUBTITLE,
        icon = ChannelIcon.Layers,
        isDefault = true,
    ),
    val folders: List<FolderItem> = emptyList(),
)
