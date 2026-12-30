package life.openlife.data.remote

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import life.openlife.data.session.SessionStore
import okhttp3.Authenticator
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.Response
import okhttp3.Route

@Serializable
data class RefreshBody(
    @SerialName("refresh_token") val refreshToken: String,
)

class TokenAuthenticator(
    private val session: SessionStore,
    private val json: Json,
    private val refreshHttp: OkHttpClient,
) : Authenticator {
    private val lock = Any()

    override fun authenticate(route: Route?, response: Response): Request? {
        if (response.request.url.encodedPath.contains("/auth/refresh")) return null
        if (responseCount(response) >= 2) return null
        val failedAuth = response.request.header("Authorization")
        synchronized(lock) {
            val snap = session.snapshot()
            val current = snap.accessToken
            if (!current.isNullOrBlank() && failedAuth != "Bearer $current") {
                return response.request.newBuilder()
                    .header("Authorization", "Bearer $current")
                    .build()
            }
            val refresh = snap.refreshToken ?: return null
            val url = response.request.url
            val origin = buildString {
                append(url.scheme)
                append("://")
                append(url.host)
                if (url.port != url.defaultPort) {
                    append(':')
                    append(url.port)
                }
            }
            val body = json.encodeToString(RefreshBody(refresh))
            val refreshReq = Request.Builder()
                .url(OpenLifeClient.join(origin, "/v1/auth/refresh"))
                .post(body.toRequestBody(JSON))
                .build()
            refreshHttp.newCall(refreshReq).execute().use { resp ->
                if (!resp.isSuccessful) {
                    if (resp.code == 401) session.clearTokens()
                    return null
                }
                val tokens = json.decodeFromString<TokenResponse>(resp.body?.string().orEmpty())
                session.setTokens(tokens.accessToken, tokens.refreshToken)
                return response.request.newBuilder()
                    .header("Authorization", "Bearer ${tokens.accessToken}")
                    .build()
            }
        }
    }

    private fun responseCount(response: Response): Int {
        var count = 1
        var prior = response.priorResponse
        while (prior != null) {
            count += 1
            prior = prior.priorResponse
        }
        return count
    }

    companion object {
        private val JSON = "application/json; charset=utf-8".toMediaType()
    }
}
