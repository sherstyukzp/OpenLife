package life.openlife.ui.settings

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.launch
import life.openlife.data.repo.InstalledModel
import life.openlife.data.repo.ModelStore
import life.openlife.data.session.LlmMode
import life.openlife.data.session.LlmSettings
import life.openlife.data.session.OwnProviderKind
import life.openlife.data.session.Session
import life.openlife.data.session.SessionStore
import life.openlife.data.repo.HostProbe
import life.openlife.di.AppContainer

data class SettingsUiState(
    val llm: LlmSettings = LlmSettings(),
    val lanUrl: String = SessionStore.DEFAULT_LAN_URL,
    val tailscaleUrl: String = "",
    val modelMessage: String? = null,
    val modelsPulling: Boolean = false,
    val installedModels: List<InstalledModel> = emptyList(),
)

class SettingsViewModel(
    private val session: SessionStore,
    private val modelStore: ModelStore,
    private val hostProbe: HostProbe,
) : ViewModel() {
    val ui: StateFlow<SettingsUiState> = combine(
        session.session,
        modelStore.lastMessage,
        modelStore.isPulling,
        modelStore.installed,
    ) { snap, message, pulling, installed ->
        snap.toSettingsUi().copy(
            modelMessage = message,
            modelsPulling = pulling,
            installedModels = installed,
        )
    }.stateIn(
        viewModelScope,
        SharingStarted.WhileSubscribed(5_000),
        session.snapshot().toSettingsUi(),
    )

    fun setMode(mode: LlmMode) {
        session.setLlm(session.snapshot().llm.copy(mode = mode))
    }

    fun setKind(kind: OwnProviderKind) {
        session.setLlm(session.snapshot().llm.copy(ownKind = kind))
    }

    fun setApiKey(value: String) {
        session.setLlm(session.snapshot().llm.copy(apiKey = value))
    }

    fun setBaseUrl(value: String) {
        session.setLlm(session.snapshot().llm.copy(baseUrl = value))
    }

    fun setLanUrl(value: String) = session.setLanUrl(value)

    fun setTailscaleUrl(value: String) = session.setTailscaleUrl(value)

    fun signOut() = session.clearTokens()

    fun refreshModels() {
        viewModelScope.launch {
            val token = session.snapshot().accessToken
            val base = hostProbe.probe()
            modelStore.pull(base, token)
        }
    }

    companion object {
        fun factory(container: AppContainer): ViewModelProvider.Factory =
            object : ViewModelProvider.Factory {
                @Suppress("UNCHECKED_CAST")
                override fun <T : ViewModel> create(modelClass: Class<T>): T {
                    return SettingsViewModel(
                        container.session,
                        container.modelStore,
                        container.hostProbe,
                    ) as T
                }
            }
    }
}

private fun Session.toSettingsUi() = SettingsUiState(
    llm = llm,
    lanUrl = lanUrl,
    tailscaleUrl = tailscaleUrl,
)
