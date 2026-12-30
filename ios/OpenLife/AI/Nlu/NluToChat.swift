import Foundation

enum NluToChat {
    static func turn(userText: String, nlu: NluResult, catalog: ChatCatalog) -> ChatTurnResult {
        let mapped = mapActions(nlu)
        let phrase = ChatIntent.parseAll(userText)
        if ChatIntent.prefersPhrase(phrase, over: mapped) {
            return finish(
                actions: phrase,
                nlu: nlu,
                catalog: catalog,
                reason: "nlu_phrase_multi intent=\(nlu.intent)"
            )
        }
        if !mapped.isEmpty {
            return finish(
                actions: mapped,
                nlu: nlu,
                catalog: catalog,
                reason: "nlu_mapped intent=\(nlu.intent)"
            )
        }

        if !phrase.isEmpty {
            return finish(
                actions: phrase,
                nlu: nlu,
                catalog: catalog,
                reason: "nlu_phrase_fallback intent=\(nlu.intent)"
            )
        }

        if isNoop(nlu.intent) {
            return ChatTurnResult(
                reply: "Не розпізнав команду.",
                actions: [],
                usedStub: false,
                nlu: nlu,
                routingReason: "nlu_noop intent=\(nlu.intent)"
            )
        }

        return ChatTurnResult(
            reply: unimplementedReply(nlu),
            actions: [],
            usedStub: false,
            nlu: nlu,
            routingReason: "nlu_unimplemented intent=\(nlu.intent)"
        )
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

    private static func finish(
        actions: [ChatAction],
        nlu: NluResult,
        catalog: ChatCatalog,
        reason: String
    ) -> ChatTurnResult {
        let executable = actions.filter { ChatIntent.shouldApply($0, catalog: catalog) }
        let body = actions.map { ChatIntent.replyLine($0, catalog: catalog) }.joined(separator: "\n")
        let listed = actions.contains { $0.verb == .list }
        let outcome = listed || !executable.isEmpty ? "execute" : "clarify"
        let kinds = actions.map { "\($0.entity.rawValue)_\($0.verb.rawValue)" }.joined(separator: ",")
        return ChatTurnResult(
            reply: body,
            actions: executable,
            usedStub: false,
            nlu: nlu,
            routingReason: "\(reason) \(kinds) \(outcome)"
        )
    }

    private static func unimplementedReply(_ nlu: NluResult) -> String {
        let slots: String
        if nlu.slots.isEmpty {
            slots = "без слотів"
        } else {
            slots = nlu.slots
                .map { "\($0.key)=\($0.value)" }
                .sorted()
                .joined(separator: ", ")
        }
        return "Зрозумів як \(nlu.intent), але ще не вмію виконати. Слоти: \(slots)."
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
}
