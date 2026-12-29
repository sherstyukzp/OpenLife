package life.openlife.ui.drawer

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import life.openlife.data.repo.ChannelRepository
import life.openlife.data.repo.DEFAULT_FOLDER_NAME
import life.openlife.data.repo.DrawerUiState
import life.openlife.data.repo.MessageRepository
import life.openlife.di.AppContainer

class DrawerViewModel(
    private val channels: ChannelRepository,
    private val messages: MessageRepository,
) : ViewModel() {
    val ui: StateFlow<DrawerUiState> = channels.observeDrawer().stateIn(
        viewModelScope,
        SharingStarted.WhileSubscribed(5_000),
        DrawerUiState(),
    )

    init {
        viewModelScope.launch { channels.ensureDefaults() }
    }

    fun selectChannel(id: String) {
        channels.selectChannel(id)
    }

    fun toggleFolder(id: String) {
        viewModelScope.launch { channels.toggleFolder(id) }
    }

    fun createChannel(name: String, folderName: String) {
        val trimmed = name.trim()
        if (trimmed.isEmpty()) return
        viewModelScope.launch {
            channels.createChannel(
                name = trimmed,
                folderName = folderName.trim().ifEmpty { DEFAULT_FOLDER_NAME },
            )
        }
    }

    fun updateChannel(id: String, name: String, folderName: String, description: String?) {
        val trimmed = name.trim()
        if (trimmed.isEmpty()) return
        viewModelScope.launch {
            channels.updateChannel(
                id = id,
                name = trimmed,
                folderName = folderName.trim().ifEmpty { DEFAULT_FOLDER_NAME },
                description = description,
            )
        }
    }

    fun deleteChannel(id: String) {
        viewModelScope.launch {
            messages.deleteForChannel(id)
            channels.deleteChannel(id)
        }
    }

    companion object {
        fun factory(container: AppContainer): ViewModelProvider.Factory =
            object : ViewModelProvider.Factory {
                @Suppress("UNCHECKED_CAST")
                override fun <T : ViewModel> create(modelClass: Class<T>): T {
                    return DrawerViewModel(
                        container.channelRepository,
                        container.messageRepository,
                    ) as T
                }
            }
    }
}

fun folderNameFor(state: DrawerUiState, folderId: String?): String {
    if (folderId == null) return DEFAULT_FOLDER_NAME
    return state.folders.find { it.id == folderId }?.name ?: DEFAULT_FOLDER_NAME
}

