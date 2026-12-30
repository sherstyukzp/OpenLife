package life.openlife.data.repo

import android.util.Log
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import life.openlife.data.remote.ModelRelease
import life.openlife.data.remote.OpenLifeClient
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.File
import java.security.MessageDigest
import java.util.UUID
import java.util.concurrent.TimeUnit

@Serializable
data class InstalledModel(
    val kind: String,
    val version: String,
    val files: Map<String, String> = emptyMap(),
)

object ModelCatalogDiff {
    fun jobs(remote: List<ModelRelease>, installed: List<InstalledModel>): List<ModelRelease> =
        remote.filter { it.latest }.filter { release ->
            val local = installed.find { it.kind == release.kind && it.version == release.version }
            local == null || release.files.any { file -> local.files[file.name] != file.sha256 }
        }
}

class ModelStore(
    private val root: File,
    private val json: Json,
    private val client: OpenLifeClient,
    private val onInstalled: (() -> Unit)? = null,
    private val http: OkHttpClient = OkHttpClient.Builder()
        .connectTimeout(4, TimeUnit.SECONDS)
        .readTimeout(10, TimeUnit.MINUTES)
        .writeTimeout(10, TimeUnit.MINUTES)
        .build(),
) {
    private val last = MutableStateFlow<String?>(null)
    val lastMessage: StateFlow<String?> = last.asStateFlow()
    private val pulling = MutableStateFlow(false)
    val isPulling: StateFlow<Boolean> = pulling.asStateFlow()
    private val local = MutableStateFlow(loadInstalled())
    val installed: StateFlow<List<InstalledModel>> = local.asStateFlow()

    suspend fun pull(base: String?, token: String?) = withContext(Dispatchers.IO) {
        if (pulling.value) return@withContext
        if (base.isNullOrBlank() || token.isNullOrBlank()) {
            last.value = "Спочатку увійдіть, щоб оновити моделі"
            return@withContext
        }
        pulling.value = true
        try {
            root.mkdirs()
            val catalog = client.listModels(base, token)
            val pending = ModelCatalogDiff.jobs(catalog.models, local.value)
            if (pending.isEmpty()) {
                last.value = if (catalog.models.isEmpty()) {
                    "На сервері ще немає моделей"
                } else {
                    "Моделі вже актуальні"
                }
                return@withContext
            }
            pending.forEach { release ->
                install(release, base, token)
                pruneOtherVersions(release)
            }
            local.value = loadInstalled()
            onInstalled?.invoke()
            last.value = "Оновлено моделей: ${pending.size}"
        } catch (e: Exception) {
            Log.w(TAG, "model pull failed", e)
            last.value = e.message ?: e.toString()
        } finally {
            pulling.value = false
        }
    }

    private fun install(release: ModelRelease, base: String, token: String) {
        val staging = File(root, "download-${UUID.randomUUID()}")
        staging.mkdirs()
        try {
            val hashes = mutableMapOf<String, String>()
            release.files.forEach { file ->
                val temp = File(staging, ".${file.name}.part")
                download(base, file.path, token, temp)
                val sha = sha256(temp)
                check(sha == file.sha256) { "Контрольна сума ${file.name} не збіглася" }
                val dest = File(staging, file.name)
                if (dest.exists()) dest.delete()
                check(temp.renameTo(dest)) { "не вдалося зберегти ${file.name}" }
                hashes[file.name] = sha
            }
            File(staging, RELEASE).writeText(
                json.encodeToString(InstalledModel(release.kind, release.version, hashes)),
            )
            val folder = File(File(root, release.kind), release.version)
            folder.parentFile?.mkdirs()
            if (folder.exists()) {
                folder.deleteRecursively()
            }
            check(staging.renameTo(folder)) { "не вдалося встановити ${release.version}" }
        } finally {
            if (staging.exists()) staging.deleteRecursively()
        }
    }

    private fun download(base: String, path: String, token: String, dest: File) {
        val req = Request.Builder()
            .url(OpenLifeClient.join(base, path))
            .header("Authorization", "Bearer $token")
            .get()
            .build()
        http.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) {
                throw IllegalStateException("HTTP ${resp.code}")
            }
            dest.outputStream().use { out ->
                resp.body?.byteStream()?.copyTo(out)
            }
        }
    }

    /** Drop stale command packs after sync; keep multiple voice roles side by side. */
    private fun pruneOtherVersions(release: ModelRelease) {
        if (release.kind != "command") return
        val kindDir = File(root, release.kind)
        if (!kindDir.isDirectory) return
        kindDir.listFiles()?.filter { it.isDirectory && it.name != release.version }?.forEach { stale ->
            stale.deleteRecursively()
        }
    }

    private fun loadInstalled(): List<InstalledModel> {
        if (!root.exists()) return emptyList()
        return root.listFiles().orEmpty()
            .filter { it.isDirectory && !it.name.startsWith("download-") }
            .flatMap { kindDir ->
                kindDir.listFiles().orEmpty().filter { it.isDirectory }.mapNotNull { versionDir ->
                    val file = File(versionDir, RELEASE)
                    if (!file.exists()) return@mapNotNull null
                    runCatching { json.decodeFromString<InstalledModel>(file.readText()) }.getOrNull()
                }
            }
    }

    companion object {
        private const val TAG = "ModelStore"
        private const val RELEASE = "release.json"

        fun sha256(file: File): String {
            val digest = MessageDigest.getInstance("SHA-256")
            file.inputStream().use { input ->
                val buf = ByteArray(1 shl 20)
                while (true) {
                    val n = input.read(buf)
                    if (n <= 0) break
                    digest.update(buf, 0, n)
                }
            }
            return digest.digest().joinToString("") { b -> "%02x".format(b) }
        }
    }
}
