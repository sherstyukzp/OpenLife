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
      return ChatTurnResult(
        reply: composeReply(head: head, stub: stub),
        actions: stub.actions,
        usedStub: true
      )
    }
    if let audit = context.packAuditSummary, !audit.isEmpty {
      let head =
        "Command NLU на пристрої не готовий. \(audit)\n"
          + "Перезавантажте LIGHT-пакет у Налаштування → Командні моделі."
      return ChatTurnResult(
        reply: composeReply(head: head, stub: stub),
        actions: stub.actions,
        usedStub: true
      )
    }
    return stub
  }

  private static func composeReply(head: String, stub: ChatTurnResult) -> String {
    if stub.actions.isEmpty {
      return head + "\nСпробуйте «ціль: …» або «задача: …».\n" + stubNote
    }
    return head + "\n" + stub.reply
  }

  private static let stubNote = "Відповідь з заглушки на пристрої — сервер OpenLife інференс не запускає."
}