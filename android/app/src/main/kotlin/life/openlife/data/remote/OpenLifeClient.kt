package life.openlife.data.remote

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody

@Serializable
data class HealthResponse(val status: String, val version: String = "")

@Serializable
data class MetaResponse(
    val name: String = "openlife",
    val version: String = "",
    val lan: Boolean = true,
    val pairing: Boolean = true,
)

@Serializable
data class TokenResponse(
    @SerialName("access_token") val accessToken: String,
    @SerialName("refresh_token") val refreshToken: String,
    @SerialName("token_type") val tokenType: String = "bearer",
)

@Serializable
data class EmailPasswordBody(
    val email: String,
    val password: String,
    @SerialName("display_name") val displayName: String? = null,
)

@Serializable
data class PairCompleteBody(
    val code: String,
    @SerialName("device_id") val deviceId: String,
    @SerialName("device_name") val deviceName: String? = null,
    val platform: String = "android",
)

@Serializable
data class PairStartResponse(
    val code: String,
    @SerialName("expires_in") val expiresIn: Long = 300,
    @SerialName("qr_payload") val qrPayload: String = "",
)

@Serializable
data class PushRequest(
    @SerialName("device_id") val deviceId: String,
    @SerialName("mutation_id") val mutationId: String,
    val records: List<PushRecord>,
)

@Serializable
data class PushRecord(
    @SerialName("entity_type") val entityType: String,
    @SerialName("client_id") val clientId: String,
    @SerialName("updated_at") val updatedAt: String,
    @SerialName("is_archived") val isArchived: Boolean = false,
    val version: Long,
    @SerialName("base_version") val baseVersion: Long,
    @SerialName("device_id") val deviceId: String,
    @SerialName("mutation_id") val mutationId: String,
    val payload: JsonObject,
)

@Serializable
data class PushResponse(
    val results: List<PushResult> = emptyList(),
    @SerialName("sync_version") val syncVersion: Long = 0,
)

@Serializable
data class PushResult(
    @SerialName("client_id") val clientId: String,
    val status: String,
    @SerialName("server_version") val serverVersion: Long = 0,
)

@Serializable
data class PullResponse(
    val records: List<PushRecord> = emptyList(),
    @SerialName("sync_version") val syncVersion: Long = 0,
    @SerialName("server_timestamp") val serverTimestamp: String = "",
    @SerialName("has_more") val hasMore: Boolean = false,
    @SerialName("next_cursor") val nextCursor: Long? = null,
    @SerialName("full_resync_required") val fullResyncRequired: Boolean = false,
)

@Serializable
data class LlmKeyResponse(
    @SerialName("has_key") val hasKey: Boolean = false,
    val kind: String? = null,
    @SerialName("base_url") val baseUrl: String? = null,
    val model: String? = null,
    @SerialName("api_key") val apiKey: String? = null,
)

@Serializable
data class LlmKeyRequest(
    val kind: String,
    @SerialName("base_url") val baseUrl: String? = null,
    val model: String? = null,
    @SerialName("api_key") val apiKey: String,
)

@Serializable
data class AiConfigResponse(
    val enabled: Boolean = false,
    val inference: String = "client",
    @SerialName("stores_key") val storesKey: Boolean = true,
)

@Serializable
data class ModelCatalog(
    val models: List<ModelRelease> = emptyList(),
)

@Serializable
data class ModelRelease(
    val kind: String,
    val version: String,
    val format: Int? = null,
    val level: Int? = null,
    val role: String? = null,
    val latest: Boolean = false,
    val files: List<ModelFile> = emptyList(),
)

@Serializable
data class ModelFile(
    val name: String,
    val bytes: Long,
    val sha256: String,
    val path: String,
)

class ApiException(val code: Int, message: String) : RuntimeException(message)

