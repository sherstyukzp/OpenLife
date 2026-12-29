package life.openlife.data.local

import androidx.room.Dao
import androidx.room.Database
import androidx.room.Entity
import androidx.room.Insert
import androidx.room.OnConflictStrategy
import androidx.room.PrimaryKey
import androidx.room.Query
import androidx.room.RoomDatabase
import kotlinx.coroutines.flow.Flow

@Entity(tableName = "tasks")
data class TaskEntity(
    @PrimaryKey val clientId: String,
    val title: String,
    val notes: String?,
    val priority: Long,
    val dueDate: String?,
    val scheduledDate: String?,
    val startTime: String?,
    val endTime: String?,
    val completedAt: String?,
    val isInbox: Boolean,
    val sortOrder: Long,
    val isArchived: Boolean,
    val projectClientId: String?,
    val goalClientId: String?,
    val version: Long,
    val baseVersion: Long,
    val createdAt: String,
    val updatedAt: String,
)

@Entity(tableName = "pending_mutations")
data class PendingMutationEntity(
    @PrimaryKey val mutationId: String,
    val entityType: String,
    val clientId: String,
    val payloadJson: String,
    val version: Long,
    val baseVersion: Long,
    val isArchived: Boolean,
    val createdAt: String,
    val status: String,
)

@Entity(tableName = "sync_cursor")
data class SyncCursorEntity(
    @PrimaryKey val id: Int = 1,
    val sinceVersion: Long,
)

@Entity(tableName = "channel_folders")
data class ChannelFolderEntity(
    @PrimaryKey val id: String,
    val name: String,
    val expanded: Boolean,
    val sortOrder: Long,
)

@Entity(tableName = "channels")
data class ChannelEntity(
    @PrimaryKey val id: String,
    val name: String,
    val description: String?,
    val folderId: String?,
    val icon: String,
    val isDefault: Boolean,
    val sortOrder: Long,
)

@Dao
interface TaskDao {
    @Query(
        "SELECT * FROM tasks WHERE isArchived = 0 ORDER BY sortOrder, createdAt",
    )
    fun observeActive(): Flow<List<TaskEntity>>

    @Query(
        "SELECT * FROM tasks WHERE isArchived = 0 ORDER BY sortOrder, createdAt",
    )
    suspend fun listActive(): List<TaskEntity>

    @Query("SELECT * FROM tasks WHERE clientId = :clientId")
    suspend fun get(clientId: String): TaskEntity?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsert(task: TaskEntity)

    @Query("DELETE FROM tasks WHERE clientId = :clientId")
    suspend fun delete(clientId: String)
}

@Dao
interface MutationDao {
    @Query("SELECT * FROM pending_mutations ORDER BY createdAt")
    fun observeAll(): Flow<List<PendingMutationEntity>>

    @Query("SELECT * FROM pending_mutations WHERE status = 'pending' ORDER BY createdAt")
    suspend fun listPending(): List<PendingMutationEntity>

    @Query("SELECT clientId FROM pending_mutations")
    fun observePendingClientIds(): Flow<List<String>>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsert(mutation: PendingMutationEntity)

    @Query("DELETE FROM pending_mutations WHERE mutationId = :id")
    suspend fun delete(id: String)

    @Query("UPDATE pending_mutations SET status = :status WHERE mutationId = :id")
    suspend fun setStatus(id: String, status: String)
}

@Dao
interface CursorDao {
    @Query("SELECT * FROM sync_cursor WHERE id = 1")
    suspend fun get(): SyncCursorEntity?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsert(cursor: SyncCursorEntity)
}

@Dao
interface ChannelFolderDao {
    @Query("SELECT * FROM channel_folders ORDER BY sortOrder, name")
    fun observeAll(): Flow<List<ChannelFolderEntity>>

    @Query("SELECT * FROM channel_folders ORDER BY sortOrder, name")
    suspend fun listAll(): List<ChannelFolderEntity>

    @Query("SELECT * FROM channel_folders WHERE id = :id")
    suspend fun get(id: String): ChannelFolderEntity?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsert(folder: ChannelFolderEntity)
}

@Dao
interface ChannelDao {
    @Query("SELECT * FROM channels ORDER BY sortOrder, name")
    fun observeAll(): Flow<List<ChannelEntity>>

    @Query("SELECT * FROM channels WHERE id = :id")
    suspend fun get(id: String): ChannelEntity?

    @Query("SELECT * FROM channels WHERE isDefault = 1 LIMIT 1")
    suspend fun getDefault(): ChannelEntity?

    @Query("SELECT COUNT(*) FROM channels WHERE folderId = :folderId")
    suspend fun countInFolder(folderId: String): Int

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsert(channel: ChannelEntity)

    @Query("DELETE FROM channels WHERE id = :id AND isDefault = 0")
    suspend fun delete(id: String)
}

@Entity(tableName = "life_entities")
data class LifeEntityRow(
    @PrimaryKey val clientId: String,
    val entityType: String,
    val name: String,
    val payloadJson: String,
    val isArchived: Boolean,
    val version: Long,
    val baseVersion: Long,
    val createdAt: String,
    val updatedAt: String,
)

@Dao
interface LifeEntityDao {
    @Query("SELECT * FROM life_entities WHERE isArchived = 0 ORDER BY createdAt")
    suspend fun listActive(): List<LifeEntityRow>

    @Query("SELECT * FROM life_entities WHERE entityType = :type AND isArchived = 0 ORDER BY createdAt")
    suspend fun listByType(type: String): List<LifeEntityRow>

    @Query("SELECT * FROM life_entities WHERE clientId = :clientId")
    suspend fun get(clientId: String): LifeEntityRow?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsert(row: LifeEntityRow)

    @Query("DELETE FROM life_entities WHERE clientId = :clientId")
    suspend fun delete(clientId: String)
}

@Entity(tableName = "channel_messages")
data class ChannelMessageEntity(
    @PrimaryKey val clientId: String,
    val channelClientId: String,
    val role: String,
    val body: String,
    val version: Long,
    val baseVersion: Long,
    val createdAt: String,
    val updatedAt: String,
)

@Dao
interface ChannelMessageDao {
    @Query(
        "SELECT * FROM channel_messages WHERE channelClientId = :channelId ORDER BY createdAt",
    )
    fun observeInChannel(channelId: String): Flow<List<ChannelMessageEntity>>

    @Query("SELECT * FROM channel_messages WHERE clientId = :clientId")
    suspend fun get(clientId: String): ChannelMessageEntity?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsert(message: ChannelMessageEntity)

    @Query("DELETE FROM channel_messages WHERE clientId = :clientId")
    suspend fun delete(clientId: String)

    @Query("DELETE FROM channel_messages WHERE channelClientId = :channelId")
    suspend fun deleteForChannel(channelId: String)
}

@Database(
    entities = [
        TaskEntity::class,
        PendingMutationEntity::class,
        SyncCursorEntity::class,
        ChannelFolderEntity::class,
        ChannelEntity::class,
        ChannelMessageEntity::class,
        LifeEntityRow::class,
    ],
    version = 4,
    exportSchema = false,
)
abstract class OpenLifeDatabase : RoomDatabase() {
    abstract fun taskDao(): TaskDao
    abstract fun mutationDao(): MutationDao
    abstract fun cursorDao(): CursorDao
    abstract fun channelFolderDao(): ChannelFolderDao
    abstract fun channelDao(): ChannelDao
    abstract fun channelMessageDao(): ChannelMessageDao
    abstract fun lifeEntityDao(): LifeEntityDao
}
