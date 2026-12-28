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

@Database(
    entities = [TaskEntity::class, PendingMutationEntity::class, SyncCursorEntity::class],
    version = 1,
    exportSchema = false,
)
abstract class OpenLifeDatabase : RoomDatabase() {
    abstract fun taskDao(): TaskDao
    abstract fun mutationDao(): MutationDao
    abstract fun cursorDao(): CursorDao
}
