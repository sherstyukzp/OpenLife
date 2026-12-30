package life.openlife.data.nlu

import ai.djl.huggingface.tokenizers.Encoding
import ai.djl.huggingface.tokenizers.HuggingFaceTokenizer
import ai.onnxruntime.OnnxTensor
import ai.onnxruntime.OrtEnvironment
import ai.onnxruntime.OrtSession
import android.util.Log
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import java.io.File
import java.nio.LongBuffer
import java.util.concurrent.atomic.AtomicReference

class NluEngine(
    private val modelsRoot: File,
    private val json: Json,
) {
    private val env = OrtEnvironment.getEnvironment()
    private val cached = AtomicReference<Loaded?>(null)

    private data class Loaded(
        val pack: CommandPackLocator.CommandPack,
        val tokenizer: HuggingFaceTokenizer,
        val session: OrtSession,
    )

    fun predict(text: String): NluResult? {
        val loaded = load() ?: return null
        return runCatching {
            predictLoaded(loaded, text.trim())
        }.getOrElse { err ->
            Log.w(TAG, "NLU predict failed", err)
            null
        }
    }

    fun invalidate() {
        cached.getAndSet(null)?.session?.close()
    }

    private fun load(): Loaded? {
        cached.get()?.let { return it }
        val pack = CommandPackLocator.findLatest(modelsRoot, json) ?: return null
        val tokenizerPath = File(pack.dir, "tokenizer.json")
        val modelPath = File(pack.dir, CommandPackLocator.MODEL_FILE)
        val tokenizer = HuggingFaceTokenizer.newInstance(tokenizerPath.toPath())
        val session = env.createSession(modelPath.absolutePath, OrtSession.SessionOptions())
        val loaded = Loaded(pack, tokenizer, session)
        cached.set(loaded)
        return loaded
    }

    private fun predictLoaded(loaded: Loaded, text: String): NluResult {
        if (text.isEmpty()) {
            return NluResult("unknown", 0f, JsonObject(emptyMap()))
        }
        val encoding: Encoding = loaded.tokenizer.encode(text)
        val inputIds = encoding.ids.map { it.toLong() }.toLongArray()
        val attention = encoding.attentionMask.map { it.toLong() }.toLongArray()
        val shape = longArrayOf(1, inputIds.size.toLong())

        OnnxTensor.createTensor(env, LongBuffer.wrap(inputIds), shape).use { inputTensor ->
        OnnxTensor.createTensor(env, LongBuffer.wrap(attention), shape).use { maskTensor ->
        val results = loaded.session.run(mapOf("input_ids" to inputTensor, "attention_mask" to maskTensor))
        results.use { out ->
                val intentArr = out.get("intent_logits").get().value as Array<*>
                val slotArr = out.get("slot_logits").get().value as Array<*>
                @Suppress("UNCHECKED_CAST")
                val intentLogits = (intentArr[0] as FloatArray)
                @Suppress("UNCHECKED_CAST")
                val slotLogits = (slotArr[0] as Array<FloatArray>)
                val (intentIdx, confidence) = softmaxArgmax(intentLogits)
                val intent = loaded.pack.labels.intents.getOrElse(intentIdx) { "intent_$intentIdx" }
                val nTags = loaded.pack.labels.tagCount
                val offsets = encoding.charTokenSpans.map { it.start to it.end }
                val tags = buildList {
                    for (t in slotLogits.indices) {
                        val row = slotLogits[t]
                        var bestTag = 0
                        var best = Float.NEGATIVE_INFINITY
                        for (c in 0 until minOf(nTags, row.size)) {
                            if (row[c] > best) {
                                best = row[c]
                                bestTag = c
                            }
                        }
                        add(loaded.pack.labels.tags.getOrElse(bestTag) { "O" })
                    }
                }
                val slots = slotsFromTags(text, offsets, tags)
                return NluResult(intent, confidence, slots)
            }
        }
        }
    }

    companion object {
        private const val TAG = "NluEngine"
    }
}