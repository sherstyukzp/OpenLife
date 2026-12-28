package life.openlife

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.test.runTest
import life.openlife.data.local.ChannelDao
import life.openlife.data.local.ChannelEntity
import life.openlife.data.local.ChannelFolderDao
import life.openlife.data.local.ChannelFolderEntity
import life.openlife.data.repo.ChannelRepository
import life.openlife.data.repo.DEFAULT_CHANNEL_ID
import life.openlife.data.repo.DEFAULT_CHANNEL_NAME
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ChannelRepositoryTest {
    @Test
    fun ensureDefaultsCreatesUseChannel() = runTest {
        val repo = ChannelRepository(FakeChannelFolderDao(), FakeChannelDao())
        repo.ensureDefaults()
        val state = repo.observeDrawer().first()
        assertEquals(DEFAULT_CHANNEL_ID, state.defaultChannel.id)
        assertEquals(DEFAULT_CHANNEL_NAME, state.defaultChannel.name)
        assertEquals(DEFAULT_CHANNEL_ID, state.selectedChannelId)
        assertTrue(state.folders.isEmpty())
    }

    @Test
    fun createChannelGroupsUnderFolder() = runTest {
        val repo = ChannelRepository(FakeChannelFolderDao(), FakeChannelDao())
        repo.ensureDefaults()
        repo.createChannel(name = "дім", folderName = "Проєкти", description = "Особисті задачі")
        repo.createChannel(name = "робота", folderName = "Проєкти")
        val state = repo.observeDrawer().first()
        assertEquals(1, state.folders.size)
        assertEquals("Проєкти", state.folders.single().name)
        assertTrue(state.folders.single().expanded)
        assertEquals(listOf("дім", "робота"), state.folders.single().channels.map { it.name })
        assertEquals(DEFAULT_CHANNEL_NAME, state.defaultChannel.name)
    }

    @Test
    fun updateAndDeleteChannel() = runTest {
        val repo = ChannelRepository(FakeChannelFolderDao(), FakeChannelDao())
        repo.ensureDefaults()
        val id = repo.createChannel(name = "дім", folderName = "Проєкти")
        repo.updateChannel(id, name = "хата", folderName = "Проєкти", description = "особисте")
        var state = repo.observeDrawer().first()
        val updated = state.folders.single().channels.single()
        assertEquals("хата", updated.name)
        assertEquals("особисте", updated.description)
        repo.deleteChannel(id)
        state = repo.observeDrawer().first()
        assertTrue(state.folders.single().channels.isEmpty())
        assertEquals(DEFAULT_CHANNEL_ID, state.selectedChannelId)
    }

    @Test
    fun cannotDeleteDefaultChannel() = runTest {
        val repo = ChannelRepository(FakeChannelFolderDao(), FakeChannelDao())
        repo.ensureDefaults()
        repo.deleteChannel(DEFAULT_CHANNEL_ID)
        val state = repo.observeDrawer().first()
        assertEquals(DEFAULT_CHANNEL_NAME, state.defaultChannel.name)
        assertEquals(DEFAULT_CHANNEL_ID, state.selectedChannelId)
    }
}

private class FakeChannelFolderDao : ChannelFolderDao {
    private val rows = MutableStateFlow<Map<String, ChannelFolderEntity>>(emptyMap())

    override fun observeAll(): Flow<List<ChannelFolderEntity>> =
        rows.map { it.values.sortedBy { row -> row.sortOrder } }

    override suspend fun listAll(): List<ChannelFolderEntity> =
        rows.value.values.sortedBy { it.sortOrder }

    override suspend fun get(id: String): ChannelFolderEntity? = rows.value[id]

    override suspend fun upsert(folder: ChannelFolderEntity) {
        rows.value = rows.value + (folder.id to folder)
    }
}

private class FakeChannelDao : ChannelDao {
    private val rows = MutableStateFlow<Map<String, ChannelEntity>>(emptyMap())

    override fun observeAll(): Flow<List<ChannelEntity>> =
        rows.map { it.values.sortedBy { row -> row.sortOrder } }

    override suspend fun get(id: String): ChannelEntity? = rows.value[id]

    override suspend fun getDefault(): ChannelEntity? =
        rows.value.values.firstOrNull { it.isDefault }

    override suspend fun countInFolder(folderId: String): Int =
        rows.value.values.count { it.folderId == folderId }

    override suspend fun upsert(channel: ChannelEntity) {
        rows.value = rows.value + (channel.id to channel)
    }

    override suspend fun delete(id: String) {
        val current = rows.value[id] ?: return
        if (current.isDefault) return
        rows.value = rows.value - id
    }
}
