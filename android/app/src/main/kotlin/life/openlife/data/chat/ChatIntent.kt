package life.openlife.data.chat

enum class ChatRole {
    User,
    Assistant,
}

enum class ChatEntityKind {
    Task,
    Goal,
    Project,
    Habit,
    Note,
    Book,
    Account,
    Category,
    Transaction,
    Budget,
    ;

    val wire: String
        get() = when (this) {
            Book -> "book"
            else -> name.lowercase()
        }

    val syncType: String
        get() = when (this) {
            Book -> "budget_book"
            else -> name.lowercase()
        }

    val ukCreate: String
        get() = when (this) {
            Task -> "задачу"
            Goal -> "ціль"
            Project -> "проєкт"
            Habit -> "звичку"
            Note -> "нотатку"
            Book -> "книгу"
            Account -> "рахунок"
            Category -> "категорію"
            Transaction -> "транзакцію"
            Budget -> "бюджет"
        }

    val ukList: String
        get() = when (this) {
            Task -> "Задачі"
            Goal -> "Цілі"
            Project -> "Проєкти"
            Habit -> "Звички"
            Note -> "Нотатки"
            Book -> "Книги"
            Account -> "Рахунки"
            Category -> "Категорії"
            Transaction -> "Транзакції"
            Budget -> "Бюджети"
        }

    val ukEmpty: String
        get() = when (this) {
            Task -> "Відкритих задач немає."
            Goal -> "Цілей немає."
            Project -> "Проєктів немає."
            Habit -> "Звичок немає."
            Note -> "Нотаток немає."
            Book -> "Книг немає."
            Account -> "Рахунків немає."
            Category -> "Категорій немає."
            Transaction -> "Транзакцій немає."
            Budget -> "Бюджетів немає."
        }

    companion object {
        fun fromWire(raw: String): ChatEntityKind? {
            val key = raw.lowercase()
            if (key == "budget_book") return Book
            return entries.firstOrNull { it.wire == key || it.name.equals(key, ignoreCase = true) }
        }
    }
}

enum class ChatVerb {
    Create,
    Update,
    Delete,
    List,
    Complete,
}

data class ChatNamedItem(
    val entity: ChatEntityKind,
    val clientId: String,
    val name: String,
    val extra: Map<String, String> = emptyMap(),
)

data class ChatCatalog(
    val items: List<ChatNamedItem> = emptyList(),
) {
    fun of(kind: ChatEntityKind): List<ChatNamedItem> = items.filter { it.entity == kind }

    companion object {
        val EMPTY = ChatCatalog()
    }
}

data class ChatAction(
    val entity: ChatEntityKind,
    val verb: ChatVerb,
    val name: String,
    val fields: Map<String, String> = emptyMap(),
) {
    companion object {
        fun create(entity: ChatEntityKind, name: String, fields: Map<String, String> = emptyMap()) =
            ChatAction(entity, ChatVerb.Create, name, fields)
    }
}

data class ChatTurnResult(
    val reply: String,
    val actions: List<ChatAction>,
    val usedStub: Boolean,
)

object ChatIntent {
    const val STUB_NOTE =
        "Відповідь з заглушки на пристрої — сервер OpenLife інференс не запускає."

    fun parse(text: String): ChatAction? = parseAll(text).firstOrNull()

    fun parseAll(text: String): List<ChatAction> {
        val trimmed = text.trim()
        if (trimmed.isEmpty()) return emptyList()
        parseMulti(trimmed)?.let { return it }
        parseOne(trimmed)?.let { return listOf(it) }
        return emptyList()
    }

    fun stub(userText: String, catalog: ChatCatalog): ChatTurnResult {
        val actions = parseAll(userText)
        val reply = if (actions.isEmpty()) {
            "Немає моделі на пристрої. Напишіть «ціль: chat-goal-1» або «задача: chat-task-1».\n$STUB_NOTE"
        } else {
            actions.joinToString("\n") { stubLine(it, catalog) } + "\n" + STUB_NOTE
        }
        return ChatTurnResult(reply = reply, actions = actions, usedStub = true)
    }

