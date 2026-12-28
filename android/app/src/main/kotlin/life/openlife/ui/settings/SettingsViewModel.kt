package life.openlife.ui.settings

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import life.openlife.data.session.LlmMode
import life.openlife.data.session.LlmSettings
import life.openlife.data.session.OwnProviderKind
import life.openlife.data.session.SessionStore
import life.openlife.di.AppContainer

class SettingsViewModel(
    private val session: SessionStore,
) : ViewModel() {
    val ui: StateFlow<LlmSettings> = session.session
        .map { it.llm }
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), session.snapshot().llm)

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

    companion object {
        fun factory(container: AppContainer): ViewModelProvider.Factory =
            object : ViewModelProvider.Factory {
                @Suppress("UNCHECKED_CAST")
                override fun <T : ViewModel> create(modelClass: Class<T>): T {
                    return SettingsViewModel(container.session) as T
                }
            }
    }
}
