package life.openlife.data.nlu

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import java.io.File

object CommandPackLocator {
    const val MODEL_FILE = "nlu.int8.onnx"
    const val LABELS_FILE = "labels.json"
    const val LINEAGE_FILE = "lineage.json"

    data class CommandPack(
        val version: String,
        val format: Int,
        val dir: File,
        val labels: NluLabels,
    )

    @Serializable
    private data class Lineage(val format: Int? = null, val app: String? = null)

    private fun lineageAppOk(dir: File, json: Json): Boolean {
        val lineage = File(dir, LINEAGE_FILE)
        if (!lineage.isFile) return true
        return runCatching {
            val parsed = json.decodeFromString<Lineage>(lineage.readText())
            parsed.app?.let { it == "openlife" } ?: true
        }.getOrDefault(true)
    }

    fun findLatest(root: File, json: Json): CommandPack? {
        val commandRoot = File(root, "command")
        if (!commandRoot.isDirectory) return null
        val versionDir = commandRoot.listFiles()
            ?.filter { it.isDirectory && lineageAppOk(it, json) }
            ?.maxByOrNull { it.name }
            ?: return null
        return loadDir(versionDir, json)
    }

    fun loadDir(versionDir: File, json: Json): CommandPack? {
        val onnx = File(versionDir, MODEL_FILE)
        val labelsFile = File(versionDir, LABELS_FILE)
        if (!onnx.isFile || !labelsFile.isFile) return null
        val format = readFormat(versionDir, json)
        if (format != 7) return null
        val labels = NluLabels.parse(json, labelsFile.readText())
        return CommandPack(
            version = versionDir.name,
            format = format,
            dir = versionDir,
            labels = labels,
        )
    }

    private fun readFormat(dir: File, json: Json): Int {
        val lineage = File(dir, LINEAGE_FILE)
        if (lineage.isFile) {
            runCatching {
                val parsed = json.decodeFromString<Lineage>(lineage.readText())
                parsed.format?.let { return it }
            }
        }
        return 7
    }
}