    fun mergeProviderReply(raw: String, userText: String, catalog: ChatCatalog): ChatTurnResult {
        val trimmed = raw.trim()
        extractJson(trimmed)?.let { return it }
        val fallback = stub(userText, catalog)
        return ChatTurnResult(
            reply = trimmed.ifEmpty { fallback.reply },
            actions = fallback.actions,
            usedStub = false,
        )
    }

    fun match(query: String, items: List<ChatNamedItem>, preferOpen: Boolean): ChatNamedItem? {
        val needle = query.trim().lowercase()
        if (needle.isEmpty()) return null
        val pool = if (preferOpen) {
            val open = items.filter { it.extra["completed"] != "true" }
            open.ifEmpty { items }
        } else {
            items
        }
        return pool.firstOrNull { it.name.lowercase().contains(needle) }
            ?: pool.firstOrNull { needle.contains(it.name.lowercase()) }
            ?: items.firstOrNull { it.name.lowercase().contains(needle) }
            ?: items.firstOrNull { needle.contains(it.name.lowercase()) }
    }

    private fun parseMulti(text: String): List<ChatAction>? {
        val parts = text.replace(";", "\n")
            .split('\n')
            .map { it.trim() }
            .filter { it.isNotEmpty() }
        if (parts.size <= 1) return null
        val parsed = parts.mapNotNull { parseOne(it) }
        return if (parsed.size == parts.size) parsed else null
    }

    private fun parseOne(trimmed: String): ChatAction? {
        val lower = trimmed.lowercase()
        listKind(lower)?.let { return ChatAction(it, ChatVerb.List, "") }
        parsePrefixed(trimmed, ChatVerb.Complete, COMPLETE_SPECS)?.let { return it }
        parsePrefixed(trimmed, ChatVerb.Delete, DELETE_SPECS)?.let { return it }
        parsePrefixed(trimmed, ChatVerb.Update, UPDATE_SPECS)?.let { return it }
        parsePrefixed(trimmed, ChatVerb.Create, CREATE_SPECS)?.let { return it }
        parseTransactionShortcut(trimmed)?.let { return it }
        if (lower.startsWith("купити ") || lower.startsWith("купи ")) {
            return ChatAction.create(ChatEntityKind.Task, trimmed)
        }
        return null
    }

    private fun parsePrefixed(
        original: String,
        verb: ChatVerb,
        specs: List<Pair<ChatEntityKind, List<String>>>,
    ): ChatAction? {
        for ((kind, prefixes) in specs) {
            val rest = after(original, prefixes) ?: continue
            if (verb == ChatVerb.Update) {
                val parts = splitRename(rest)
                return ChatAction(kind, verb, parts.second, mapOf("query" to parts.first))
            }
            return ChatAction(kind, verb, rest)
        }
        return null
    }

    private fun parseTransactionShortcut(original: String): ChatAction? {
        val expense = listOf("витрата ", "витратити ", "expense ")
        val income = listOf("дохід ", "доход ", "income ")
        after(original, expense)?.let { rest ->
            val (amount, note) = splitAmount(rest)
            val fields = buildMap {
                put("type", "expense")
                amount?.let { put("amount", it) }
            }
            return ChatAction.create(ChatEntityKind.Transaction, note, fields)
        }
        after(original, income)?.let { rest ->
            val (amount, note) = splitAmount(rest)
            val fields = buildMap {
                put("type", "income")
                amount?.let { put("amount", it) }
            }
            return ChatAction.create(ChatEntityKind.Transaction, note, fields)
        }
        return null
    }

    private fun splitAmount(rest: String): Pair<String?, String> {
        val parts = rest.split(" ", limit = 2)
        val token = parts.firstOrNull()?.replace(",", ".") ?: return null to rest
        return if (token.toDoubleOrNull() != null) {
            token to (parts.getOrNull(1) ?: rest)
        } else {
            null to rest
        }
    }

    private fun splitRename(rest: String): Pair<String, String> {
        val lower = rest.lowercase()
        val idx = lower.indexOf(" на ")
        if (idx >= 0) {
            val query = rest.substring(0, idx).trim()
            val name = rest.substring(idx + 4).trim()
            if (query.isNotEmpty() && name.isNotEmpty()) return query to name
        }
        val colon = rest.indexOf(':')
        if (colon >= 0) {
            val query = rest.substring(0, colon).trim()
            val name = rest.substring(colon + 1).trim()
            if (query.isNotEmpty() && name.isNotEmpty()) return query to name
        }
        return rest to rest
    }

