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
import life.openlife.data.chat.ChatEngine
import life.openlife.data.chat.ChatRole
import life.openlife.data.chat.ChatUiMessage
import life.openlife.data.chat.apiRole
import life.openlife.data.repo.ChannelItem
import life.openlife.data.repo.EntityRepository
import life.openlife.data.repo.HostProbe
import life.openlife.data.repo.MessageRepository
import life.openlife.data.repo.SyncEngine
import life.openlife.data.session.SessionStore
import life.openlife.di.AppContainer

data class ChatUiState(
    val channel: ChannelItem,
    val draft: String = "",
    val messages: List<ChatUiMessage> = emptyList(),
    val sending: Boolean = false,
    val hostReachable: Boolean = false,
    val syncing: Boolean = false,
    val error: String? = null,
)

class ChatViewModel(
    private val channel: ChannelItem,
    private val messages: MessageRepository,
    private val entities: EntityRepository,
    private val engine: ChatEngine,
    private val sync: SyncEngine,
    private val hostProbe: HostProbe,
    private val session: SessionStore,
) : ViewModel() {
    private val draft = MutableStateFlow("")
    private val sending = MutableStateFlow(false)

    val ui: StateFlow<ChatUiState> = combine(
        draft,
        messages.observe(channel.id),
        sending,
        hostProbe.reachableUrl,
        combine(sync.isSyncing, sync.error) { busy, err -> busy to err },
    ) { d, list, busySend, host, syncPair ->
        ChatUiState(
            channel = channel,
            draft = d,
            messages = list,
            sending = busySend,
            hostReachable = host != null,
            syncing = syncPair.first,
            error = syncPair.second,
        )
    }.stateIn(
        viewModelScope,
        SharingStarted.WhileSubscribed(5_000),
        ChatUiState(channel = channel),
    )

    fun setDraft(value: String) {
        draft.value = value
    }

    fun send() {
        val text = draft.value.trim()
        if (text.isEmpty() || sending.value) return
        viewModelScope.launch {
            sending.value = true
            draft.value = ""
            try {
                messages.append(channel.id, "user", text)
                val catalog = entities.catalog()
                val snap = session.snapshot()
                val result = engine.complete(
                    userText = text,
                    history = ui.value.messages,
                    catalog = catalog,
                    settings = snap.llm,
                    host = hostProbe.reachableUrl.value ?: snap.lanUrl,
                    token = snap.accessToken,
                    apply = { action -> entities.apply(action) },
                )
                messages.append(channel.id, ChatRole.Assistant.apiRole(), result.reply)
                sync.runSync()
            } finally {
                sending.value = false
            }
        }
    }

    fun syncNow() {
        viewModelScope.launch { sync.runSync() }
    }

    companion object {
        fun factory(container: AppContainer, channel: ChannelItem): ViewModelProvider.Factory =
            object : ViewModelProvider.Factory {
                @Suppress("UNCHECKED_CAST")
                override fun <T : ViewModel> create(modelClass: Class<T>): T {
                    return ChatViewModel(
                        channel = channel,
                        messages = container.messageRepository,
                        entities = container.entityRepository,
                        engine = container.chatEngine,
                        sync = container.syncEngine,
                        hostProbe = container.hostProbe,
                        session = container.session,
                    ) as T
                }
            }
    }
}
