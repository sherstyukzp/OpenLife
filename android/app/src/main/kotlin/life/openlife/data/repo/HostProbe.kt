package life.openlife.data.repo

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import life.openlife.data.remote.OpenLifeClient
import life.openlife.data.session.SessionStore

class HostProbe(
    private val client: OpenLifeClient,
    private val session: SessionStore,
) {
    private val reachable = MutableStateFlow<String?>(null)
    val reachableUrl: StateFlow<String?> = reachable.asStateFlow()

    suspend fun probe(): String? {
        val found = session.candidateUrls().firstOrNull { url ->
            runCatching { client.health(url) }.isSuccess
        }
        reachable.value = found
        return found
    }
}