    private fun listKind(lower: String): ChatEntityKind? = LIST_PHRASES[lower]

    private fun stubLine(action: ChatAction, catalog: ChatCatalog): String = when (action.verb) {
        ChatVerb.Create ->
            "Створив ${action.entity.ukCreate} «${action.name}». Збережу на хості при sync."
        ChatVerb.Update -> {
            val query = action.fields["query"] ?: action.name
            val match = match(query, catalog.of(action.entity), preferOpen = false)
            if (match != null) {
                "Оновив ${action.entity.ukCreate} «${match.name}» → «${action.name}»."
            } else {
                "Не знайшов ${action.entity.ukCreate} «$query»."
            }
        }
        ChatVerb.Delete -> {
            val match = match(action.name, catalog.of(action.entity), preferOpen = false)
            if (match != null) {
                "Видалив ${action.entity.ukCreate} «${match.name}»."
            } else {
                "Не знайшов ${action.entity.ukCreate} «${action.name}»."
            }
        }
        ChatVerb.List -> listReply(action.entity, catalog.of(action.entity))
        ChatVerb.Complete -> {
            val preferOpen = action.entity == ChatEntityKind.Task
            val match = match(action.name, catalog.of(action.entity), preferOpen = preferOpen)
            when {
                match == null -> "Не знайшов ${action.entity.ukCreate} «${action.name}»."
                action.entity == ChatEntityKind.Habit -> "Відмітив звичку «${match.name}»."
                else -> "Позначив «${match.name}» виконаною."
            }
        }
    }

