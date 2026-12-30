package life.openlife.data.repo

import java.time.Instant
import java.util.UUID
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive
import life.openlife.data.chat.ChatAction
import life.openlife.data.chat.ChatCatalog
import life.openlife.data.chat.ChatEntityKind
import life.openlife.data.chat.ChatIntent
import life.openlife.data.chat.ChatNamedItem
import life.openlife.data.chat.ChatVerb
import life.openlife.data.local.LifeEntityDao
import life.openlife.data.local.LifeEntityRow
import life.openlife.data.local.MutationDao
import life.openlife.data.local.PendingMutationEntity

class EntityRepository(
    private val dao: LifeEntityDao,
    private val mutationDao: MutationDao,
    private val tasks: TaskRepository,
    private val json: Json,
) {
    suspend fun catalog(): ChatCatalog {
        val taskItems = tasks.listActive().map {
            ChatNamedItem(
                entity = ChatEntityKind.Task,
                clientId = it.clientId,
                name = it.title,
                extra = mapOf("completed" to if (it.completedAt == null) "false" else "true"),
            )
        }
        val others = dao.listActive().mapNotNull { row ->
            val kind = ChatEntityKind.fromWire(row.entityType) ?: return@mapNotNull null
            ChatNamedItem(
                entity = kind,
                clientId = row.clientId,
                name = row.name,
                extra = payloadMap(row.payloadJson),
            )
        }
        return ChatCatalog(taskItems + others)
    }

    suspend fun apply(action: ChatAction) {
        when (action.verb) {
            ChatVerb.List -> Unit
            ChatVerb.Create -> create(action)
            ChatVerb.Update -> update(action)
            ChatVerb.Delete -> delete(action)
            ChatVerb.Complete -> complete(action)
        }
    }

    suspend fun markAccepted(mutationId: String, clientId: String, serverVersion: Long) {
        val row = dao.get(clientId)
        if (row != null) {
            dao.upsert(row.copy(version = serverVersion, baseVersion = serverVersion))
        }
        mutationDao.delete(mutationId)
    }

    suspend fun markConflicted(mutationId: String) {
        mutationDao.setStatus(mutationId, "conflicted")
    }

    suspend fun applyPulled(clientId: String, entityType: String, payload: JsonObject, version: Long, archived: Boolean) {
        val kind = ChatEntityKind.fromWire(entityType) ?: return
        if (archived) {
            dao.delete(clientId)
            return
        }
        val name = payload.str("name") ?: payload.str("title") ?: payload.str("note") ?: clientId
        val now = Instant.now().toString()
        val existing = dao.get(clientId)
        dao.upsert(
            LifeEntityRow(
                clientId = clientId,
                entityType = kind.wire,
                name = name,
                payloadJson = payload.toString(),
                isArchived = false,
                version = version,
                baseVersion = version,
                createdAt = payload.str("created_at") ?: existing?.createdAt ?: now,
                updatedAt = payload.str("updated_at") ?: now,
            ),
        )
    }

    private suspend fun create(action: ChatAction) {
        val name = action.name.trim()
        require(name.isNotEmpty())
        when (action.entity) {
            ChatEntityKind.Task -> tasks.createTask(name)
            ChatEntityKind.Goal, ChatEntityKind.Project, ChatEntityKind.Habit, ChatEntityKind.Note, ChatEntityKind.Book ->
                insert(action.entity, name, action.fields)
            ChatEntityKind.Account -> {
                val bookId = ensureDefaultBook()
                insert(ChatEntityKind.Account, name, action.fields + mapOf("budget_book_id" to bookId, "type" to (action.fields["type"] ?: "cash")))
            }
            ChatEntityKind.Category -> {
                val bookId = ensureDefaultBook()
                insert(ChatEntityKind.Category, name, action.fields + mapOf("budget_book_id" to bookId, "kind" to (action.fields["kind"] ?: "expense")))
            }
            ChatEntityKind.Budget -> {
                val bookId = ensureDefaultBook()
                val categoryId = action.fields["category_id"] ?: ensureDefaultCategory(bookId)
                insert(
                    ChatEntityKind.Budget,
                    name,
                    action.fields + mapOf("budget_book_id" to bookId, "category_id" to categoryId),
                )
            }
            ChatEntityKind.Transaction -> createTransaction(name, action.fields)
        }
    }

    private suspend fun update(action: ChatAction) {
        val query = action.fields["query"] ?: action.name
        val catalog = catalog()
        val match = ChatIntent.match(query, catalog.of(action.entity), preferOpen = false) ?: return
        when (action.entity) {
            ChatEntityKind.Task -> tasks.updateTitle(match.clientId, action.name)
            else -> rename(match.clientId, action.name)
        }
    }

    private suspend fun delete(action: ChatAction) {
        val catalog = catalog()
        val match = ChatIntent.match(action.name, catalog.of(action.entity), preferOpen = false) ?: return
        when (action.entity) {
            ChatEntityKind.Task -> tasks.deleteTask(match.clientId)
            else -> {
                val row = dao.get(match.clientId) ?: return
                dao.delete(match.clientId)
                enqueue(row.entityType.syncOrWire(), match.clientId, row.payloadJson, row.version + 1, row.baseVersion, archived = true)
            }
        }
    }

    private suspend fun complete(action: ChatAction) {
        val catalog = catalog()
        when (action.entity) {
            ChatEntityKind.Task -> {
                val match = ChatIntent.match(action.name, catalog.of(ChatEntityKind.Task), preferOpen = true) ?: return
                tasks.setCompleted(match.clientId, true)
            }
            ChatEntityKind.Habit -> {
                val match = ChatIntent.match(action.name, catalog.of(ChatEntityKind.Habit), preferOpen = false) ?: return
                val row = dao.get(match.clientId) ?: return
                val map = payloadMap(row.payloadJson).toMutableMap()
                map["last_logged"] = Instant.now().toString().take(10)
                val payload = jsonObject(map)
                dao.upsert(row.copy(payloadJson = payload, version = row.version + 1, updatedAt = Instant.now().toString()))
                enqueue(ChatEntityKind.Habit.syncType, row.clientId, payload, row.version + 1, row.baseVersion, archived = false)
            }
            else -> Unit
        }
    }

    private suspend fun insert(kind: ChatEntityKind, name: String, fields: Map<String, String>): String {
        val now = Instant.now().toString()
        val clientId = UUID.randomUUID().toString()
        val payload = lifePayload(kind, name, fields, clientId)
        dao.upsert(
            LifeEntityRow(
                clientId = clientId,
                entityType = kind.wire,
                name = name,
                payloadJson = payload,
                isArchived = false,
                version = 1,
                baseVersion = 0,
                createdAt = now,
                updatedAt = now,
            ),
        )
        enqueue(kind.syncType, clientId, payload, 1, 0, archived = false)
        return clientId
    }

    private suspend fun rename(clientId: String, name: String) {
        val row = dao.get(clientId) ?: return
        val map = payloadMap(row.payloadJson).toMutableMap()
        if (row.entityType == ChatEntityKind.Note.wire) map["title"] = name else map["name"] = name
        val payload = jsonObject(map)
        val now = Instant.now().toString()
        dao.upsert(row.copy(name = name, payloadJson = payload, version = row.version + 1, updatedAt = now))
        enqueue(ChatEntityKind.fromWire(row.entityType)?.syncType ?: row.entityType, clientId, payload, row.version + 1, row.baseVersion, archived = false)
    }

    private suspend fun createTransaction(name: String, fields: Map<String, String>) {
        val bookId = ensureDefaultBook()
        val accountId = ensureDefaultAccount(bookId)
        insert(
            ChatEntityKind.Transaction,
            name,
            fields + mapOf(
                "budget_book_id" to bookId,
                "account_id" to accountId,
                "type" to (fields["type"] ?: "expense"),
            ),
        )
    }

    private suspend fun ensureDefaultBook(): String {
        dao.listByType(ChatEntityKind.Book.wire).firstOrNull()?.let { return it.clientId }
        return insert(ChatEntityKind.Book, "Особиста", mapOf("is_default" to "true"))
    }

    private suspend fun ensureDefaultAccount(bookId: String): String {
        dao.listByType(ChatEntityKind.Account.wire).firstOrNull()?.let { return it.clientId }
        return insert(ChatEntityKind.Account, "Готівка", mapOf("budget_book_id" to bookId, "type" to "cash", "currency" to "UAH"))
    }

    private suspend fun ensureDefaultCategory(bookId: String): String {
        dao.listByType(ChatEntityKind.Category.wire).firstOrNull()?.let { return it.clientId }
        return insert(ChatEntityKind.Category, "Загальні", mapOf("budget_book_id" to bookId, "kind" to "expense"))
    }

    private suspend fun enqueue(
        entityType: String,
        clientId: String,
        payloadJson: String,
        version: Long,
        baseVersion: Long,
        archived: Boolean,
    ) {
        mutationDao.upsert(
            PendingMutationEntity(
                mutationId = UUID.randomUUID().toString(),
                entityType = entityType,
                clientId = clientId,
                payloadJson = payloadJson,
                version = version,
                baseVersion = baseVersion,
                isArchived = archived,
                createdAt = Instant.now().toString(),
                status = "pending",
            ),
        )
    }

    private fun lifePayload(kind: ChatEntityKind, name: String, fields: Map<String, String>, clientId: String): String {
        val map = mutableMapOf("client_id" to clientId)
        when (kind) {
            ChatEntityKind.Note -> map["title"] = name
            ChatEntityKind.Transaction -> {
                map["note"] = name
                map["budget_book_id"] = fields["budget_book_id"].orEmpty()
                map["account_id"] = fields["account_id"].orEmpty()
                map["type"] = fields["type"] ?: "expense"
                map["amount_minor"] = fields["amount_minor"]
                    ?: fields["amount"]?.replace(",", ".")?.toDoubleOrNull()?.let { (it * 100).toLong().toString() }
                    ?: "0"
            }
            ChatEntityKind.Account -> {
                map["name"] = name
                map["budget_book_id"] = fields["budget_book_id"].orEmpty()
                map["type"] = fields["type"] ?: "cash"
                map["currency"] = fields["currency"] ?: "UAH"
            }
            ChatEntityKind.Category -> {
                map["name"] = name
                map["budget_book_id"] = fields["budget_book_id"].orEmpty()
                map["kind"] = fields["kind"] ?: "expense"
            }
            ChatEntityKind.Budget -> {
                map["name"] = name
                map["budget_book_id"] = fields["budget_book_id"].orEmpty()
                map["category_id"] = fields["category_id"].orEmpty()
                map["amount_limit"] = fields["amount_limit"] ?: fields["amount"] ?: "0"
                map["period_type"] = fields["period_type"] ?: "monthly"
                map["start_date"] = fields["start_date"] ?: Instant.now().toString().take(10)
            }
            else -> map["name"] = name
        }
        fields.forEach { (k, v) -> if (k !in map) map[k] = v }
        return jsonObject(map)
    }

    private fun jsonObject(map: Map<String, String>): String = buildJsonObject {
        map.forEach { (k, v) ->
            when {
                v == "true" -> put(k, JsonPrimitive(true))
                v == "false" -> put(k, JsonPrimitive(false))
                v.toLongOrNull() != null -> put(k, JsonPrimitive(v.toLong()))
                else -> put(k, JsonPrimitive(v))
            }
        }
    }.toString()

    private fun payloadMap(raw: String): Map<String, String> = runCatching {
        val obj = json.parseToJsonElement(raw) as? JsonObject ?: return emptyMap()
        obj.mapValues { it.value.jsonPrimitive.content }
    }.getOrDefault(emptyMap())

    private fun JsonObject.str(key: String): String? = this[key]?.jsonPrimitive?.contentOrNull

    private fun String.syncOrWire(): String =
        ChatEntityKind.fromWire(this)?.syncType ?: this
}
