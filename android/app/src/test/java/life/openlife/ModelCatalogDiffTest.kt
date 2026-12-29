package life.openlife

import life.openlife.data.remote.ModelFile
import life.openlife.data.remote.ModelRelease
import life.openlife.data.repo.InstalledModel
import life.openlife.data.repo.ModelCatalogDiff
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ModelCatalogDiffTest {
    @Test
    fun downloadsLatestWhenMissingLocally() {
        val remote = listOf(
            ModelRelease(
                kind = "command",
                version = "old",
                latest = false,
                files = listOf(ModelFile("nlu.int8.onnx", 3, "aaa", "/v1/models/command/old/nlu.int8.onnx")),
            ),
            ModelRelease(
                kind = "command",
                version = "light_2026.12.29",
                latest = true,
                files = listOf(ModelFile("nlu.int8.onnx", 4, "bbb", "/v1/models/command/light_2026.12.29/nlu.int8.onnx")),
            ),
        )
        val jobs = ModelCatalogDiff.jobs(remote, emptyList())
        assertEquals(listOf("light_2026.12.29"), jobs.map { it.version })
    }

    @Test
    fun skipsMatchingChecksum() {
        val remote = listOf(
            ModelRelease(
                kind = "command",
                version = "v1",
                latest = true,
                files = listOf(ModelFile("nlu.int8.onnx", 4, "bbb", "/x")),
            ),
        )
        val installed = listOf(
            InstalledModel("command", "v1", mapOf("nlu.int8.onnx" to "bbb")),
        )
        assertTrue(ModelCatalogDiff.jobs(remote, installed).isEmpty())
    }

    @Test
    fun redownloadsWhenHashDiffers() {
        val remote = listOf(
            ModelRelease(
                kind = "voice",
                version = "parakeet_2026.12.29",
                latest = true,
                files = listOf(ModelFile("model.zip", 8, "new", "/v1/models/voice/parakeet_2026.12.29/model.zip")),
            ),
        )
        val installed = listOf(
            InstalledModel("voice", "parakeet_2026.12.29", mapOf("model.zip" to "old")),
        )
        assertEquals(listOf("parakeet_2026.12.29"), ModelCatalogDiff.jobs(remote, installed).map { it.version })
    }
}
