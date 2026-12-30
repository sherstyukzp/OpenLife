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
            result = await completeOnDevice(
                userText: userText,
                catalog: catalog,
                nlu: nlu,
                phraseStub: stub
            )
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

    @MainActor
    private func completeOnDevice(
        userText: String,
        catalog: ChatCatalog,
        nlu: NluEngine?,
        phraseStub: ChatTurnResult
    ) async -> ChatTurnResult {
        let root = ModelStorePaths.modelsRoot
        let audit = CommandPackLocator.auditCommandPacks(root: root)
        let context = ChatOnDeviceRouting.Context(
            runnablePackVersion: audit.selected?.version,
            loadError: nlu?.lastLoadError,
            packAuditSummary: audit.selected == nil ? CommandPackLocator.auditSummary(audit) : nil,
            isModelLoaded: nlu?.isModelLoaded ?? false
        )
        OpenLifeDiagnostics.record(
            .chat,
            "onDevice turn userLen=\(userText.count) pack=\(context.runnablePackVersion ?? "none") "
                + "loaded=\(context.isModelLoaded) loadError=\(context.loadError ?? "none")"
        )
        if let audit = context.packAuditSummary {
            OpenLifeDiagnostics.record(.models, "local pack audit: \(audit)")
        }
        for rejection in audit.rejections.prefix(5) {
            OpenLifeDiagnostics.record(
                .models,
                "rejected \(rejection.version) @ \(rejection.path): "
                    + "\(rejection.reasons.joined(separator: ", ")) files=[\(rejection.files.joined(separator: ", "))]"
            )
        }
        guard let nlu else {
            let result = ChatOnDeviceRouting.fallback(
                userText: userText,
                catalog: catalog,
                context: context
            )
            logOnDeviceBranch(
                result: result,
                path: "nlu_engine_nil",
                predicted: nil,
                phraseStub: phraseStub
            )
            return result
        }
        let clauses = ChatIntent.independentClauses(userText)
        if clauses.count > 1 {
            let result = await completeOnDeviceClauses(
                clauses: clauses,
                catalog: catalog,
                nlu: nlu,
                context: context
            )
            logOnDeviceBranch(
                result: result,
                path: "nlu_multi_clause",
                predicted: result.nlu,
                phraseStub: phraseStub
            )
            return result
        }
        let predicted = await nlu.predict(userText)
        let result = ChatOnDeviceRouting.resolve(
            userText: userText,
            catalog: catalog,
            nlu: predicted,
            context: context
        )
        let path = predicted != nil ? "nlu_ok" : (context.runnablePackVersion != nil ? "nlu_predict_nil" : "no_runnable_pack")
        logOnDeviceBranch(result: result, path: path, predicted: predicted, phraseStub: phraseStub)
        return result
    }

    @MainActor
    private func completeOnDeviceClauses(
        clauses: [String],
        catalog: ChatCatalog,
        nlu: NluEngine,
        context: ChatOnDeviceRouting.Context
    ) async -> ChatTurnResult {
        var actions: [ChatAction] = []
        var replies: [String] = []
        var lastNlu: NluResult?
        var liveCatalog = catalog
        for clause in clauses {
            let predicted = await nlu.predict(clause)
            lastNlu = predicted ?? lastNlu
            var turn = ChatOnDeviceRouting.resolve(
                userText: clause,
                catalog: liveCatalog,
                nlu: predicted,
                context: context
            )
            if turn.actions.isEmpty {
                let phrase = ChatIntent.parseAll(clause)
                if !phrase.isEmpty {
                    turn = ChatIntent.stub(userText: clause, catalog: liveCatalog)
                }
            }
            actions.append(contentsOf: turn.actions)
            if !turn.reply.isEmpty {
                replies.append(turn.reply)
            }
            for action in turn.actions where action.verb == .create {
                liveCatalog.items.append(
                    ChatNamedItem(
                        entity: action.entity,
                        clientId: action.name,
                        name: action.name,
                        extra: action.fields
                    )
                )
            }
        }
        return ChatTurnResult(
            reply: replies.joined(separator: "\n"),
            actions: actions,
            usedStub: false,
            nlu: lastNlu,
            routingReason: "nlu_multi_clause count=\(clauses.count) applyCount=\(actions.count)"
        )
    }

    @MainActor
    private func logOnDeviceBranch(
        result: ChatTurnResult,
        path: String,
        predicted: NluResult?,
        phraseStub: ChatTurnResult
    ) {
        let applyCount = result.actions.count
        let outcome: String
        if result.usedStub {
            outcome = "stub"
        } else if result.routingReason.contains("unimplemented") {
            outcome = "unimplemented"
        } else if result.routingReason.contains("nlu_noop") {
            outcome = "unrecognized"
        } else if applyCount > 0 || result.routingReason.hasSuffix("execute") {
            outcome = "execute"
        } else {
            outcome = "clarify"
        }
        if result.reply.contains(ChatOnDeviceRouting.noModelPhrase) {
            OpenLifeDiagnostics.record(
                .chat,
                "BRANCH no_model_phrase path=\(path) why=\(result.routingReason) "
                    + "intent=\(predicted?.intent ?? "nil") "
                    + "stubHadActions=\(!phraseStub.actions.isEmpty) "
                    + "applyCount=\(applyCount)"
            )
        } else {
            OpenLifeDiagnostics.record(
                .chat,
                "BRANCH path=\(path) usedStub=\(result.usedStub) outcome=\(outcome) "
                    + "why=\(result.routingReason) "
                    + "intent=\(predicted?.intent ?? "nil") "
                    + "confidence=\(predicted.map { String(format: "%.2f", $0.confidence) } ?? "nil") "
                    + "applyCount=\(applyCount)"
            )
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
