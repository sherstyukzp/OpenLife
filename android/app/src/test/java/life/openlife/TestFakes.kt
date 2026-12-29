package life.openlife

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.map
import life.openlife.data.local.LifeEntityDao
import life.openlife.data.local.LifeEntityRow
import life.openlife.data.local.MutationDao
import life.openlife.data.local.PendingMutationEntity
import life.openlife.data.local.TaskDao
import life.openlife.data.local.TaskEntity

internal class MemTaskDao : TaskDao {
    private val rows = MutableStateFlow<Map<String, TaskEntity>>(emptyMap())
    override fun observeActive(): Flow<List<TaskEntity>> =
        rows.map { it.values.filter { row -> !row.isArchived }.toList() }
    override suspend fun listActive(): List<TaskEntity> =
        rows.value.values.filter { !it.isArchived }
    override suspend fun get(clientId: String): TaskEntity? = rows.value[clientId]
    override suspend fun upsert(task: TaskEntity) {
        rows.value = rows.value + (task.clientId to task)
    }
    override suspend fun delete(clientId: String) {
        rows.value = rows.value - clientId
    }
}

internal class MemMutationDao : MutationDao {
    private val rows = MutableStateFlow<Map<String, PendingMutationEntity>>(emptyMap())
    override fun observeAll(): Flow<List<PendingMutationEntity>> = rows.map { it.values.toList() }
    override suspend fun listPending(): List<PendingMutationEntity> =
        rows.value.values.filter { it.status == "pending" }
    override fun observePendingClientIds(): Flow<List<String>> =
        rows.map { it.values.map { row -> row.clientId } }
    override suspend fun upsert(mutation: PendingMutationEntity) {
        rows.value = rows.value + (mutation.mutationId to mutation)
    }
    override suspend fun delete(id: String) {
        rows.value = rows.value - id
    }
    override suspend fun setStatus(id: String, status: String) {
        val current = rows.value[id] ?: return
        rows.value = rows.value + (id to current.copy(status = status))
    }
}

internal class MemLifeDao : LifeEntityDao {
    private val rows = MutableStateFlow<Map<String, LifeEntityRow>>(emptyMap())
    override suspend fun listActive(): List<LifeEntityRow> =
        rows.value.values.filter { !it.isArchived }
    override suspend fun listByType(type: String): List<LifeEntityRow> =
        rows.value.values.filter { !it.isArchived && it.entityType == type }
    override suspend fun get(clientId: String): LifeEntityRow? = rows.value[clientId]
    override suspend fun upsert(row: LifeEntityRow) {
        rows.value = rows.value + (row.clientId to row)
    }
    override suspend fun delete(clientId: String) {
        rows.value = rows.value - clientId
    }
}
