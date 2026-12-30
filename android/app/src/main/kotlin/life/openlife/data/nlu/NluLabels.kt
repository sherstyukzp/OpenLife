package life.openlife.data.nlu

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class NluLabels(
    val intents: List<String>,
    val tags: List<String>,
    val terms: List<String> = emptyList(),
) {
    val tagCount: Int get() = tags.size

    companion object {
        fun parse(json: Json, raw: String): NluLabels = json.decodeFromString(raw)
    }
}