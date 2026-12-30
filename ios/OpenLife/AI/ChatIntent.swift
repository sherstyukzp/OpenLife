import Foundation

enum ChatRole: String, Equatable, Sendable {
    case user
    case assistant

    static func parse(_ raw: String?) -> ChatRole {
        switch raw?.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() {
        case "assistant", "ai":
            return .assistant
        default:
            return .user
        }
    }
}

enum ChatEntityKind: String, Equatable, Sendable, CaseIterable {
    case task
    case goal
    case project
    case habit
    case note
    case book
    case account
    case category
    case transaction
    case budget
    case folder
    case channel

    var syncType: String {
        switch self {
        case .book: return "budget_book"
        case .task, .goal, .project, .habit, .note, .account, .category, .transaction, .budget, .folder, .channel:
            return rawValue
        }
    }

    var ukCreate: String {
        switch self {
        case .task: return "задачу"
        case .goal: return "ціль"
        case .project: return "проєкт"
        case .habit: return "звичку"
        case .note: return "нотатку"
        case .book: return "книгу"
        case .account: return "рахунок"
        case .category: return "категорію"
        case .transaction: return "транзакцію"
        case .budget: return "бюджет"
        case .folder: return "теку"
        case .channel: return "канал"
        }
    }

    var ukList: String {
        switch self {
        case .task: return "Задачі"
        case .goal: return "Цілі"
        case .project: return "Проєкти"
        case .habit: return "Звички"
        case .note: return "Нотатки"
        case .book: return "Книги"
        case .account: return "Рахунки"
        case .category: return "Категорії"
        case .transaction: return "Транзакції"
        case .budget: return "Бюджети"
        case .folder: return "Теки"
        case .channel: return "Канали"
        }
    }

    var ukEmpty: String {
        switch self {
        case .task: return "Відкритих задач немає."
        case .goal: return "Цілей немає."
        case .project: return "Проєктів немає."
        case .habit: return "Звичок немає."
        case .note: return "Нотаток немає."
        case .book: return "Книг немає."
        case .account: return "Рахунків немає."
        case .category: return "Категорій немає."
        case .transaction: return "Транзакцій немає."
        case .budget: return "Бюджетів немає."
        case .folder: return "Тек немає."
        case .channel: return "Каналів немає."
        }
    }
}

enum ChatVerb: String, Equatable, Sendable {
    case create
    case update
    case delete
    case list
    case complete
}

struct ChatNamedItem: Equatable, Sendable {
    var entity: ChatEntityKind
    var clientId: String
    var name: String
    var extra: [String: String]
}

struct ChatCatalog: Equatable, Sendable {
    var items: [ChatNamedItem]

    static let empty = ChatCatalog(items: [])

    func of(_ kind: ChatEntityKind) -> [ChatNamedItem] {
        items.filter { $0.entity == kind }
    }
}

struct ChatAction: Equatable, Sendable {
    var entity: ChatEntityKind
    var verb: ChatVerb
    var name: String
    var fields: [String: String]

    static func create(_ entity: ChatEntityKind, _ name: String, fields: [String: String] = [:]) -> ChatAction {
        ChatAction(entity: entity, verb: .create, name: name, fields: fields)
    }
}

struct ChatTurnResult: Equatable, Sendable {
    var reply: String
    var actions: [ChatAction]
    var usedStub: Bool
    var nlu: NluResult? = nil
    /// Developer diagnostics: why this turn stubbed, clarified, or executed.
    var routingReason: String = ""
}

enum ChatIntent {
    static func parse(_ text: String) -> ChatAction? {
        parseAll(text).first
    }

