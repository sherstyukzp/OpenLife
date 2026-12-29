import Foundation

/// Runs one chat turn on the client. Never calls OpenLife for tokens.
struct ChatEngine: Sendable {
    var provider = ProviderChatClient()
    var api = APIClient()

    func complete(
        userText: String,
        history: [LocalMessage],
        tasks: [ChatTaskRef],
        llm: LLMRuntimeSnapshot,
        host: String?,
        token: String?
    ) async -> ChatTurnResult {
        let stub = ChatIntent.stub(userText: userText, tasks: tasks)
        switch llm.mode {
        case .onDevice:
            return stub
        case .lanSidecar, .ownProvider:
            let key = await resolveKey(llm: llm, host: host, token: token)
            guard let key, !key.apiKey.isEmpty else {
                return stub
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
                return ChatIntent.mergeProviderReply(raw, userText: userText, tasks: tasks)
            } catch {
                return stub
            }
        }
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
