package life.openlife.data.chat

enum class ChatRole {
    User,
    Assistant,
}

data class ChatTaskRef(
    val clientId: String,
    val title: String,
    val completed: Boolean,
)

sealed class ChatAction {
    data class CreateTask(val title: String) : ChatAction()
    data class CompleteTask(val query: String) : ChatAction()
    data class DeleteTask(val query: String) : ChatAction()
    data object ListTasks : ChatAction()
}

data class ChatTurnResult(
    val reply: String,
    val actions: List<ChatAction>,
    val usedStub: Boolean,
)

object ChatIntent {
    const val STUB_NOTE =
        "Відповідь з заглушки на пристрої — сервер OpenLife інференс не запускає."

    fun parse(text: String): ChatAction? {
        val trimmed = text.trim()
        if (trimmed.isEmpty()) return null
        val lower = trimmed.lowercase()
        if (lower in LIST_PHRASES) return ChatAction.ListTasks
        after(trimmed, COMPLETE_PREFIXES)?.let { return ChatAction.CompleteTask(it) }
        after(trimmed, DELETE_PREFIXES)?.let { return ChatAction.DeleteTask(it) }
        after(trimmed, CREATE_PREFIXES)?.let { return ChatAction.CreateTask(it) }
        if (lower.startsWith("купити ") || lower.startsWith("купи ")) {
            return ChatAction.CreateTask(trimmed)
        }
        return null
    }

    fun stub(userText: String, tasks: List<ChatTaskRef>): ChatTurnResult {
        val action = parse(userText)
        val actions = listOfNotNull(action)
        val reply = when (action) {
            is ChatAction.CreateTask ->
                "Створив задачу «${action.title}». Збережу на хості при sync.\n$STUB_NOTE"
            is ChatAction.CompleteTask -> {
                val match = matchTask(action.query, tasks, preferOpen = true)
                if (match != null) {
                    "Позначив «${match.title}» виконаною.\n$STUB_NOTE"
                } else {
                    "Не знайшов задачу «${action.query}».\n$STUB_NOTE"
                }
            }
            is ChatAction.DeleteTask -> {
                val match = matchTask(action.query, tasks, preferOpen = false)
                if (match != null) {
                    "Видалив задачу «${match.title}».\n$STUB_NOTE"
                } else {
                    "Не знайшов задачу «${action.query}».\n$STUB_NOTE"
                }
            }
            ChatAction.ListTasks -> listReply(tasks) + "\n" + STUB_NOTE
            null ->
                "Немає моделі на пристрої. Напишіть «задача: Купити молоко» — я створю її в цьому каналі.\n$STUB_NOTE"
        }
        return ChatTurnResult(reply = reply, actions = actions, usedStub = true)
    }

    fun mergeProviderReply(raw: String, userText: String, tasks: List<ChatTaskRef>): ChatTurnResult {
        val trimmed = raw.trim()
        extractJson(trimmed)?.let { return it }
        val fallback = stub(userText, tasks)
        return ChatTurnResult(
            reply = trimmed.ifEmpty { fallback.reply },
            actions = fallback.actions,
            usedStub = false,
        )
    }

    fun matchTask(query: String, tasks: List<ChatTaskRef>, preferOpen: Boolean): ChatTaskRef? {
        val needle = query.trim().lowercase()
        if (needle.isEmpty()) return null
        val pool = if (preferOpen) tasks.filter { !it.completed } else tasks
        return (pool + tasks).firstOrNull { it.title.lowercase().contains(needle) }
            ?: (pool + tasks).firstOrNull { needle.contains(it.title.lowercase()) }
    }

    private fun listReply(tasks: List<ChatTaskRef>): String {
        val open = tasks.filter { !it.completed }
        if (open.isEmpty()) return "Відкритих задач немає."
        return "Задачі:\n" + open.mapIndexed { i, t -> "${i + 1}. ${t.title}" }.joinToString("\n")
    }

    private fun after(original: String, prefixes: List<String>): String? {
        val lower = original.lowercase()
        for (prefix in prefixes) {
            if (lower.startsWith(prefix)) {
                var rest = original.drop(prefix.length)
                while (rest.startsWith(":") || rest.startsWith("-") || rest.startsWith(" ")) {
                    rest = rest.drop(1)
                }
                rest = rest.trim()
                if (rest.isNotEmpty()) return rest
            }
        }
        return null
    }

    private fun extractJson(raw: String): ChatTurnResult? {
        val block = when {
            "```openlife" in raw -> {
                val start = raw.indexOf("```openlife") + "```openlife".length
                val end = raw.indexOf("```", start).takeIf { it >= 0 } ?: raw.length
                raw.substring(start, end)
            }
            raw.trim().startsWith("{") -> raw
            else -> return null
        }
        return runCatching {
            val obj = org.json.JSONObject(block.trim())
            val reply = obj.optString("reply").ifBlank { raw }
            val actions = mutableListOf<ChatAction>()
            val arr = obj.optJSONArray("actions")
            if (arr != null) {
                for (i in 0 until arr.length()) {
                    val item = arr.optJSONObject(i) ?: continue
                    val op = item.optString("op").lowercase()
                    val title = item.optString("title").ifBlank { item.optString("query") }
                    when (op) {
                        "create_task" -> if (title.isNotBlank()) actions += ChatAction.CreateTask(title)
                        "complete_task" -> if (title.isNotBlank()) actions += ChatAction.CompleteTask(title)
                        "delete_task" -> if (title.isNotBlank()) actions += ChatAction.DeleteTask(title)
                        "list_tasks" -> actions += ChatAction.ListTasks
                    }
                }
            }
            ChatTurnResult(reply = reply, actions = actions, usedStub = false)
        }.getOrNull()
    }

    private val LIST_PHRASES = setOf(
        "задачі",
        "список задач",
        "список завдань",
        "що в задачах",
        "list tasks",
    )
    private val CREATE_PREFIXES = listOf(
        "задача:",
        "завдання:",
        "task:",
        "todo:",
        "створи задачу",
        "створити задачу",
        "додай задачу",
        "додати задачу",
    )
    private val COMPLETE_PREFIXES = listOf(
        "заверши задачу",
        "завершити задачу",
        "виконай задачу",
        "готово:",
        "виконано:",
        "complete task",
    )
    private val DELETE_PREFIXES = listOf(
        "видали задачу",
        "видалити задачу",
        "delete task",
        "delete:",
    )
}
