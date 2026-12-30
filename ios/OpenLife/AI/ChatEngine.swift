import Foundation

/// Runs one chat turn on the client. Never calls OpenLife for tokens.
struct ChatEngine {
    var provider = ProviderChatClient()
    var api = APIClient()
    var nlu: NluEngine?

    @MainActor
    func complete(
        userText: String,
        history: [LocalMessage],
        catalog: ChatCatalog,
        llm: LLMRuntimeSnapshot,
        host: String?,
        token: String?,
        apply: ((ChatAction) throws -> Void)? = nil
    ) async -> ChatTurnResult {
        let stub = ChatIntent.stub(userText: userText, catalog: catalog)
        let result: ChatTurnResult
        switch llm.mode {
        case .onDevice:
            if let nlu, let predicted = await nlu.predict(userText) {
                result = NluToChat.turn(userText: userText, nlu: predicted, catalog: catalog)
            } else {
                result = stub
            }
        case .lanSidecar, .ownProvider:
            let key = await resolveKey(llm: llm, host: host, token: token)
            guard let key, !key.apiKey.isEmpty else {
                result = stub
                break
            }
            do {
                var messages: [(role: String, content: String)] = [
                    (role: "system", content: ChatSystemPrompt.text),
                ]
                var prior = Array(history.suffix(20))
                if prior.last?.role == .user, prior.last?.content == userText {
                    prior.removeLast()
                }
                for item in prior {
                    messages.append((role: item.role.rawValue, content: item.content))
                }
                messages.append((role: "user", content: userText))
                let raw = try await provider.complete(
                    kind: key.kind,
                    baseURL: key.baseURL,
                    apiKey: key.apiKey,
                    model: key.model,
                    messages: messages
                )
                result = ChatIntent.mergeProviderReply(raw, userText: userText, catalog: catalog)
            } catch {
                result = stub
            }
        }
        if let apply {
            for action in result.actions {
                try? apply(action)
            }
        }
        return result
    }

    private func resolveKey(
        llm: LLMRuntimeSnapshot,
        host: String?,
        token: String?
    ) async -> ResolvedProviderKey? {
        if llm.hasKey, let local = llm.localKey, !local.isEmpty {
            return ResolvedProviderKey(
                kind: llm.ownKind,
                baseURL: llm.baseURL,
                model: llm.model,
                apiKey: local
            )
        }
        guard let host, let token else { return nil }
        do {
            let remote = try await api.llmKey(baseURL: host, token: token)
            guard remote.hasKey == true, let apiKey = remote.apiKey, !apiKey.isEmpty else {
                return nil
            }
            let kind = OwnProviderKind(rawValue: remote.kind ?? "") ?? llm.ownKind
            return ResolvedProviderKey(
                kind: kind,
                baseURL: remote.baseURL ?? llm.baseURL,
                model: remote.model ?? llm.model,
                apiKey: apiKey
            )
        } catch {
            return nil
        }
    }
}

struct ResolvedProviderKey: Sendable {
    var kind: OwnProviderKind
    var baseURL: String
    var model: String
    var apiKey: String
}

struct LLMRuntimeSnapshot: Sendable {
    var mode: InferenceMode
    var ownKind: OwnProviderKind
    var baseURL: String
    var model: String
    var hasKey: Bool
    var localKey: String?
}
