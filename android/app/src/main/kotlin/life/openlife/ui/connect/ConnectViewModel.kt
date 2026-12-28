package life.openlife.ui.connect

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import life.openlife.data.remote.ApiException
import life.openlife.data.remote.EmailPasswordBody
import life.openlife.data.remote.OpenLifeClient
import life.openlife.data.remote.PairCompleteBody
import life.openlife.data.repo.HostProbe
import life.openlife.data.repo.SyncEngine
import life.openlife.data.session.Session
import life.openlife.data.session.SessionStore
import life.openlife.di.AppContainer

data class ConnectUiState(
    val lanUrl: String = SessionStore.DEFAULT_LAN_URL,
    val tailscaleUrl: String = "",
    val email: String = "",
    val password: String = "",
    val pairCode: String = "",
    val deviceName: String = "",
    val reachable: Boolean = false,
    val signedIn: Boolean = false,
    val busy: Boolean = false,
    val message: String? = null,
)

class ConnectViewModel(
    private val session: SessionStore,
    private val client: OpenLifeClient,
    private val hostProbe: HostProbe,
    private val sync: SyncEngine,
) : ViewModel() {
    private val email = MutableStateFlow("")
    private val password = MutableStateFlow("")
    private val pairCode = MutableStateFlow("")
    private val busy = MutableStateFlow(false)
    private val message = MutableStateFlow<String?>(null)

    val ui: StateFlow<ConnectUiState> = combine(
        session.session,
        hostProbe.reachableUrl,
        combine(email, password, pairCode) { e, p, c -> Triple(e, p, c) },
        busy,
        message,
    ) { sess, url, creds, isBusy, msg ->
        sess.toUi(creds.first, creds.second, creds.third, url != null, isBusy, msg)
    }.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), ConnectUiState())

    fun setLanUrl(value: String) = session.setLanUrl(value)
    fun setTailscaleUrl(value: String) = session.setTailscaleUrl(value)
    fun setEmail(value: String) { email.value = value }
    fun setPassword(value: String) { password.value = value }
    fun setPairCode(value: String) { pairCode.value = value }
    fun setDeviceName(value: String) = session.setDeviceName(value)

    fun probe() {
        viewModelScope.launch {
            busy.value = true
            val found = hostProbe.probe()
            message.value = if (found != null) "Хост: $found" else "Хост недоступний (черга лишається локально)"
            busy.value = false
        }
    }

    fun register() = submit { base ->
        val body = EmailPasswordBody(email.value.trim(), password.value, session.snapshot().deviceName)
        client.register(base, body)
    }

    fun login() = submit { base ->
        val body = EmailPasswordBody(email.value.trim(), password.value)
        client.login(base, body)
    }

    fun pair() = submit { base ->
        val snap = session.snapshot()
        client.pairComplete(
            base,
            PairCompleteBody(
                code = pairCode.value.trim(),
                deviceId = snap.deviceId,
                deviceName = snap.deviceName,
                platform = "android",
            ),
        )
    }

    fun signOut() {
        session.clearTokens()
        message.value = "Сесію скинуто"
    }

    private fun submit(call: suspend (String) -> life.openlife.data.remote.TokenResponse) {
        viewModelScope.launch {
            busy.value = true
            message.value = null
            try {
                val base = hostProbe.probe() ?: session.snapshot().lanUrl
                val tokens = call(base)
                session.setTokens(tokens.accessToken, tokens.refreshToken)
                message.value = "Пристрій підключено"
                sync.runSync()
            } catch (e: ApiException) {
                message.value = e.message ?: "Помилка ${e.code}"
            } catch (e: Exception) {
                message.value = e.message ?: "Мережева помилка"
            } finally {
                busy.value = false
            }
        }
    }

    companion object {
        fun factory(container: AppContainer): ViewModelProvider.Factory =
            object : ViewModelProvider.Factory {
                @Suppress("UNCHECKED_CAST")
                override fun <T : ViewModel> create(modelClass: Class<T>): T {
                    return ConnectViewModel(
                        session = container.session,
                        client = container.client,
                        hostProbe = container.hostProbe,
                        sync = container.syncEngine,
                    ) as T
                }
            }
    }
}

private fun Session.toUi(
    email: String,
    password: String,
    pairCode: String,
    reachable: Boolean,
    busy: Boolean,
    message: String?,
) = ConnectUiState(
    lanUrl = lanUrl,
    tailscaleUrl = tailscaleUrl,
    email = email,
    password = password,
    pairCode = pairCode,
    deviceName = deviceName,
    reachable = reachable,
    signedIn = signedIn,
    busy = busy,
    message = message,
)
