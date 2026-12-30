package life.openlife.data.session

import android.content.Context
import android.content.SharedPreferences
import androidx.security.crypto.EncryptedSharedPreferences
import androidx.security.crypto.MasterKey
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import java.util.UUID

class SessionStore(context: Context) {
    private val prefs: SharedPreferences = createPrefs(context)

    private val state = MutableStateFlow(snapshot())
    val session: StateFlow<Session> = state.asStateFlow()

    val deviceId: String
        get() {
            val existing = prefs.getString(KEY_DEVICE_ID, null)
            if (!existing.isNullOrBlank()) return existing
            val id = UUID.randomUUID().toString()
            prefs.edit().putString(KEY_DEVICE_ID, id).apply()
            return id
        }

    fun snapshot(): Session = Session(
        deviceId = deviceId,
        deviceName = prefs.getString(KEY_DEVICE_NAME, null) ?: android.os.Build.MODEL,
        lanUrl = prefs.getString(KEY_LAN_URL, null) ?: DEFAULT_LAN_URL,
        offlineOnly = prefs.getBoolean(KEY_OFFLINE_ONLY, false),
        tailscaleUrl = prefs.getString(KEY_TAILSCALE_URL, null).orEmpty(),
        accessToken = prefs.getString(KEY_ACCESS, null),
        refreshToken = prefs.getString(KEY_REFRESH, null),
        llm = LlmSettings(
            mode = parseLlmMode(prefs.getString(KEY_LLM_MODE, null)),
            ownKind = parseOwnProviderKind(prefs.getString(KEY_LLM_KIND, null)),
            apiKey = prefs.getString(KEY_LLM_KEY, null).orEmpty(),
            baseUrl = prefs.getString(KEY_LLM_URL, null).orEmpty(),
        ),
    )

    fun setLanUrl(url: String) {
        prefs.edit().putString(KEY_LAN_URL, url.trim().trimEnd('/')).apply()
        publish()
    }

    fun setTailscaleUrl(url: String) {
        prefs.edit().putString(KEY_TAILSCALE_URL, url.trim().trimEnd('/')).apply()
        publish()
    }

    fun setDeviceName(name: String) {
        prefs.edit().putString(KEY_DEVICE_NAME, name.trim()).apply()
        publish()
    }

    fun setTokens(access: String, refresh: String) {
        prefs.edit()
            .putString(KEY_ACCESS, access)
            .putString(KEY_REFRESH, refresh)
            .putBoolean(KEY_OFFLINE_ONLY, false)
            .apply()
        publish()
    }

    fun clearTokens() {
        prefs.edit()
            .remove(KEY_ACCESS)
            .remove(KEY_REFRESH)
            .putBoolean(KEY_OFFLINE_ONLY, false)
            .apply()
        publish()
    }

    fun enterOfflineMode() {
        prefs.edit()
            .putBoolean(KEY_OFFLINE_ONLY, true)
            .apply()
        publish()
    }

    fun leaveOfflineMode() {
        prefs.edit()
            .putBoolean(KEY_OFFLINE_ONLY, false)
            .apply()
        publish()
    }

    fun setLlm(settings: LlmSettings) {
        prefs.edit()
            .putString(KEY_LLM_MODE, settings.mode.storageKey())
            .putString(KEY_LLM_KIND, settings.ownKind.storageKey())
            .putString(KEY_LLM_KEY, settings.apiKey)
            .putString(KEY_LLM_URL, settings.baseUrl)
            .apply()
        publish()
    }

    fun candidateUrls(): List<String> {
        val s = snapshot()
        return listOf(s.lanUrl, s.tailscaleUrl)
            .map { it.trim().trimEnd('/') }
            .filter { it.isNotBlank() }
            .distinct()
    }

    private fun publish() {
        state.value = snapshot()
    }

    companion object {
        const val DEFAULT_LAN_URL = ""
        private const val PREFS = "openlife_session"
        private const val KEY_OFFLINE_ONLY = "offline_only"
        private const val KEY_DEVICE_ID = "device_id"
        private const val KEY_DEVICE_NAME = "device_name"
        private const val KEY_LAN_URL = "lan_url"
        private const val KEY_TAILSCALE_URL = "tailscale_url"
        private const val KEY_ACCESS = "access_token"
        private const val KEY_REFRESH = "refresh_token"
        private const val KEY_LLM_MODE = "llm_mode"
        private const val KEY_LLM_KIND = "llm_kind"
        private const val KEY_LLM_KEY = "llm_api_key"
        private const val KEY_LLM_URL = "llm_base_url"

        private fun createPrefs(context: Context): SharedPreferences {
            return try {
                val master = MasterKey.Builder(context)
                    .setKeyScheme(MasterKey.KeyScheme.AES256_GCM)
                    .build()
                EncryptedSharedPreferences.create(
                    context,
                    PREFS,
                    master,
                    EncryptedSharedPreferences.PrefKeyEncryptionScheme.AES256_SIV,
                    EncryptedSharedPreferences.PrefValueEncryptionScheme.AES256_GCM,
                )
            } catch (_: Exception) {
                context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            }
        }
    }
}

data class Session(
    val deviceId: String,
    val deviceName: String,
    val lanUrl: String,
    val tailscaleUrl: String,
    val accessToken: String?,
    val refreshToken: String?,
    val offlineOnly: Boolean,
    val llm: LlmSettings,
) {
    val signedIn: Boolean get() = !accessToken.isNullOrBlank() || !refreshToken.isNullOrBlank()
    val hasEnteredApp: Boolean get() = signedIn || offlineOnly
}
