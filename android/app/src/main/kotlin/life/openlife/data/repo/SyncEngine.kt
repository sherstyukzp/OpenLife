package life.openlife.data.repo

import android.util.Log
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import life.openlife.data.local.CursorDao
import life.openlife.data.local.SyncCursorEntity
import life.openlife.data.remote.OpenLifeClient
import life.openlife.data.remote.PushRecord
import life.openlife.data.remote.PushRequest
import life.openlife.data.session.SessionStore
import java.util.UUID

class SyncEngine(
    private val session: SessionStore,
    private val client: OpenLifeClient,
    private val hostProbe: HostProbe,
    private val taskRepository: TaskRepository,
    private val entityRepository: EntityRepository,
    private val messageRepository: MessageRepository,
    private val cursorDao: CursorDao,
    private val json: Json,
    private val modelStore: ModelStore? = null,
    private val scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.IO),
) {
    private val busy = MutableStateFlow(false)
    val isSyncing: StateFlow<Boolean> = busy.asStateFlow()
    private val lastError = MutableStateFlow<String?>(null)
    val error: StateFlow<String?> = lastError.asStateFlow()

    fun syncWhenReachable() {
        scope.launch { runSync() }
    }

    suspend fun runSync(): Boolean {
        if (busy.value) return false
        busy.value = true
        lastError.value = null
        return try {
            val snap = session.snapshot()
            val token = snap.accessToken
            if (token.isNullOrBlank()) {
                hostProbe.probe()
                return false
            }
            val base = hostProbe.probe() ?: run {
                lastError.value = "Хост недоступний"
                return false
            }
            push(base, token, snap.deviceId)
            pull(base, token)
            modelStore?.pull(base, token)
            true
        } catch (e: Exception) {
            Log.w(TAG, "sync failed", e)
            lastError.value = e.message ?: e.toString()
            false
        } finally {
            busy.value = false
        }
    }

    private suspend fun push(base: String, token: String, deviceId: String) {
        val pending = taskRepository.pendingMutations()
        if (pending.isEmpty()) return
        val batchId = UUID.randomUUID().toString()
        val records = pending.map { row ->
            val payload = json.parseToJsonElement(row.payloadJson)
            PushRecord(
                entityType = row.entityType,
                clientId = row.clientId,
                updatedAt = row.createdAt,
                isArchived = row.isArchived,
                version = row.version,
                baseVersion = row.baseVersion,
                deviceId = deviceId,
                mutationId = row.mutationId,
                payload = payload as? JsonObject ?: JsonObject(emptyMap()),
            )
        }
        val resp = client.push(
            base,
            token,
            PushRequest(deviceId = deviceId, mutationId = batchId, records = records),
        )
        resp.results.forEach { result ->
            val src = pending.find { it.clientId == result.clientId } ?: return@forEach
            when (result.status) {
                "accepted" -> when (src.entityType) {
                    "channel_message" -> messageRepository.markAccepted(
                        src.mutationId,
                        src.clientId,
                        result.serverVersion,
                    )
                    "task" -> taskRepository.markAccepted(
                        src.mutationId,
                        src.clientId,
                        result.serverVersion,
                    )
                    else -> entityRepository.markAccepted(
                        src.mutationId,
                        src.clientId,
                        result.serverVersion,
                    )
                }
                "conflicted" -> when (src.entityType) {
                    "channel_message" -> messageRepository.markConflicted(src.mutationId)
                    "task" -> taskRepository.markConflicted(src.mutationId)
                    else -> entityRepository.markConflicted(src.mutationId)
                }
                else -> Unit
            }
        }
        val cursor = cursorDao.get()?.sinceVersion ?: 0
        if (resp.syncVersion > cursor) {
            cursorDao.upsert(SyncCursorEntity(sinceVersion = resp.syncVersion))
        }
    }

    private suspend fun pull(base: String, token: String) {
        var since = cursorDao.get()?.sinceVersion ?: 0L
        var cursor: Long? = null
        do {
            val page = client.pull(base, token, since, cursor)
            page.records.forEach { rec ->
                when (rec.entityType) {
                    "task" -> taskRepository.applyPulledTask(
                        clientId = rec.clientId,
                        payload = rec.payload,
                        version = rec.version,
                        archived = rec.isArchived,
                    )
                    "channel_message" -> messageRepository.applyPulled(
                        clientId = rec.clientId,
                        payload = rec.payload,
                        version = rec.version,
                        archived = rec.isArchived,
                    )
                    "goal", "project", "habit", "note", "budget_book", "account",
                    "category", "transaction", "budget",
                    -> entityRepository.applyPulled(
                        clientId = rec.clientId,
                        entityType = rec.entityType,
                        payload = rec.payload,
                        version = rec.version,
                        archived = rec.isArchived,
                    )
                    else -> Unit
                }
            }
            since = page.syncVersion
            cursorDao.upsert(SyncCursorEntity(sinceVersion = since))
            cursor = page.nextCursor
        } while (page.hasMore && cursor != null)
    }

    companion object {
        private const val TAG = "OpenLifeSync"
    }
}
