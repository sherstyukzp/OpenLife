import Foundation

/// On-device chat routing when ONNX NLU is unavailable or returns no result.
enum ChatOnDeviceRouting {
  static let noModelPhrase = "Немає моделі на пристрої"

  struct Context: Equatable, Sendable {
    var runnablePackVersion: String?
    var loadError: String?
    var packAuditSummary: String?
    var isModelLoaded: Bool
  }

  static func resolve(
    userText: String,
    catalog: ChatCatalog,
    nlu: NluResult?,
    context: Context
  ) -> ChatTurnResult {
    if let nlu {
      // Pack loaded and NLU returned an intent: never fall through to the no-model stub.
      return NluToChat.turn(userText: userText, nlu: nlu, catalog: catalog)
    }
    return fallback(userText: userText, catalog: catalog, context: context)
  }

  static func fallback(
    userText: String,
    catalog: ChatCatalog,
    context: Context
  ) -> ChatTurnResult {
    let stub = ChatIntent.stub(userText: userText, catalog: catalog)
    if let version = context.runnablePackVersion {
      var detail = context.loadError ?? "інференс не повернув результат"
      if !context.isModelLoaded {
        detail = context.loadError ?? "ORT ще не завантажив модель"
      }
      let head = "Не вдалося розпізнати команду (command \(version)). \(detail)."
      let reason = context.isModelLoaded
        ? "fallback_inference_nil pack=\(version) \(stub.routingReason)"
        : "fallback_model_not_loaded pack=\(version) \(stub.routingReason)"
      return ChatTurnResult(
        reply: composeReply(head: head, stub: stub),
        actions: stub.actions,
        usedStub: true,
        routingReason: reason
      )
    }
    if let audit = context.packAuditSummary, !audit.isEmpty {
      let head =
        "Command NLU на пристрої не готовий. \(audit)\n"
          + "Перезавантажте LIGHT-пакет у Налаштування → Командні моделі."
      return ChatTurnResult(
        reply: composeReply(head: head, stub: stub),
        actions: stub.actions,
        usedStub: true,
        routingReason: "fallback_pack_invalid \(stub.routingReason)"
      )
    }
    var result = stub
    if result.routingReason.isEmpty {
      result.routingReason = "fallback_no_pack"
    } else {
      result.routingReason = "fallback_no_pack \(result.routingReason)"
    }
    return result
  }

  private static func composeReply(head: String, stub: ChatTurnResult) -> String {
    if stub.actions.isEmpty {
      return head + "\nСпробуйте «ціль: …» або «задача: …».\n" + stubNote
    }
    return head + "\n" + stub.reply
  }

  private static let stubNote = "Відповідь з заглушки на пристрої — сервер OpenLife інференс не запускає."
}