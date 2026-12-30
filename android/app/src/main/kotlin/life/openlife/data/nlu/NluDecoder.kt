package life.openlife.data.nlu

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlin.math.exp

data class NluResult(
    val intent: String,
    val confidence: Float,
    val slots: JsonObject,
)

fun softmaxArgmax(logits: FloatArray): Pair<Int, Float> {
    if (logits.isEmpty()) return 0 to 0f
    val max = logits.max()
  val exps = logits.map { exp((it - max).toDouble()).toFloat() }
    val sum = exps.sum()
    var best = 0
    var bestP = 0f
    exps.forEachIndexed { i, p ->
        val prob = p / sum
        if (prob > bestP) {
            bestP = prob
            best = i
        }
    }
    return best to bestP
}

fun slotsFromTags(
    text: String,
    offsets: List<Pair<Int, Int>>,
    tags: List<String>,
): JsonObject {
    val slots = mutableMapOf<String, JsonElement>()
    var cur: String? = null
    var start = 0
    var end = 0

    fun flush(slot: String) {
        val value = text.substring(start, end).trim()
        when (slot) {
            "REF_POINT", "TIME" -> {
                val existing = slots[slot]
                val list: MutableList<JsonElement> = when (existing) {
                    is JsonArray -> existing.toMutableList()
                    is JsonPrimitive -> mutableListOf(existing)
                    else -> mutableListOf()
                }
                list.add(JsonPrimitive(value))
                slots[slot] = JsonArray(list)
            }
            else -> slots[slot] = JsonPrimitive(value)
        }
    }

    for (i in offsets.indices) {
        val (a, b) = offsets[i]
        if (a == b) continue
        val tag = tags.getOrElse(i) { "O" }
        val slotName = when {
            tag == "O" -> null
            tag.startsWith("B-") -> tag.removePrefix("B-")
            tag.startsWith("I-") -> tag.removePrefix("I-")
            else -> null
        }
        val continues = slotName != null && cur == slotName && !tag.startsWith("B-")
        if (continues) {
            end = b
            continue
        }
        cur?.let { flush(it) }
        cur = slotName
        start = a
        end = b
    }
    cur?.let { flush(it) }
    return JsonObject(slots)
}

fun nluResultToJson(result: NluResult): JsonObject = buildJsonObject {
    put("intent", result.intent)
    put("confidence", result.confidence)
    put("slots", result.slots)
}