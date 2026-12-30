import Foundation

enum NluToChat {
    static func turn(userText: String, nlu: NluResult, catalog: ChatCatalog) -> ChatTurnResult {
        let actions = mapActions(nlu)
        let body: String
        if actions.isEmpty {
            if isNoop(nlu.intent) {
                body = "Не розпізнав команду."
            } else {
                let pct = Int(nlu.confidence * 100)
                body = "Розпізнав «\(nlu.intent)» (\(pct)%): \(nlu.slots)"
            }
        } else {
            body = actions.map { stubLine($0, catalog: catalog) }.joined(separator: "\n")
        }
        return ChatTurnResult(reply: body, actions: actions, usedStub: false, nlu: nlu)
    }

    /// Pack verbs `{entity}_{create|list|update|delete}` plus complete/log and income/expense aliases.
    static func mapActions(_ nlu: NluResult) -> [ChatAction] {
        let (intent, extraType) = normalizeIntent(nlu.intent)
        if isNoop(intent) { return [] }

        let name = nlu.slots["NAME"] ?? nlu.slots["NOTE"] ?? nlu.slots["QUERY"] ?? ""
        let query = nlu.slots["QUERY"] ?? nlu.slots["NAME"] ?? ""
        let newName = nlu.slots["NEW_NAME"] ?? ""

        guard let (entityRaw, verb) = splitIntent(intent),
              let kind = entityKind(entityRaw)
        else {
            return []
        }

        switch verb {
        case "create":
            var fields: [String: String] = extraFields(nlu.slots, skip: ["NAME", "NOTE", "QUERY", "NEW_NAME"])
            var actionName = name
            if kind == .transaction {
                if let amount = nlu.slots["AMOUNT"] { fields["amount"] = amount }
                fields["type"] = extraType ?? transactionType(nlu.slots["TYPE"])
                actionName = nlu.slots["NOTE"] ?? name
            }
            return [.create(kind, actionName, fields: fields)]
        case "list":
            return [ChatAction(entity: kind, verb: .list, name: "", fields: [:])]
        case "update":
            var fields = ["query": query]
            if let note = nlu.slots["NOTE"] { fields["notes"] = note }
            return [ChatAction(
                entity: kind,
                verb: .update,
                name: newName.isEmpty ? name : newName,
                fields: fields
            )]
        case "delete":
            return [ChatAction(entity: kind, verb: .delete, name: query, fields: [:])]
        case "complete", "log":
            return [ChatAction(entity: kind, verb: .complete, name: query, fields: [:])]
        default:
            return []
        }
    }

    private static func normalizeIntent(_ intent: String) -> (String, String?) {
        switch intent {
        case "habit_log":
            return ("habit_complete", nil)
        case "income_create":
            return ("transaction_create", "income")
        case "expense_create":
            return ("transaction_create", "expense")
        default:
            return (intent, nil)
        }
    }

    private static func isNoop(_ intent: String) -> Bool {
        switch intent {
        case "other", "confirm_yes", "confirm_no", "cancel":
            return true
        default:
            return false
        }
    }

    private static func splitIntent(_ intent: String) -> (String, String)? {
        guard let idx = intent.lastIndex(of: "_") else { return nil }
        let entity = String(intent[..<idx])
        let verb = String(intent[intent.index(after: idx)...])
        return (entity, verb)
    }

    private static func entityKind(_ raw: String) -> ChatEntityKind? {
        switch raw {
        case "task": return .task
        case "goal": return .goal
        case "project": return .project
        case "habit": return .habit
        case "note": return .note
        case "book": return .book
        case "account": return .account
        case "category": return .category
        case "transaction": return .transaction
        case "budget": return .budget
        case "folder": return .folder
        case "channel": return .channel
        case "tag", "tags", "person", "people":
            return nil
        default:
            return nil
        }
    }

    private static func transactionType(_ raw: String?) -> String {
        let t = (raw ?? "").lowercased()
        if t.contains("income") || t.contains("дохід") || t.contains("доход") {
            return "income"
        }
        return "expense"
    }

    private static func extraFields(_ slots: [String: String], skip: [String]) -> [String: String] {
        var out: [String: String] = [:]
        for (key, value) in slots where !skip.contains(key) {
            out[key.lowercased()] = value
        }
        return out
    }

    private static func stubLine(_ action: ChatAction, catalog: ChatCatalog) -> String {
        ChatIntent.stub(userText: action.name.isEmpty ? " " : action.name, catalog: catalog)
            .reply
            .split(separator: "\n")
            .first
            .map(String.init) ?? ""
    }
}