class OpenLifeClient(
    private val json: Json,
    private val http: OkHttpClient,
) {
    suspend fun health(base: String): HealthResponse =
        get(base, "/health", token = null)

    suspend fun meta(base: String): MetaResponse =
        get(base, "/v1/meta", token = null)

    suspend fun register(base: String, body: EmailPasswordBody): TokenResponse =
        post(base, "/v1/auth/register", body, token = null)

    suspend fun login(base: String, body: EmailPasswordBody): TokenResponse =
        post(base, "/v1/auth/token", body, token = null)

    suspend fun refresh(base: String, refreshToken: String): TokenResponse =
        post(base, "/v1/auth/refresh", RefreshBody(refreshToken), token = null)

    suspend fun pairComplete(base: String, body: PairCompleteBody): TokenResponse =
        post(base, "/v1/auth/pair/complete", body, token = null)

    suspend fun pairStart(base: String, token: String): PairStartResponse =
        post(base, "/v1/auth/pair/start", Unit, token)

    suspend fun push(base: String, token: String, body: PushRequest): PushResponse =
        post(base, "/v1/sync/push", body, token)

    suspend fun getLlmKey(base: String, token: String): LlmKeyResponse =
        get(base, "/v1/ai/key", token)

    suspend fun putLlmKey(base: String, token: String, body: LlmKeyRequest): LlmKeyResponse =
        put(base, "/v1/ai/key", body, token)

    suspend fun aiConfig(base: String, token: String): AiConfigResponse =
        get(base, "/v1/ai/config", token)

    suspend fun listModels(base: String, token: String): ModelCatalog =
        get(base, "/v1/models", token)

    suspend fun getText(base: String, path: String, token: String?): String =
        withContext(Dispatchers.IO) {
            val req = Request.Builder()
                .url(join(base, path))
                .get()
                .apply { if (!token.isNullOrBlank()) header("Authorization", "Bearer $token") }
                .build()
            executeText(req)
        }

    suspend fun postText(base: String, path: String, token: String?, jsonBody: String): String =
        withContext(Dispatchers.IO) {
            val req = Request.Builder()
                .url(join(base, path))
                .post(jsonBody.toRequestBody(JSON))
                .apply { if (!token.isNullOrBlank()) header("Authorization", "Bearer $token") }
                .build()
            executeText(req)
        }

    suspend fun pull(
        base: String,
        token: String,
        sinceVersion: Long,
        cursor: Long?,
    ): PullResponse {
        val q = buildString {
            append("/v1/sync/pull?since_version=")
            append(sinceVersion)
            if (cursor != null) {
                append("&cursor=")
                append(cursor)
            }
        }
        return get(base, q, token)
    }

    private suspend inline fun <reified T> get(
        base: String,
        path: String,
        token: String?,
    ): T = withContext(Dispatchers.IO) {
        val req = Request.Builder()
            .url(join(base, path))
            .get()
            .apply { if (!token.isNullOrBlank()) header("Authorization", "Bearer $token") }
            .build()
        execute(req)
    }

    private suspend inline fun <reified T, reified B> put(
        base: String,
        path: String,
        body: B,
        token: String?,
    ): T = withContext(Dispatchers.IO) {
        val payload = json.encodeToString(body)
        val req = Request.Builder()
            .url(join(base, path))
            .put(payload.toRequestBody(JSON))
            .apply { if (!token.isNullOrBlank()) header("Authorization", "Bearer $token") }
            .build()
        execute(req)
    }

    private suspend inline fun <reified T, reified B> post(
        base: String,
        path: String,
        body: B,
        token: String?,
    ): T = withContext(Dispatchers.IO) {
        val payload = if (body is Unit) "{}" else json.encodeToString(body)
        val req = Request.Builder()
            .url(join(base, path))
            .post(payload.toRequestBody(JSON))
            .apply { if (!token.isNullOrBlank()) header("Authorization", "Bearer $token") }
            .build()
        execute(req)
    }

    private inline fun <reified T> execute(req: Request): T {
        val text = executeText(req)
        if (T::class == Unit::class) {
            @Suppress("UNCHECKED_CAST")
            return Unit as T
        }
        return json.decodeFromString(text)
    }

    private fun executeText(req: Request): String {
        http.newCall(req).execute().use { resp ->
            val text = resp.body?.string().orEmpty()
            if (!resp.isSuccessful) {
                throw ApiException(resp.code, text.ifBlank { resp.message })
            }
            return text
        }
    }

    companion object {
        private val JSON = "application/json; charset=utf-8".toMediaType()

        fun join(base: String, path: String): String {
            val b = base.trim().trimEnd('/')
            return if (path.startsWith("/")) "$b$path" else "$b/$path"
        }
    }
}
