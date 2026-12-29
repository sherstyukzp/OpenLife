package life.openlife.data.repo

import java.util.UUID
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.combine
import life.openlife.data.local.ChannelDao
import life.openlife.data.local.ChannelEntity
import life.openlife.data.local.ChannelFolderDao
import life.openlife.data.local.ChannelFolderEntity
import life.openlife.data.local.ChatMessageDao

class ChannelRepository(
    private val folderDao: ChannelFolderDao,
    private val channelDao: ChannelDao,
    private val messageDao: ChatMessageDao? = null,
) {
    private val selectedId = MutableStateFlow(DEFAULT_CHANNEL_ID)

    fun observeDrawer(): Flow<DrawerUiState> = combine(
        folderDao.observeAll(),
        channelDao.observeAll(),
        selectedId,
    ) { folders, channels, selected ->
        val default = channels.firstOrNull { it.isDefault }?.toItem()
            ?: defaultChannelItem()
        DrawerUiState(
            selectedChannelId = selected,
            defaultChannel = default,
            folders = folders.map { folder ->
                FolderItem(
                    id = folder.id,
                    name = folder.name,
                    expanded = folder.expanded,
                    channels = channels
                        .filter { it.folderId == folder.id }
                        .sortedBy { it.sortOrder }
                        .map { it.toItem() },
                )
            },
        )
    }

    suspend fun ensureDefaults() {
        if (channelDao.get(DEFAULT_CHANNEL_ID) == null && channelDao.getDefault() == null) {
            channelDao.upsert(
                ChannelEntity(
                    id = DEFAULT_CHANNEL_ID,
                    name = DEFAULT_CHANNEL_NAME,
                    description = DEFAULT_CHANNEL_SUBTITLE,
                    folderId = null,
                    icon = ChannelIcon.Layers.name,
                    isDefault = true,
                    sortOrder = 0,
                ),
            )
        }
        val current = channelDao.getDefault()?.id ?: DEFAULT_CHANNEL_ID
        selectedId.value = current
    }

    fun selectChannel(id: String) {
        selectedId.value = id
    }

    suspend fun toggleFolder(id: String) {
        val folder = folderDao.get(id) ?: return
        folderDao.upsert(folder.copy(expanded = !folder.expanded))
    }

    suspend fun createChannel(
        name: String,
        folderName: String = DEFAULT_FOLDER_NAME,
        description: String? = null,
        icon: ChannelIcon = ChannelIcon.Chat,
    ): String {
        val trimmedName = name.trim()
        require(trimmedName.isNotEmpty()) { "channel name" }
        val folder = resolveFolder(folderName)
        val id = UUID.randomUUID().toString()
        val sort = channelDao.countInFolder(folder.id)
        channelDao.upsert(
            ChannelEntity(
                id = id,
                name = trimmedName,
                description = description?.trim()?.ifEmpty { null },
                folderId = folder.id,
                icon = icon.name,
                isDefault = false,
                sortOrder = sort.toLong(),
            ),
        )
        selectedId.value = id
        return id
    }

    suspend fun updateChannel(
        id: String,
        name: String,
        folderName: String = DEFAULT_FOLDER_NAME,
        description: String? = null,
    ) {
        val channel = channelDao.get(id) ?: return
        if (channel.isDefault) return
        val trimmedName = name.trim()
        require(trimmedName.isNotEmpty()) { "channel name" }
        val folder = resolveFolder(folderName)
        channelDao.upsert(
            channel.copy(
                name = trimmedName,
                description = description?.trim()?.ifEmpty { null },
                folderId = folder.id,
            ),
        )
    }

    suspend fun deleteChannel(id: String) {
        val channel = channelDao.get(id) ?: return
        if (channel.isDefault) return
        messageDao?.deleteInChannel(id)
        channelDao.delete(id)
        if (selectedId.value == id) {
            selectedId.value = channelDao.getDefault()?.id ?: DEFAULT_CHANNEL_ID
        }
    }

    private suspend fun resolveFolder(folderName: String): ChannelFolderEntity {
        val trimmedFolder = folderName.trim().ifEmpty { DEFAULT_FOLDER_NAME }
        val existing = folderDao.listAll()
        val folder = existing.find { it.name.equals(trimmedFolder, ignoreCase = true) }
            ?: ChannelFolderEntity(
                id = UUID.randomUUID().toString(),
                name = trimmedFolder,
                expanded = true,
                sortOrder = (existing.maxOfOrNull { it.sortOrder } ?: 0) + 1,
            ).also { folderDao.upsert(it) }
        if (!folder.expanded) {
            folderDao.upsert(folder.copy(expanded = true))
        }
        return folderDao.get(folder.id) ?: folder
    }
}

private fun defaultChannelItem() = ChannelItem(
    id = DEFAULT_CHANNEL_ID,
    name = DEFAULT_CHANNEL_NAME,
    description = DEFAULT_CHANNEL_SUBTITLE,
    icon = ChannelIcon.Layers,
    isDefault = true,
)

private fun ChannelEntity.toItem() = ChannelItem(
    id = id,
    name = name,
    description = description,
    icon = parseChannelIcon(icon),
    isDefault = isDefault,
    folderId = folderId,
)
