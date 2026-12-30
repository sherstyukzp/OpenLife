import Foundation

enum NluToChat {
    static func turn(userText: String, nlu: NluResult, catalog: ChatCatalog) -> ChatTurnResult {
        let actions = mapActions(nlu)
        let body: String
        if actions.isEmpty {
            let pct = Int(nlu.confidence * 100)
            body = "Розпізнав «\(nlu.intent)» (\(pct)%): \(nlu.slots)"
        } else {
            body = actions.map { stubLine($0, catalog: catalog) }.joined(separator: "\n")
        }
        return ChatTurnResult(reply: body, actions: actions, usedStub: false)
    }

    private static func mapActions(_ nlu: NluResult) -> [ChatAction] {
        let name = nlu.slots["NAME"] ?? nlu.slots["NOTE"] ?? ""
        let query = nlu.slots["NAME"] ?? ""
        switch nlu.intent {
        case "task_create":
            return [.create(.task, name)]
        case "task_complete":
            return [ChatAction(entity: .task, verb: .complete, name: query, fields: [:])]
        case "task_delete":
            return [ChatAction(entity: .task, verb: .delete, name: query, fields: [:])]
        case "task_list":
            return [ChatAction(entity: .task, verb: .list, name: "", fields: [:])]
        case "goal_create":
            return [.create(.goal, name)]
        case "goal_list":
            return [ChatAction(entity: .goal, verb: .list, name: "", fields: [:])]
        case "habit_create":
            return [.create(.habit, name)]
        default:
            return []
        }
    }

    private static func stubLine(_ action: ChatAction, catalog: ChatCatalog) -> String {
        ChatIntent.stub(userText: action.name.isEmpty ? " " : action.name, catalog: catalog)
            .reply
            .split(separator: "\n")
            .first
            .map(String.init) ?? ""
    }

}