package life.openlife.ui.chat

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import life.openlife.data.repo.ChannelMessage
import life.openlife.data.repo.MessageRepository
import life.openlife.data.repo.SyncEngine
import life.openlife.di.AppContainer

data class ChannelChatUiState(
    val draft: String = "",
    val messages: List<ChannelMessage> = emptyList(),
)

class ChannelChatViewModel(
    private val channelId: String,
    private val messages: MessageRepository,
    private val sync: SyncEngine,
) : ViewModel() {
    private val draft = MutableStateFlow("")

    val ui: StateFlow<ChannelChatUiState> = combine(
        draft,
        messages.observe(channelId),
    ) { text, list ->
        ChannelChatUiState(draft = text, messages = list)
    }.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), ChannelChatUiState())

    fun setDraft(value: String) {
        draft.value = value
    }

    fun send() {
        val text = draft.value.trim()
        if (text.isEmpty()) return
        viewModelScope.launch {
            messages.create(channelId, text)
            draft.value = ""
            sync.runSync()
        }
    }

    companion object {
        fun factory(
            container: AppContainer,
            channelId: String,
        ): ViewModelProvider.Factory =
            object : ViewModelProvider.Factory {
                @Suppress("UNCHECKED_CAST")
                override fun <T : ViewModel> create(modelClass: Class<T>): T {
                    return ChannelChatViewModel(
                        channelId = channelId,
                        messages = container.messageRepository,
                        sync = container.syncEngine,
                    ) as T
                }
            }
    }
}
