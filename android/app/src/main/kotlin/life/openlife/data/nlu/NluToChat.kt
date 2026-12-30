package life.openlife.data.nlu

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive
import life.openlife.data.chat.ChatAction
import life.openlife.data.chat.ChatCatalog
import life.openlife.data.chat.ChatEntityKind
import life.openlife.data.chat.ChatIntent
import life.openlife.data.chat.ChatTurnResult
import life.openlife.data.chat.ChatVerb

object NluToChat {
    fun turn(userText: String, nlu: NluResult, catalog: ChatCatalog): ChatTurnResult {
        val actions = mapToActions(nlu, userText)
        val body = if (actions.isEmpty()) {
            if (isNoop(nlu.intent)) {
                "Не розпізнав команду."
            } else {
                "Розпізнав «${nlu.intent}» (${pct(nlu.confidence)}). JSON: ${nluResultToJson(nlu)}"
            }
        } else {
            actions.joinToString("\n") { stubLine(it, catalog) }
        }
        val reply = "$body\n\n```openlife\n${wireJson(actions)}\n```"
        return ChatTurnResult(reply = reply, actions = actions, usedStub = false)
    }

    /** Pack verbs `{entity}_{create|list|update|delete}` plus complete/log and income/expense aliases. */
    internal fun mapToActions(nlu: NluResult, userText: String = ""): List<ChatAction> {
        val prefix = ChatIntent.parseAll(userText)
        if (prefix.isNotEmpty() && nlu.intent.startsWith("intent:")) {
            return prefix
        }
        val (intent, extraType) = normalizeIntent(nlu.intent)
        if (isNoop(intent)) return emptyList()

        val name = slot(nlu.slots, "NAME") ?: slot(nlu.slots, "NOTE") ?: slot(nlu.slots, "QUERY").orEmpty()
        val query = slot(nlu.slots, "QUERY") ?: slot(nlu.slots, "NAME").orEmpty()
        val newName = slot(nlu.slots, "NEW_NAME").orEmpty()

        val split = splitIntent(intent) ?: return emptyList()
        val kind = entityKind(split.first) ?: return emptyList()

        return when (split.second) {
            "create" -> {
                val fields = extraFields(nlu.slots, skip = setOf("NAME", "NOTE", "QUERY", "NEW_NAME")).toMutableMap()
                var actionName = name
                if (kind == ChatEntityKind.Transaction) {
                    slot(nlu.slots, "AMOUNT")?.let { fields["amount"] = it }
                    fields["type"] = extraType ?: transactionType(slot(nlu.slots, "TYPE"))
                    actionName = slot(nlu.slots, "NOTE") ?: name
                }
                listOf(ChatAction.create(kind, actionName, fields))
            }
            "list" -> listOf(ChatAction(kind, ChatVerb.List, "", emptyMap()))
            "update" -> {
                val fields = mutableMapOf("query" to query)
                slot(nlu.slots, "NOTE")?.let { fields["notes"] = it }
                listOf(
                    ChatAction(
                        kind,
                        ChatVerb.Update,
                        if (newName.isEmpty()) name else newName,
                        fields,
                    ),
                )
            }
            "delete" -> listOf(ChatAction(kind, ChatVerb.Delete, query, emptyMap()))
            "complete", "log" -> listOf(ChatAction(kind, ChatVerb.Complete, query, emptyMap()))
            else -> emptyList()
        }
    }

    private fun normalizeIntent(intent: String): Pair<String, String?> = when (intent) {
        "habit_log" -> "habit_complete" to null
        "income_create" -> "transaction_create" to "income"
        "expense_create" -> "transaction_create" to "expense"
        else -> intent to null
    }

    private fun isNoop(intent: String): Boolean =
        intent == "other" || intent == "confirm_yes" || intent == "confirm_no" || intent == "cancel"

    private fun splitIntent(intent: String): Pair<String, String>? {
        val idx = intent.lastIndexOf('_')
        if (idx <= 0 || idx >= intent.length - 1) return null
        return intent.substring(0, idx) to intent.substring(idx + 1)
    }

    private fun entityKind(raw: String): ChatEntityKind? = when (raw) {
        "task" -> ChatEntityKind.Task
        "goal" -> ChatEntityKind.Goal
        "project" -> ChatEntityKind.Project
        "habit" -> ChatEntityKind.Habit
        "note" -> ChatEntityKind.Note
        "book" -> ChatEntityKind.Book
        "account" -> ChatEntityKind.Account
        "category" -> ChatEntityKind.Category
        "transaction" -> ChatEntityKind.Transaction
        "budget" -> ChatEntityKind.Budget
        "folder", "channel", "tag", "tags", "person", "people" -> null
        else -> ChatEntityKind.fromWire(raw)
    }

    private fun transactionType(raw: String?): String {
        val t = (raw ?: "").lowercase()
        return if (t.contains("income") || t.contains("дохід") || t.contains("доход")) "income" else "expense"
    }

    private fun extraFields(slots: JsonObject, skip: Set<String>): Map<String, String> =
        slots.filterKeys { it !in skip }.mapNotNull { (key, value) ->
            val text = (value as? JsonPrimitive)?.contentOrNull ?: return@mapNotNull null
            key.lowercase() to text
        }.toMap()

    private fun stubLine(action: ChatAction, catalog: ChatCatalog): String =
        ChatIntent.stub(action.name.ifEmpty { " " }, catalog).reply.lines().firstOrNull().orEmpty()

    private fun pct(confidence: Float): String = "${"%.0f".format(confidence * 100)}%"

    private fun slot(slots: JsonObject, key: String): String? =
        slots[key]?.jsonPrimitive?.content

    private fun wireJson(actions: List<ChatAction>): String {
        val ops = actions.joinToString(",") { a ->
            val extra = a.fields.entries.joinToString("") { (k, v) -> ""","$k":"${esc(v)}"""" }
            """{"op":"${wireOp(a)}","name":"${esc(a.name)}"$extra}"""
        }
        return """{"reply":"ok","actions":[$ops]}"""
    }

    private fun wireOp(a: ChatAction): String {
        val kind = a.entity.wire
        return when (a.verb) {
            ChatVerb.Create -> "create_$kind"
            ChatVerb.Complete -> if (kind == "habit") "log_habit" else "complete_$kind"
            ChatVerb.Delete -> "delete_$kind"
            ChatVerb.List -> "list_${if (kind == "category") "categories" else "${kind}s"}"
            ChatVerb.Update -> "update_$kind"
        }
    }

    private fun esc(raw: String): String = raw.replace("\\", "\\\\").replace("\"", "\\\"")
}
