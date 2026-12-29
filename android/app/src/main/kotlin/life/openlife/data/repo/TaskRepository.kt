package life.openlife.data.repo

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive
import life.openlife.data.local.MutationDao
import life.openlife.data.local.PendingMutationEntity
import life.openlife.data.local.TaskDao
import life.openlife.data.local.TaskEntity
import java.time.Instant
import java.util.UUID

data class LocalTask(
    val clientId: String,
    val title: String,
    val notes: String?,
    val completedAt: String?,
    val isInbox: Boolean,
    val pending: Boolean,
    val conflicted: Boolean,
    val version: Long,
    val baseVersion: Long,
    val createdAt: String,
    val updatedAt: String,
)

class TaskRepository(
    private val taskDao: TaskDao,
    private val mutationDao: MutationDao,
    private val json: Json,
) {
    fun observeTasks(): Flow<List<LocalTask>> = combine(
        taskDao.observeActive(),
        mutationDao.observeAll(),
    ) { tasks, mutations ->
        val pendingIds = mutations.filter { it.status == "pending" }.map { it.clientId }.toSet()
        val conflictedIds = mutations.filter { it.status == "conflicted" }.map { it.clientId }.toSet()
        tasks.map { row ->
            LocalTask(
                clientId = row.clientId,
                title = row.title,
                notes = row.notes,
                completedAt = row.completedAt,
                isInbox = row.isInbox,
                pending = row.clientId in pendingIds,
                conflicted = row.clientId in conflictedIds,
                version = row.version,
                baseVersion = row.baseVersion,
                createdAt = row.createdAt,
                updatedAt = row.updatedAt,
            )
        }
    }

    suspend fun createTask(title: String): TaskEntity {
        val now = Instant.now().toString()
        val clientId = UUID.randomUUID().toString()
        val mutationId = UUID.randomUUID().toString()
        val entity = TaskEntity(
            clientId = clientId,
            title = title,
            notes = null,
            priority = 0,
            dueDate = null,
            scheduledDate = null,
            startTime = null,
            endTime = null,
            completedAt = null,
            isInbox = true,
            sortOrder = 0,
            isArchived = false,
            projectClientId = null,
            goalClientId = null,
            version = 1,
            baseVersion = 0,
            createdAt = now,
            updatedAt = now,
        )
        val payload = taskPayload(entity)
        taskDao.upsert(entity)
        mutationDao.upsert(
            PendingMutationEntity(
                mutationId = mutationId,
                entityType = "task",
                clientId = clientId,
                payloadJson = payload.toString(),
                version = 1,
                baseVersion = 0,
                isArchived = false,
                createdAt = now,
                status = "pending",
            ),
        )
        return entity
    }

    suspend fun listActive(): List<LocalTask> {
        val pendingIds = mutationDao.listPending().map { it.clientId }.toSet()
        return taskDao.listActive().map { row ->
            LocalTask(
                clientId = row.clientId,
                title = row.title,
                notes = row.notes,
                completedAt = row.completedAt,
                isInbox = row.isInbox,
                pending = row.clientId in pendingIds,
                conflicted = false,
                version = row.version,
                baseVersion = row.baseVersion,
                createdAt = row.createdAt,
                updatedAt = row.updatedAt,
            )
        }
    }

    suspend fun deleteTask(clientId: String) {
        val current = taskDao.get(clientId) ?: return
        val now = Instant.now().toString()
        taskDao.delete(clientId)
        mutationDao.upsert(
            PendingMutationEntity(
                mutationId = UUID.randomUUID().toString(),
                entityType = "task",
                clientId = clientId,
                payloadJson = taskPayload(current).toString(),
                version = current.version + 1,
                baseVersion = current.baseVersion,
                isArchived = true,
                createdAt = now,
                status = "pending",
            ),
        )
    }

    suspend fun updateTitle(clientId: String, title: String) {
        val current = taskDao.get(clientId) ?: return
        val now = Instant.now().toString()
        val updated = current.copy(
            title = title,
            version = current.version + 1,
            updatedAt = now,
        )
        taskDao.upsert(updated)
        mutationDao.upsert(
            PendingMutationEntity(
                mutationId = UUID.randomUUID().toString(),
                entityType = "task",
                clientId = clientId,
                payloadJson = taskPayload(updated).toString(),
                version = updated.version,
                baseVersion = current.baseVersion,
                isArchived = false,
                createdAt = now,
                status = "pending",
            ),
        )
    }

    suspend fun setCompleted(clientId: String, completed: Boolean) {
        val current = taskDao.get(clientId) ?: return
        val now = Instant.now().toString()
        val updated = current.copy(
            completedAt = if (completed) now else null,
            version = current.version + 1,
            updatedAt = now,
        )
        val mutationId = UUID.randomUUID().toString()
        taskDao.upsert(updated)
        mutationDao.upsert(
            PendingMutationEntity(
                mutationId = mutationId,
                entityType = "task",
                clientId = clientId,
                payloadJson = taskPayload(updated).toString(),
                version = updated.version,
                baseVersion = current.baseVersion,
                isArchived = false,
                createdAt = now,
                status = "pending",
            ),
        )
    }

    suspend fun pendingMutations() = mutationDao.listPending()

    suspend fun markAccepted(mutationId: String, clientId: String, serverVersion: Long) {
        val row = taskDao.get(clientId)
        if (row != null) {
            taskDao.upsert(
                row.copy(
                    version = serverVersion,
                    baseVersion = serverVersion,
                ),
            )
        }
        mutationDao.delete(mutationId)
    }

    suspend fun markConflicted(mutationId: String) {
        mutationDao.setStatus(mutationId, "conflicted")
    }

    suspend fun applyPulledTask(clientId: String, payload: JsonObject, version: Long, archived: Boolean) {
        if (archived) {
            val existing = taskDao.get(clientId)
            if (existing != null) {
                taskDao.upsert(existing.copy(isArchived = true, version = version, baseVersion = version))
            }
            return
        }
        val title = payload["title"]?.jsonPrimitive?.contentOrNull
            ?: payload["name"]?.jsonPrimitive?.contentOrNull
            ?: return
        val now = Instant.now().toString()
        val existing = taskDao.get(clientId)
        val entity = TaskEntity(
            clientId = clientId,
            title = title,
            notes = payload.str("notes"),
            priority = payload.long("priority") ?: 0,
            dueDate = payload.str("due_date"),
            scheduledDate = payload.str("scheduled_date"),
            startTime = payload.str("start_time"),
            endTime = payload.str("end_time"),
            completedAt = payload.str("completed_at"),
            isInbox = payload.bool("is_inbox") ?: true,
            sortOrder = payload.long("sort_order") ?: 0,
            isArchived = false,
            projectClientId = payload.str("project_client_id"),
            goalClientId = payload.str("goal_client_id"),
            version = version,
            baseVersion = version,
            createdAt = payload.str("created_at") ?: existing?.createdAt ?: now,
            updatedAt = payload.str("updated_at") ?: now,
        )
        taskDao.upsert(entity)
    }

    fun taskPayload(entity: TaskEntity): JsonObject = buildJsonObject {
        put("title", JsonPrimitive(entity.title))
        entity.notes?.let { put("notes", JsonPrimitive(it)) }
        put("priority", JsonPrimitive(entity.priority))
        entity.dueDate?.let { put("due_date", JsonPrimitive(it)) }
        entity.scheduledDate?.let { put("scheduled_date", JsonPrimitive(it)) }
        entity.startTime?.let { put("start_time", JsonPrimitive(it)) }
        entity.endTime?.let { put("end_time", JsonPrimitive(it)) }
        put("is_inbox", JsonPrimitive(entity.isInbox))
        put("sort_order", JsonPrimitive(entity.sortOrder))
        entity.projectClientId?.let { put("project_client_id", JsonPrimitive(it)) }
        entity.goalClientId?.let { put("goal_client_id", JsonPrimitive(it)) }
        entity.completedAt?.let { put("completed_at", JsonPrimitive(it)) }
    }

    private fun JsonObject.str(key: String): String? =
        this[key]?.jsonPrimitive?.contentOrNull

    private fun JsonObject.bool(key: String): Boolean? =
        this[key]?.jsonPrimitive?.contentOrNull?.toBooleanStrictOrNull()

    private fun JsonObject.long(key: String): Long? =
        this[key]?.jsonPrimitive?.contentOrNull?.toLongOrNull()
}
