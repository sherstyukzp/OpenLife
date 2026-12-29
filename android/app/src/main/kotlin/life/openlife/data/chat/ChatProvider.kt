package life.openlife.data.chat

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import life.openlife.data.session.OwnProviderKind
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody

class ChatProvider(
    private val http: OkHttpClient,
    private val json: Json,
) {
    suspend fun complete(
        kind: OwnProviderKind,
        baseUrl: String,
        apiKey: String,
        model: String,
        messages: List<Pair<String, String>>,
    ): String = withContext(Dispatchers.IO) {
        if (kind == OwnProviderKind.Anthropic) {
            anthropic(baseUrl, apiKey, model, messages)
        } else {
            openAi(baseUrl, apiKey, model, messages)
        }
    }

    private fun openAi(
        baseUrl: String,
        apiKey: String,
        model: String,
        messages: List<Pair<String, String>>,
    ): String {
        val root = normalize(baseUrl.ifBlank { "https://api.openai.com/v1" })
        val body = OpenAiRequest(
            model = model.ifBlank { "gpt-4o-mini" },
            temperature = 0.2,
            messages = messages.map { OpenAiMessage(it.first, it.second) },
        )
        val req = Request.Builder()
            .url("$root/chat/completions")
            .post(json.encodeToString(body).toRequestBody(JSON))
            .header("Authorization", "Bearer $apiKey")
            .build()
        http.newCall(req).execute().use { resp ->
            val text = resp.body?.string().orEmpty()
            if (!resp.isSuccessful) error("Провайдер LLM ${resp.code}")
            val parsed = json.parseToJsonElement(text).jsonObject
            return parsed["choices"]
                ?.jsonArray
                ?.firstOrNull()
                ?.jsonObject
                ?.get("message")
                ?.jsonObject
                ?.get("content")
                ?.jsonPrimitive
                ?.content
                ?.takeIf { it.isNotBlank() }
                ?: error("empty provider reply")
        }
    }

    private fun anthropic(
        baseUrl: String,
        apiKey: String,
        model: String,
        messages: List<Pair<String, String>>,
    ): String {
        val root = normalize(baseUrl.ifBlank { "https://api.anthropic.com" })
        val system = messages.firstOrNull { it.first == "system" }?.second
        val rest = messages.filter { it.first != "system" }
        val payload = org.json.JSONObject()
            .put("model", model.ifBlank { "claude-sonnet-4-5" })
            .put("max_tokens", 512)
            .put(
                "messages",
                org.json.JSONArray().apply {
                    rest.forEach { put(org.json.JSONObject().put("role", it.first).put("content", it.second)) }
                },
            )
        if (!system.isNullOrBlank()) payload.put("system", system)
        val req = Request.Builder()
            .url("$root/v1/messages")
            .post(payload.toString().toRequestBody(JSON))
            .header("x-api-key", apiKey)
            .header("anthropic-version", "2023-06-01")
            .build()
        http.newCall(req).execute().use { resp ->
            val text = resp.body?.string().orEmpty()
            if (!resp.isSuccessful) error("Провайдер LLM ${resp.code}")
            val parsed = org.json.JSONObject(text)
            return parsed.optJSONArray("content")
                ?.optJSONObject(0)
                ?.optString("text")
                ?.takeIf { it.isNotBlank() }
                ?: error("empty provider reply")
        }
    }

    companion object {
        private val JSON = "application/json; charset=utf-8".toMediaType()
        const val SYSTEM_PROMPT =
            """Ти асистент OpenLife. Відповідай українською, коротко.
CRUD сутностей роби через JSON-блок:
```openlife
{"reply":"...","actions":[{"op":"create_goal","name":"..."}]}
```
op: create|update|delete|list + _task|_goal|_project|_habit|_note|_book|_account|_category|_transaction|_budget,
complete_task, log_habit.
Або {"op":"create","entity":"goal","name":"..."}.
Інференс на клієнті. Сервер OpenLife лише зберігає дані."""

        fun normalize(value: String): String {
            var text = value.trim()
            while (text.endsWith("/")) text = text.dropLast(1)
            return text
        }
    }
}

@Serializable
private data class OpenAiRequest(
    val model: String,
    val temperature: Double,
    val messages: List<OpenAiMessage>,
)

@Serializable
private data class OpenAiMessage(
    val role: String,
    val content: String,
)