    static func parseAll(_ text: String) -> [ChatAction] {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return [] }
        if let nested = parseProjectTask(trimmed) { return nested }
        if let multi = parseMulti(trimmed) { return multi }
        if let joined = parseConjunction(trimmed) { return joined }
        if let one = parseOne(trimmed) { return [one] }
        if let bare = parseBareTask(trimmed) { return [bare] }
        return []
    }

    /// Clauses that can be classified on their own (`і` / `та` / `;` / newline).
    static func independentClauses(_ text: String) -> [String] {
        splitClauses(text)
    }

    /// Prefer a phrase parse when it found several commands or a task inside a project.
    static func prefersPhrase(_ phrase: [ChatAction], over mapped: [ChatAction]) -> Bool {
        guard !phrase.isEmpty else { return false }
        if phrase.count > mapped.count { return true }
        if phrase.contains(where: { $0.fields["project"] != nil }) { return true }
        return mapped.isEmpty
    }

    static func stub(userText: String, catalog: ChatCatalog) -> ChatTurnResult {
        let actions = parseAll(userText)
        let reply: String
        let reason: String
        if actions.isEmpty {
            reply = "Немає моделі на пристрої. Напишіть «ціль: chat-goal-1» або «задача: chat-task-1».\n\(stubNote)"
            reason = "phrase_stub_no_parse"
        } else {
            reply = actions.map { replyLine($0, catalog: catalog) }.joined(separator: "\n") + "\n" + stubNote
            reason = "phrase_stub_parsed \(actions.map { "\($0.entity.rawValue)_\($0.verb.rawValue)" }.joined(separator: ","))"
        }
        return ChatTurnResult(reply: reply, actions: actions, usedStub: true, routingReason: reason)
    }

    static func mergeProviderReply(_ raw: String, userText: String, catalog: ChatCatalog) -> ChatTurnResult {
        let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        if let parsed = extractJSON(from: trimmed) {
            return ChatTurnResult(
                reply: parsed.reply,
                actions: parsed.actions,
                usedStub: false,
                routingReason: "provider_json"
            )
        }
        let fallback = stub(userText: userText, catalog: catalog)
        let reply = trimmed.isEmpty ? fallback.reply : trimmed
        return ChatTurnResult(
            reply: reply,
            actions: fallback.actions,
            usedStub: false,
            routingReason: "provider_text \(fallback.routingReason)"
        )
    }

    static func match(_ query: String, in items: [ChatNamedItem], preferOpen: Bool) -> ChatNamedItem? {
        let needle = query.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard !needle.isEmpty else { return nil }
        let pool: [ChatNamedItem]
        if preferOpen {
            let open = items.filter { $0.extra["completed"] != "true" }
            pool = open.isEmpty ? items : open
        } else {
            pool = items
        }
        return pool.first { $0.name.lowercased().contains(needle) }
            ?? pool.first { needle.contains($0.name.lowercased()) }
            ?? items.first { $0.name.lowercased().contains(needle) }
            ?? items.first { needle.contains($0.name.lowercased()) }
    }

    private static let stubNote = "Відповідь з заглушки на пристрої — сервер OpenLife інференс не запускає."

    private static func parseMulti(_ text: String) -> [ChatAction]? {
        let parts = text
            .replacingOccurrences(of: ";", with: "\n")
            .split(whereSeparator: \.isNewline)
            .map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
            .filter { !$0.isEmpty }
        guard parts.count > 1 else { return nil }
        let parsed = parts.flatMap { parseAll($0) }
        return parsed.isEmpty ? nil : parsed
    }

    private static func parseConjunction(_ text: String) -> [ChatAction]? {
        let parts = splitClauses(text)
        guard parts.count > 1 else { return nil }
        var actions: [ChatAction] = []
        var lastProject: String?
        for part in parts {
            if let nested = parseProjectTask(part) {
                actions.append(contentsOf: nested)
                lastProject = nested.last?.fields["project"] ?? lastProject
                continue
            }
            if var one = parseOne(part) ?? parseBareTask(part) {
                if one.entity == .project, one.verb == .create {
                    lastProject = one.name
                }
                if one.entity == .task, one.verb == .create, one.fields["project"] == nil, let lastProject {
                    one.fields["project"] = lastProject
                }
                actions.append(one)
                continue
            }
            return nil
        }
        return actions.isEmpty ? nil : actions
    }

    /// `в проєкті "покупка авто" створи задачу "порахувати всі гроші"`
    private static func parseProjectTask(_ text: String) -> [ChatAction]? {
        let pattern = #"(?i)^(?:в|у)\s+(?:проєкті|проекті|проєкт|проект)\s+(.+?)\s+(?:створи(?:ти|в|ла)?|додай|додати|додав|додала)\s+(?:задачу|завдання|task)\s+(.+)$"#
        guard let regex = try? NSRegularExpression(pattern: pattern) else { return nil }
        let range = NSRange(text.startIndex..<text.endIndex, in: text)
        guard let match = regex.firstMatch(in: text, range: range),
              match.numberOfRanges == 3,
              let projectRange = Range(match.range(at: 1), in: text),
              let taskRange = Range(match.range(at: 2), in: text)
        else { return nil }
        let project = cleanName(String(text[projectRange]))
        let task = cleanName(String(text[taskRange]))
        guard !project.isEmpty, !task.isEmpty else { return nil }
        return [
            .create(.project, project),
            .create(.task, task, fields: ["project": project]),
        ]
    }

    private static func parseBareTask(_ text: String) -> ChatAction? {
        let lower = text.lowercased()
        let prefixes = ["задачу ", "завдання ", "task "]
        for prefix in prefixes where lower.hasPrefix(prefix) {
            let name = cleanName(String(text.dropFirst(prefix.count)))
            if !name.isEmpty { return .create(.task, name) }
        }
        return nil
    }

    private static func splitClauses(_ text: String) -> [String] {
        var parts: [String] = []
        var current = ""
        var quote: Character?
        let chars = Array(text)
        var i = 0
        while i < chars.count {
            let ch = chars[i]
            if let active = quote {
                current.append(ch)
                if ch == active { quote = nil }
                i += 1
                continue
            }
            if ch == "\"" || ch == "«" || ch == "“" {
                quote = ch == "«" ? "»" : (ch == "“" ? "”" : ch)
                current.append(ch)
                i += 1
                continue
            }
            if ch == ";" || ch == "\n" {
                let trimmed = current.trimmingCharacters(in: .whitespacesAndNewlines)
                if !trimmed.isEmpty { parts.append(trimmed) }
                current = ""
                i += 1
                continue
            }
            if let skipped = conjunctionLength(chars, at: i) {
                let trimmed = current.trimmingCharacters(in: .whitespacesAndNewlines)
                if !trimmed.isEmpty { parts.append(trimmed) }
                current = ""
                i += skipped
                continue
            }
            current.append(ch)
            i += 1
        }
        let trimmed = current.trimmingCharacters(in: .whitespacesAndNewlines)
        if !trimmed.isEmpty { parts.append(trimmed) }
        return parts
    }

    private static func conjunctionLength(_ chars: [Character], at index: Int) -> Int? {
        let rest = String(chars[index...]).lowercased()
        for token in [" і ", " та ", " and ", ", і ", ", та "] {
            if rest.hasPrefix(token) { return token.count }
        }
        return nil
    }

    private static func cleanName(_ raw: String) -> String {
        var name = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        let pairs: [(Character, Character)] = [("\"", "\""), ("«", "»"), ("“", "”"), ("'", "'")]
        for (open, close) in pairs {
            if name.first == open, name.last == close, name.count >= 2 {
                name = String(name.dropFirst().dropLast()).trimmingCharacters(in: .whitespacesAndNewlines)
                break
            }
        }
        while name.last == "." || name.last == "!" || name.last == "?" {
            name = String(name.dropLast()).trimmingCharacters(in: .whitespacesAndNewlines)
        }
        return name
    }

    private static func parseOne(_ trimmed: String) -> ChatAction? {
        let lower = trimmed.lowercased()
        if let kind = listKind(lower) {
            return ChatAction(entity: kind, verb: .list, name: "", fields: [:])
        }
        if let action = parsePrefixed(trimmed, verb: .complete, specs: completeSpecs) {
            return action
        }
        if let action = parsePrefixed(trimmed, verb: .delete, specs: deleteSpecs) {
            return action
        }
        if let action = parseUpdate(trimmed) {
            return action
        }
        if let action = parsePrefixed(trimmed, verb: .create, specs: createSpecs) {
            return action
        }
        if let txn = parseTransactionShortcut(trimmed) {
            return txn
        }
        if lower.hasPrefix("купити ") || lower.hasPrefix("купи ") {
            return ChatAction.create(.task, trimmed)
        }
        return nil
    }

    private static func parsePrefixed(_ original: String, verb: ChatVerb, specs: [(ChatEntityKind, [String])]) -> ChatAction? {
        for (kind, prefixes) in specs {
            if let rest = after(original, prefixes: prefixes) {
                if verb == .update {
                    let parts = splitRename(rest)
                    return ChatAction(entity: kind, verb: .update, name: parts.newName, fields: ["query": parts.query])
                }
                return ChatAction(entity: kind, verb: verb, name: cleanName(rest), fields: [:])
            }
        }
        return nil
    }

    private static func parseUpdate(_ original: String) -> ChatAction? {
        parsePrefixed(original, verb: .update, specs: updateSpecs)
    }

    private static func parseTransactionShortcut(_ original: String) -> ChatAction? {
        let lower = original.lowercased()
        let expense = ["витрата ", "витратити ", "expense "]
        let income = ["дохід ", "доход ", "income "]
        for (prefixes, type) in [(expense, "expense"), (income, "income")] {
            if let rest = after(original, prefixes: prefixes) {
                let (amount, note) = splitAmount(rest)
                var fields = ["type": type]
                if let amount { fields["amount"] = amount }
                return ChatAction.create(.transaction, note, fields: fields)
            }
        }
        if lower.hasPrefix("tx:") || lower.hasPrefix("транзакція:") {
            return nil
        }
        return nil
    }

    private static func splitAmount(_ rest: String) -> (String?, String) {
        let parts = rest.split(separator: " ", maxSplits: 1, omittingEmptySubsequences: true)
        guard let first = parts.first else { return (nil, rest) }
        let token = String(first).replacingOccurrences(of: ",", with: ".")
        if Double(token) != nil {
            let note = parts.count > 1 ? String(parts[1]) : rest
            return (token, note)
        }
        return (nil, rest)
    }

    private static func splitRename(_ rest: String) -> (query: String, newName: String) {
        let lower = rest.lowercased()
        if let range = lower.range(of: " на ") {
            let query = String(rest[..<range.lowerBound]).trimmingCharacters(in: .whitespaces)
            let name = String(rest[range.upperBound...]).trimmingCharacters(in: .whitespaces)
            if !query.isEmpty, !name.isEmpty { return (query, name) }
        }
        if let idx = rest.firstIndex(of: ":") {
            let query = String(rest[..<idx]).trimmingCharacters(in: .whitespaces)
            let name = String(rest[rest.index(after: idx)...]).trimmingCharacters(in: .whitespaces)
            if !query.isEmpty, !name.isEmpty { return (query, name) }
        }
        return (rest, rest)
    }

    private static func listKind(_ lower: String) -> ChatEntityKind? {
        let map: [String: ChatEntityKind] = [
            "задачі": .task, "список задач": .task, "список завдань": .task, "що в задачах": .task, "list tasks": .task,
            "цілі": .goal, "список цілей": .goal, "list goals": .goal,
            "проєкти": .project, "проекти": .project, "список проєктів": .project, "list projects": .project,
            "звички": .habit, "список звичок": .habit, "list habits": .habit,
            "нотатки": .note, "список нотаток": .note, "list notes": .note,
            "книги": .book, "фінанси книги": .book, "list books": .book,
            "рахунки": .account, "list accounts": .account,
            "категорії": .category, "list categories": .category,
            "транзакції": .transaction, "list transactions": .transaction,
            "бюджети": .budget, "list budgets": .budget,
            "теки": .folder, "папки": .folder, "список тек": .folder, "list folders": .folder,
            "канали": .channel, "список каналів": .channel, "list channels": .channel,
        ]
        return map[lower]
    }

    private static let createSpecs: [(ChatEntityKind, [String])] = [
        (.goal, ["ціль:", "цілі:", "створи ціль", "створити ціль", "створив ціль", "додай ціль", "додати ціль", "goal:"]),
        (.project, ["проєкт:", "проект:", "створи проєкт", "створити проєкт", "створи проект", "створив проєкт", "створила проєкт", "додай проєкт", "project:"]),
        (.habit, ["звичка:", "створи звичку", "створити звичку", "додай звичку", "habit:"]),
        (.note, ["нотатка:", "нотатки:", "створи нотатку", "створити нотатку", "додай нотатку", "note:"]),
        (.book, ["книга:", "створи книгу", "створити книгу", "додай книгу", "book:"]),
        (.account, ["рахунок:", "створи рахунок", "створити рахунок", "додай рахунок", "account:"]),
        (.category, ["категорія:", "створи категорію", "створити категорію", "додай категорію", "category:"]),
        (.transaction, ["транзакція:", "створи транзакцію", "tx:"]),
        (.budget, ["бюджет:", "створи бюджет", "створити бюджет", "budget:"]),
        (.folder, ["тека:", "папка:", "створи теку", "створити теку", "додай теку", "folder:"]),
        (.channel, ["канал:", "створи канал", "створити канал", "додай канал", "channel:"]),
        (.task, ["задача:", "завдання:", "task:", "todo:", "створи задачу", "створити задачу", "створив задачу", "створила задачу", "додай задачу", "додати задачу", "додав задачу"]),
    ]

    private static let deleteSpecs: [(ChatEntityKind, [String])] = [
        (.goal, ["видали ціль", "видалити ціль", "delete goal"]),
        (.project, ["видали проєкт", "видалити проєкт", "видали проект", "delete project"]),
        (.habit, ["видали звичку", "видалити звичку", "delete habit"]),
        (.note, ["видали нотатку", "видалити нотатку", "delete note"]),
        (.book, ["видали книгу", "видалити книгу", "delete book"]),
        (.account, ["видали рахунок", "видалити рахунок", "delete account"]),
        (.category, ["видали категорію", "видалити категорію", "delete category"]),
        (.transaction, ["видали транзакцію", "видалити транзакцію", "delete transaction"]),
        (.budget, ["видали бюджет", "видалити бюджет", "delete budget"]),
        (.folder, ["видали теку", "видалити теку", "видали папку", "delete folder"]),
        (.channel, ["видали канал", "видалити канал", "delete channel"]),
        (.task, ["видали задачу", "видалити задачу", "delete task", "delete:"]),
    ]

    private static let updateSpecs: [(ChatEntityKind, [String])] = [
        (.goal, ["онови ціль", "перейменуй ціль", "update goal"]),
        (.project, ["онови проєкт", "перейменуй проєкт", "онови проект", "update project"]),
        (.habit, ["онови звичку", "перейменуй звичку", "update habit"]),
        (.note, ["онови нотатку", "перейменуй нотатку", "update note"]),
        (.book, ["онови книгу", "перейменуй книгу", "update book"]),
        (.account, ["онови рахунок", "перейменуй рахунок", "update account"]),
        (.category, ["онови категорію", "перейменуй категорію", "update category"]),
        (.transaction, ["онови транзакцію", "update transaction"]),
        (.budget, ["онови бюджет", "перейменуй бюджет", "update budget"]),
        (.folder, ["онови теку", "перейменуй теку", "перейменуй папку", "update folder"]),
        (.channel, ["онови канал", "перейменуй канал", "update channel"]),
        (.task, ["онови задачу", "перейменуй задачу", "update task"]),
    ]

    private static let completeSpecs: [(ChatEntityKind, [String])] = [
        (.habit, ["відміть звичку", "залогій звичку", "log habit"]),
        (.task, ["заверши задачу", "завершити задачу", "виконай задачу", "готово:", "виконано:", "complete task"]),
    ]

    /// User-visible line for a mapped action. Never re-parses `action.name` as a command phrase.
    static func replyLine(_ action: ChatAction, catalog: ChatCatalog) -> String {
        switch action.verb {
        case .create:
            let name = action.name.trimmingCharacters(in: .whitespacesAndNewlines)
            if name.isEmpty {
                return "Як назвати \(action.entity.ukCreate)?"
            }
            if action.entity == .task, let project = action.fields["project"], !project.isEmpty {
                return "Створив задачу «\(action.name)» у проєкті «\(project)». Збережу на хості при sync."
            }
            return "Створив \(action.entity.ukCreate) «\(action.name)». Збережу на хості при sync."
        case .update:
            let query = action.fields["query"] ?? action.name
            let trimmedQuery = query.trimmingCharacters(in: .whitespacesAndNewlines)
            if trimmedQuery.isEmpty {
                return "Яку \(action.entity.ukCreate) оновити?"
            }
            if let match = match(query, in: catalog.of(action.entity), preferOpen: false) {
                return "Оновив \(action.entity.ukCreate) «\(match.name)» → «\(action.name)»."
            }
            return "Не знайшов \(action.entity.ukCreate) «\(query)». Напишіть точнішу назву."
        case .delete:
            let name = action.name.trimmingCharacters(in: .whitespacesAndNewlines)
            if name.isEmpty {
                return "Яку \(action.entity.ukCreate) видалити?"
            }
            if let match = match(action.name, in: catalog.of(action.entity), preferOpen: false) {
                return "Видалив \(action.entity.ukCreate) «\(match.name)»."
            }
            return "Не знайшов \(action.entity.ukCreate) «\(action.name)». Напишіть точнішу назву."
        case .list:
            return listReply(action.entity, catalog.of(action.entity))
        case .complete:
            let name = action.name.trimmingCharacters(in: .whitespacesAndNewlines)
            if name.isEmpty {
                if action.entity == .habit {
                    return "Яку звичку відмітити?"
                }
                return "Яку \(action.entity.ukCreate) завершити?"
            }
            let preferOpen = action.entity == .task
            if let match = match(action.name, in: catalog.of(action.entity), preferOpen: preferOpen) {
                if action.entity == .habit {
                    return "Відмітив звичку «\(match.name)»."
                }
                return "Позначив «\(match.titleOrName)» виконаною."
            }
            return "Не знайшов \(action.entity.ukCreate) «\(action.name)». Напишіть точнішу назву."
        }
    }

    /// Whether `ChatEngine` should persist this action. List is reply-only; mutations need a target.
    static func shouldApply(_ action: ChatAction, catalog: ChatCatalog) -> Bool {
        switch action.verb {
        case .list:
            return false
        case .create:
            return !action.name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        case .update:
            let query = action.fields["query"] ?? action.name
            let name = action.name.trimmingCharacters(in: .whitespacesAndNewlines)
            return !name.isEmpty
                && match(query, in: catalog.of(action.entity), preferOpen: false) != nil
        case .delete:
            return match(action.name, in: catalog.of(action.entity), preferOpen: false) != nil
        case .complete:
            let preferOpen = action.entity == .task
            return match(action.name, in: catalog.of(action.entity), preferOpen: preferOpen) != nil
        }
    }

    private static func listReply(_ kind: ChatEntityKind, _ items: [ChatNamedItem]) -> String {
        let visible: [ChatNamedItem]
        if kind == .task {
            visible = items.filter { $0.extra["completed"] != "true" }
        } else {
            visible = items
        }
        if visible.isEmpty { return kind.ukEmpty }
        let lines = visible.enumerated().map { "\($0.offset + 1). \($0.element.name)" }
        return kind.ukList + ":\n" + lines.joined(separator: "\n")
    }

    private static func after(_ original: String, prefixes: [String]) -> String? {
        let lower = original.lowercased()
        for prefix in prefixes {
            if lower.hasPrefix(prefix) {
                var rest = String(original.dropFirst(prefix.count))
                while rest.hasPrefix(":") || rest.hasPrefix("-") || rest.hasPrefix(" ") {
                    rest = String(rest.dropFirst())
                }
                let trimmed = rest.trimmingCharacters(in: .whitespacesAndNewlines)
                if !trimmed.isEmpty { return trimmed }
            }
        }
        return nil
    }

    private static func extractJSON(from raw: String) -> ChatTurnResult? {
        let block: String
        if let start = raw.range(of: "```openlife"),
           let end = raw.range(of: "```", range: start.upperBound..<raw.endIndex) {
            block = String(raw[start.upperBound..<end.lowerBound])
        } else if raw.trimmingCharacters(in: .whitespacesAndNewlines).hasPrefix("{") {
            block = raw
        } else {
            return nil
        }
        guard let data = block.trimmingCharacters(in: .whitespacesAndNewlines).data(using: .utf8),
              let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            return nil
        }
        let rawActions = obj["actions"] as? [[String: Any]]
        let reply: String
        if let text = (obj["reply"] as? String)?.trimmingCharacters(in: .whitespacesAndNewlines),
           !text.isEmpty
        {
            reply = text
        } else if let text = (obj["message"] as? String)?.trimmingCharacters(in: .whitespacesAndNewlines),
                  !text.isEmpty
        {
            reply = text
        } else {
            reply = ChatMessageDisplay.shortAssistantFallback(hasActions: rawActions != nil)
        }
        var actions: [ChatAction] = []
        if let rawActions {
            for item in rawActions {
                if let action = decodeAction(item) {
                    actions.append(action)
                }
            }
        }
        return ChatTurnResult(reply: reply, actions: actions, usedStub: false)
    }

    private static func decodeAction(_ item: [String: Any]) -> ChatAction? {
        let op = (item["op"] as? String)?.lowercased() ?? ""
        let title = (item["title"] as? String)
            ?? (item["name"] as? String)
            ?? (item["query"] as? String)
            ?? ""
        var fields: [String: String] = [:]
        for (key, value) in item {
            if ["op", "title", "name", "query", "entity"].contains(key) { continue }
            if let text = value as? String {
                fields[key] = text
            } else if let num = value as? NSNumber {
                fields[key] = num.stringValue
            }
        }
        if let entityRaw = item["entity"] as? String,
           let kind = ChatEntityKind(rawValue: entityRaw.lowercased()),
           let verb = ChatVerb(rawValue: op) {
            return ChatAction(entity: kind, verb: verb, name: title, fields: fields)
        }
        switch op {
        case "create_task":
            return title.isEmpty ? nil : .create(.task, title, fields: fields)
        case "complete_task":
            return title.isEmpty ? nil : ChatAction(entity: .task, verb: .complete, name: title, fields: fields)
        case "delete_task":
            return title.isEmpty ? nil : ChatAction(entity: .task, verb: .delete, name: title, fields: fields)
        case "list_tasks":
            return ChatAction(entity: .task, verb: .list, name: "", fields: [:])
        default:
            return decodeCompoundOp(op, title: title, fields: &fields, item: item)
        }
    }

    private static func decodeCompoundOp(
        _ op: String,
        title: String,
        fields: inout [String: String],
        item: [String: Any]
    ) -> ChatAction? {
        let parts = op.split(separator: "_", maxSplits: 1).map(String.init)
        guard parts.count == 2 else { return nil }
        let verb: ChatVerb?
        switch parts[0] {
        case "create": verb = .create
        case "update": verb = .update
        case "delete": verb = .delete
        case "list": verb = .list
        case "log", "complete": verb = .complete
        default: verb = nil
        }
        guard let verb else { return nil }
        let kind: ChatEntityKind?
        switch parts[1] {
        case "task", "tasks": kind = .task
        case "goal", "goals": kind = .goal
        case "project", "projects": kind = .project
        case "habit", "habits": kind = .habit
        case "note", "notes": kind = .note
        case "book", "books": kind = .book
        case "account", "accounts": kind = .account
        case "category", "categories": kind = .category
        case "transaction", "transactions": kind = .transaction
        case "budget", "budgets": kind = .budget
        case "folder", "folders": kind = .folder
        case "channel", "channels": kind = .channel
        default: kind = nil
        }
        guard let kind else { return nil }
        if verb != .list, title.isEmpty { return nil }
        if verb == .update {
            fields["query"] = (item["query"] as? String) ?? title
        }
        return ChatAction(entity: kind, verb: verb, name: title, fields: fields)
    }
}

private extension ChatNamedItem {
    var titleOrName: String { name }
}
