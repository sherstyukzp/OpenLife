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

struct ChatTaskRef: Equatable, Sendable {
    var clientId: String
    var title: String
    var completed: Bool
}

enum ChatAction: Equatable, Sendable {
    case createTask(String)
    case completeTask(String)
    case deleteTask(String)
    case listTasks
}

struct ChatTurnResult: Equatable, Sendable {
    var reply: String
    var actions: [ChatAction]
    var usedStub: Bool
}

enum ChatIntent {
    static func parse(_ text: String) -> ChatAction? {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return nil }
        let lower = trimmed.lowercased()

        if matchesList(lower) {
            return .listTasks
        }
        if let rest = after(trimmed, prefixes: ["заверши задачу", "завершити задачу", "виконай задачу", "готово:", "виконано:", "complete task"]) {
            return .completeTask(rest)
        }
        if let rest = after(trimmed, prefixes: ["видали задачу", "видалити задачу", "delete task", "delete:"]) {
            return .deleteTask(rest)
        }
        if let rest = after(trimmed, prefixes: ["задача:", "завдання:", "task:", "todo:", "створи задачу", "створити задачу", "додай задачу", "додати задачу"]) {
            return .createTask(rest)
        }
        if lower.hasPrefix("купити ") || lower.hasPrefix("купи ") {
            return .createTask(trimmed)
        }
        return nil
    }

    static func stub(userText: String, tasks: [ChatTaskRef]) -> ChatTurnResult {
        let action = parse(userText)
        let actions = action.map { [$0] } ?? []
        let reply: String
        switch action {
        case .createTask(let title):
            reply = "Створив задачу «\(title)». Збережу на хості при sync.\n\(stubNote)"
        case .completeTask(let query):
            if let match = matchTask(query, in: tasks, preferOpen: true) {
                reply = "Позначив «\(match.title)» виконаною.\n\(stubNote)"
            } else {
                reply = "Не знайшов задачу «\(query)».\n\(stubNote)"
            }
        case .deleteTask(let query):
            if let match = matchTask(query, in: tasks, preferOpen: false) {
                reply = "Видалив задачу «\(match.title)».\n\(stubNote)"
            } else {
                reply = "Не знайшов задачу «\(query)».\n\(stubNote)"
            }
        case .listTasks:
            reply = listReply(tasks) + "\n" + stubNote
        case nil:
            reply = "Немає моделі на пристрої. Напишіть «задача: Купити молоко» — я створю її в цьому каналі.\n\(stubNote)"
        }
        return ChatTurnResult(reply: reply, actions: actions, usedStub: true)
    }

    static func mergeProviderReply(_ raw: String, userText: String, tasks: [ChatTaskRef]) -> ChatTurnResult {
        let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        if let parsed = extractJSON(from: trimmed) {
            return ChatTurnResult(reply: parsed.reply, actions: parsed.actions, usedStub: false)
        }
        let fallback = stub(userText: userText, tasks: tasks)
        let reply = trimmed.isEmpty ? fallback.reply : trimmed
        return ChatTurnResult(reply: reply, actions: fallback.actions, usedStub: false)
    }

    static func matchTask(_ query: String, in tasks: [ChatTaskRef], preferOpen: Bool) -> ChatTaskRef? {
        let needle = query.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard !needle.isEmpty else { return nil }
        let pool = preferOpen ? tasks.filter { !$0.completed } : tasks
        return (pool + tasks).first { $0.title.lowercased().contains(needle) }
            ?? (pool + tasks).first { needle.contains($0.title.lowercased()) }
    }

    private static let stubNote = "Відповідь з заглушки на пристрої — сервер OpenLife інференс не запускає."

    private static func matchesList(_ lower: String) -> Bool {
        ["задачі", "список задач", "список завдань", "що в задачах", "list tasks"].contains(lower)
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

    private static func listReply(_ tasks: [ChatTaskRef]) -> String {
        let open = tasks.filter { !$0.completed }
        if open.isEmpty {
            return "Відкритих задач немає."
        }
        let lines = open.enumerated().map { "\($0.offset + 1). \($0.element.title)" }
        return "Задачі:\n" + lines.joined(separator: "\n")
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
        let reply = (obj["reply"] as? String)?.trimmingCharacters(in: .whitespacesAndNewlines)
            ?? raw
        var actions: [ChatAction] = []
        if let rawActions = obj["actions"] as? [[String: Any]] {
            for item in rawActions {
                let op = (item["op"] as? String)?.lowercased() ?? ""
                let title = (item["title"] as? String) ?? (item["query"] as? String) ?? ""
                switch op {
                case "create_task":
                    if !title.isEmpty { actions.append(.createTask(title)) }
                case "complete_task":
                    if !title.isEmpty { actions.append(.completeTask(title)) }
                case "delete_task":
                    if !title.isEmpty { actions.append(.deleteTask(title)) }
                case "list_tasks":
                    actions.append(.listTasks)
                default:
                    break
                }
            }
        }
        return ChatTurnResult(reply: reply, actions: actions, usedStub: false)
    }
}