    private fun listReply(kind: ChatEntityKind, items: List<ChatNamedItem>): String {
        val visible = if (kind == ChatEntityKind.Task) {
            items.filter { it.extra["completed"] != "true" }
        } else {
            items
        }
        if (visible.isEmpty()) return kind.ukEmpty
        return kind.ukList + ":\n" + visible.mapIndexed { i, t -> "${i + 1}. ${t.name}" }.joinToString("\n")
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
                    decodeAction(item)?.let { actions += it }
                }
            }
            ChatTurnResult(reply = reply, actions = actions, usedStub = false)
        }.getOrNull()
    }

    private fun decodeAction(item: org.json.JSONObject): ChatAction? {
        val op = item.optString("op").lowercase()
        val title = item.optString("title").ifBlank {
            item.optString("name").ifBlank { item.optString("query") }
        }
        val fields = mutableMapOf<String, String>()
        val keys = item.keys()
        while (keys.hasNext()) {
            val key = keys.next()
            if (key in setOf("op", "title", "name", "query", "entity")) continue
            val value = item.opt(key) ?: continue
            fields[key] = value.toString()
        }
        val entityRaw = item.optString("entity")
        if (entityRaw.isNotBlank()) {
            val kind = ChatEntityKind.fromWire(entityRaw) ?: return null
            val verb = ChatVerb.entries.firstOrNull { it.name.equals(op, ignoreCase = true) } ?: return null
            return ChatAction(kind, verb, title, fields)
        }
        fun fromOp(prefix: String, kind: ChatEntityKind, verb: ChatVerb): ChatAction? {
            if (op != prefix) return null
            if (verb != ChatVerb.List && title.isBlank()) return null
            return ChatAction(kind, verb, title, fields)
        }
        return fromOp("create_task", ChatEntityKind.Task, ChatVerb.Create)
            ?: fromOp("complete_task", ChatEntityKind.Task, ChatVerb.Complete)
            ?: fromOp("delete_task", ChatEntityKind.Task, ChatVerb.Delete)
            ?: fromOp("list_tasks", ChatEntityKind.Task, ChatVerb.List)
            ?: fromOp("create_goal", ChatEntityKind.Goal, ChatVerb.Create)
            ?: fromOp("update_goal", ChatEntityKind.Goal, ChatVerb.Update)
            ?: fromOp("delete_goal", ChatEntityKind.Goal, ChatVerb.Delete)
            ?: fromOp("list_goals", ChatEntityKind.Goal, ChatVerb.List)
            ?: fromOp("create_project", ChatEntityKind.Project, ChatVerb.Create)
            ?: fromOp("update_project", ChatEntityKind.Project, ChatVerb.Update)
            ?: fromOp("delete_project", ChatEntityKind.Project, ChatVerb.Delete)
            ?: fromOp("list_projects", ChatEntityKind.Project, ChatVerb.List)
            ?: fromOp("create_habit", ChatEntityKind.Habit, ChatVerb.Create)
            ?: fromOp("update_habit", ChatEntityKind.Habit, ChatVerb.Update)
            ?: fromOp("delete_habit", ChatEntityKind.Habit, ChatVerb.Delete)
            ?: fromOp("list_habits", ChatEntityKind.Habit, ChatVerb.List)
            ?: fromOp("log_habit", ChatEntityKind.Habit, ChatVerb.Complete)
            ?: fromOp("create_note", ChatEntityKind.Note, ChatVerb.Create)
            ?: fromOp("update_note", ChatEntityKind.Note, ChatVerb.Update)
            ?: fromOp("delete_note", ChatEntityKind.Note, ChatVerb.Delete)
            ?: fromOp("list_notes", ChatEntityKind.Note, ChatVerb.List)
            ?: fromOp("create_book", ChatEntityKind.Book, ChatVerb.Create)
            ?: fromOp("update_book", ChatEntityKind.Book, ChatVerb.Update)
            ?: fromOp("delete_book", ChatEntityKind.Book, ChatVerb.Delete)
            ?: fromOp("list_books", ChatEntityKind.Book, ChatVerb.List)
            ?: fromOp("create_account", ChatEntityKind.Account, ChatVerb.Create)
            ?: fromOp("update_account", ChatEntityKind.Account, ChatVerb.Update)
            ?: fromOp("delete_account", ChatEntityKind.Account, ChatVerb.Delete)
            ?: fromOp("list_accounts", ChatEntityKind.Account, ChatVerb.List)
            ?: fromOp("create_category", ChatEntityKind.Category, ChatVerb.Create)
            ?: fromOp("update_category", ChatEntityKind.Category, ChatVerb.Update)
            ?: fromOp("delete_category", ChatEntityKind.Category, ChatVerb.Delete)
            ?: fromOp("list_categories", ChatEntityKind.Category, ChatVerb.List)
            ?: fromOp("create_transaction", ChatEntityKind.Transaction, ChatVerb.Create)
            ?: fromOp("update_transaction", ChatEntityKind.Transaction, ChatVerb.Update)
            ?: fromOp("delete_transaction", ChatEntityKind.Transaction, ChatVerb.Delete)
            ?: fromOp("list_transactions", ChatEntityKind.Transaction, ChatVerb.List)
            ?: fromOp("create_budget", ChatEntityKind.Budget, ChatVerb.Create)
            ?: fromOp("update_budget", ChatEntityKind.Budget, ChatVerb.Update)
            ?: fromOp("delete_budget", ChatEntityKind.Budget, ChatVerb.Delete)
            ?: fromOp("list_budgets", ChatEntityKind.Budget, ChatVerb.List)
            ?: fromOp("update_task", ChatEntityKind.Task, ChatVerb.Update)
    }

    private val LIST_PHRASES = mapOf(
        "задачі" to ChatEntityKind.Task,
        "список задач" to ChatEntityKind.Task,
        "список завдань" to ChatEntityKind.Task,
        "що в задачах" to ChatEntityKind.Task,
        "list tasks" to ChatEntityKind.Task,
        "цілі" to ChatEntityKind.Goal,
        "список цілей" to ChatEntityKind.Goal,
        "list goals" to ChatEntityKind.Goal,
        "проєкти" to ChatEntityKind.Project,
        "проекти" to ChatEntityKind.Project,
        "список проєктів" to ChatEntityKind.Project,
        "list projects" to ChatEntityKind.Project,
        "звички" to ChatEntityKind.Habit,
        "список звичок" to ChatEntityKind.Habit,
        "list habits" to ChatEntityKind.Habit,
        "нотатки" to ChatEntityKind.Note,
        "список нотаток" to ChatEntityKind.Note,
        "list notes" to ChatEntityKind.Note,
        "книги" to ChatEntityKind.Book,
        "list books" to ChatEntityKind.Book,
        "рахунки" to ChatEntityKind.Account,
        "list accounts" to ChatEntityKind.Account,
        "категорії" to ChatEntityKind.Category,
        "list categories" to ChatEntityKind.Category,
        "транзакції" to ChatEntityKind.Transaction,
        "list transactions" to ChatEntityKind.Transaction,
        "бюджети" to ChatEntityKind.Budget,
        "list budgets" to ChatEntityKind.Budget,
    )

    private val CREATE_SPECS = listOf(
        ChatEntityKind.Goal to listOf("ціль:", "цілі:", "створи ціль", "створити ціль", "додай ціль", "додати ціль", "goal:"),
        ChatEntityKind.Project to listOf("проєкт:", "проект:", "створи проєкт", "створити проєкт", "створи проект", "додай проєкт", "project:"),
        ChatEntityKind.Habit to listOf("звичка:", "створи звичку", "створити звичку", "додай звичку", "habit:"),
        ChatEntityKind.Note to listOf("нотатка:", "нотатки:", "створи нотатку", "створити нотатку", "додай нотатку", "note:"),
        ChatEntityKind.Book to listOf("книга:", "створи книгу", "створити книгу", "додай книгу", "book:"),
        ChatEntityKind.Account to listOf("рахунок:", "створи рахунок", "створити рахунок", "додай рахунок", "account:"),
        ChatEntityKind.Category to listOf("категорія:", "створи категорію", "створити категорію", "додай категорію", "category:"),
        ChatEntityKind.Transaction to listOf("транзакція:", "створи транзакцію", "tx:"),
        ChatEntityKind.Budget to listOf("бюджет:", "створи бюджет", "створити бюджет", "budget:"),
        ChatEntityKind.Task to listOf("задача:", "завдання:", "task:", "todo:", "створи задачу", "створити задачу", "додай задачу", "додати задачу"),
    )

    private val DELETE_SPECS = listOf(
        ChatEntityKind.Goal to listOf("видали ціль", "видалити ціль", "delete goal"),
        ChatEntityKind.Project to listOf("видали проєкт", "видалити проєкт", "видали проект", "delete project"),
        ChatEntityKind.Habit to listOf("видали звичку", "видалити звичку", "delete habit"),
        ChatEntityKind.Note to listOf("видали нотатку", "видалити нотатку", "delete note"),
        ChatEntityKind.Book to listOf("видали книгу", "видалити книгу", "delete book"),
        ChatEntityKind.Account to listOf("видали рахунок", "видалити рахунок", "delete account"),
        ChatEntityKind.Category to listOf("видали категорію", "видалити категорію", "delete category"),
        ChatEntityKind.Transaction to listOf("видали транзакцію", "видалити транзакцію", "delete transaction"),
        ChatEntityKind.Budget to listOf("видали бюджет", "видалити бюджет", "delete budget"),
        ChatEntityKind.Task to listOf("видали задачу", "видалити задачу", "delete task", "delete:"),
    )

    private val UPDATE_SPECS = listOf(
        ChatEntityKind.Goal to listOf("онови ціль", "перейменуй ціль", "update goal"),
        ChatEntityKind.Project to listOf("онови проєкт", "перейменуй проєкт", "онови проект", "update project"),
        ChatEntityKind.Habit to listOf("онови звичку", "перейменуй звичку", "update habit"),
        ChatEntityKind.Note to listOf("онови нотатку", "перейменуй нотатку", "update note"),
        ChatEntityKind.Book to listOf("онови книгу", "перейменуй книгу", "update book"),
        ChatEntityKind.Account to listOf("онови рахунок", "перейменуй рахунок", "update account"),
        ChatEntityKind.Category to listOf("онови категорію", "перейменуй категорію", "update category"),
        ChatEntityKind.Transaction to listOf("онови транзакцію", "update transaction"),
        ChatEntityKind.Budget to listOf("онови бюджет", "перейменуй бюджет", "update budget"),
        ChatEntityKind.Task to listOf("онови задачу", "перейменуй задачу", "update task"),
    )

    private val COMPLETE_SPECS = listOf(
        ChatEntityKind.Habit to listOf("відміть звичку", "залогій звичку", "log habit"),
        ChatEntityKind.Task to listOf("заверши задачу", "завершити задачу", "виконай задачу", "готово:", "виконано:", "complete task"),
    )
}
