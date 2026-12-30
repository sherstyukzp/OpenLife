package life.openlife.data.nlu

import kotlinx.serialization.json.JsonObject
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
            "Розпізнав «${nlu.intent}» (${pct(nlu.confidence)}). JSON: ${nluResultToJson(nlu)}"
        } else {
            actions.joinToString("\n") { stubLine(it, catalog) }
        }
        val reply = "$body\n\n```openlife\n${wireJson(actions)}\n```"
        return ChatTurnResult(reply = reply, actions = actions, usedStub = false)
    }

    private fun mapToActions(nlu: NluResult, userText: String): List<ChatAction> {
        val name = slot(nlu.slots, "NAME") ?: slot(nlu.slots, "NOTE").orEmpty()
        val query = slot(nlu.slots, "NAME").orEmpty()
        val prefix = ChatIntent.parseAll(userText)
        if (prefix.isNotEmpty() && nlu.intent.startsWith("intent:")) {
            return prefix
        }
        return when (nlu.intent) {
            "task_create" -> listOf(ChatAction.create(ChatEntityKind.Task, name))
            "task_complete" -> listOf(ChatAction(ChatEntityKind.Task, ChatVerb.Complete, query))
            "task_delete" -> listOf(ChatAction(ChatEntityKind.Task, ChatVerb.Delete, query))
            "task_list" -> listOf(ChatAction(ChatEntityKind.Task, ChatVerb.List, ""))
            "task_update" -> listOf(
                ChatAction(
                    ChatEntityKind.Task,
                    ChatVerb.Update,
                    slot(nlu.slots, "NEW_NAME").orEmpty(),
                    mapOf("query" to query),
                ),
            )
            "goal_create" -> listOf(ChatAction.create(ChatEntityKind.Goal, name))
            "goal_delete" -> listOf(ChatAction(ChatEntityKind.Goal, ChatVerb.Delete, query))
            "goal_list" -> listOf(ChatAction(ChatEntityKind.Goal, ChatVerb.List, ""))
            "goal_update" -> listOf(
                ChatAction(
                    ChatEntityKind.Goal,
                    ChatVerb.Update,
                    slot(nlu.slots, "NEW_NAME").orEmpty(),
                    mapOf("query" to query),
                ),
            )
            "project_create" -> listOf(ChatAction.create(ChatEntityKind.Project, name))
            "project_list" -> listOf(ChatAction(ChatEntityKind.Project, ChatVerb.List, ""))
            "habit_create" -> listOf(ChatAction.create(ChatEntityKind.Habit, name))
            "habit_log" -> listOf(ChatAction(ChatEntityKind.Habit, ChatVerb.Complete, query))
            "note_create" -> listOf(ChatAction.create(ChatEntityKind.Note, name))
            else -> emptyList()
        }
    }

    private fun stubLine(action: ChatAction, catalog: ChatCatalog): String =
        ChatIntent.stub(action.name.ifEmpty { " " }, catalog).reply.lines().firstOrNull().orEmpty()

    private fun pct(confidence: Float): String = "${"%.0f".format(confidence * 100)}%"

    private fun slot(slots: JsonObject, key: String): String? =
        slots[key]?.jsonPrimitive?.content

    private fun wireJson(actions: List<ChatAction>): String {
        val ops = actions.joinToString(",") { a -> """{"op":"${wireOp(a)}","name":"${esc(a.name)}"}""" }
        return """{"reply":"ok","actions":[$ops]}"""
    }

    private fun wireOp(a: ChatAction): String = when (a.entity) {
        ChatEntityKind.Task -> when (a.verb) {
            ChatVerb.Create -> "create_task"
            ChatVerb.Complete -> "complete_task"
            ChatVerb.Delete -> "delete_task"
            ChatVerb.List -> "list_tasks"
            ChatVerb.Update -> "update_task"
        }
        ChatEntityKind.Goal -> when (a.verb) {
            ChatVerb.Create -> "create_goal"
<<<<<<< HEAD
            ChatVerb.Complete -> "complete_goal"
=======
            ChatVerb.Complete -> "goal_complete"
>>>>>>> origin/develop
            ChatVerb.Delete -> "delete_goal"
            ChatVerb.List -> "list_goals"
            ChatVerb.Update -> "update_goal"
        }
        else -> "${a.entity.name.lowercase()}_${a.verb.name.lowercase()}"
    }

    private fun esc(raw: String): String = raw.replace("\\", "\\\\").replace("\"", "\\\"")
}