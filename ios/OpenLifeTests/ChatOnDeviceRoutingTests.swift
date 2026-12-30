import XCTest
@testable import OpenLife

final class ChatOnDeviceRoutingTests: XCTestCase {
    func testDoesNotUseNoModelPhraseWhenRunnablePackExists() {
        let context = ChatOnDeviceRouting.Context(
            runnablePackVersion: "light_2026.12.30.0217",
            loadError: "test failure",
            packAuditSummary: nil,
            isModelLoaded: false
        )
        let result = ChatOnDeviceRouting.fallback(
            userText: "створи ціль пробіжка",
            catalog: .empty,
            context: context
        )
        XCTAssertFalse(result.reply.contains(ChatOnDeviceRouting.noModelPhrase))
        XCTAssertTrue(result.reply.contains("light_2026.12.30.0217"))
    }

    func testUsesNoModelPhraseOnlyWhenNoPackAndNoParse() {
        let context = ChatOnDeviceRouting.Context(
            runnablePackVersion: nil,
            loadError: nil,
            packAuditSummary: nil,
            isModelLoaded: false
        )
        let result = ChatOnDeviceRouting.fallback(
            userText: "привіт",
            catalog: .empty,
            context: context
        )
        XCTAssertTrue(result.reply.contains(ChatOnDeviceRouting.noModelPhrase))
    }

    func testNluOkGoalListNeverUsesNoModelPhrase() {
        let nlu = NluResult(intent: "goal_list", confidence: 0.91, slots: [:])
        let context = ChatOnDeviceRouting.Context(
            runnablePackVersion: "light_2026.12.30.2309",
            loadError: nil,
            packAuditSummary: nil,
            isModelLoaded: true
        )
        let result = ChatOnDeviceRouting.resolve(
            userText: "Які в мене цілі",
            catalog: .empty,
            nlu: nlu,
            context: context
        )
        XCTAssertFalse(result.reply.contains(ChatOnDeviceRouting.noModelPhrase))
        XCTAssertEqual(result.reply, ChatEntityKind.goal.ukEmpty)
        XCTAssertFalse(result.usedStub)
        XCTAssertTrue(result.routingReason.contains("execute"))
    }

    func testNluOkGoalListShowsLocalGoals() {
        let nlu = NluResult(intent: "goal_list", confidence: 0.9, slots: [:])
        let catalog = ChatCatalog(items: [
            ChatNamedItem(entity: .goal, clientId: "g1", name: "купити авто", extra: [:]),
            ChatNamedItem(entity: .task, clientId: "t1", name: "інше", extra: [:]),
        ])
        let result = ChatOnDeviceRouting.resolve(
            userText: "Які в мене цілі",
            catalog: catalog,
            nlu: nlu,
            context: ChatOnDeviceRouting.Context(
                runnablePackVersion: "light_2026.12.30.2309",
                loadError: nil,
                packAuditSummary: nil,
                isModelLoaded: true
            )
        )
        XCTAssertFalse(result.reply.contains(ChatOnDeviceRouting.noModelPhrase))
        XCTAssertTrue(result.reply.contains("купити авто"))
        XCTAssertFalse(result.reply.contains("інше"))
        XCTAssertTrue(result.actions.isEmpty, "list is reply-only")
    }

    func testInvalidPackSummaryAvoidsNoModelPhrase() {
        let context = ChatOnDeviceRouting.Context(
            runnablePackVersion: nil,
            loadError: nil,
            packAuditSummary: "rejected packs — v1: missing tokenizer.json",
            isModelLoaded: false
        )
        let result = ChatOnDeviceRouting.fallback(
            userText: "привіт",
            catalog: .empty,
            context: context
        )
        XCTAssertFalse(result.reply.contains(ChatOnDeviceRouting.noModelPhrase))
        XCTAssertTrue(result.reply.contains("не готовий"))
    }

    func testAuditFindsRunnablePackInFixtureTree() throws {
        let tmp = FileManager.default.temporaryDirectory
            .appendingPathComponent("ol-audit-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tmp) }
        let ver = tmp.appendingPathComponent("command/light_test", isDirectory: true)
        try FileManager.default.createDirectory(at: ver, withIntermediateDirectories: true)
        try Data([0x01]).write(to: ver.appendingPathComponent(CommandPackLocator.modelFile))
        try Data([0x7B, 0x7D]).write(to: ver.appendingPathComponent(CommandPackLocator.tokenizerFile))
        try #"{"intents":["goal_create"],"tags":["O"],"terms":[]}"#.data(using: .utf8)!
            .write(to: ver.appendingPathComponent(CommandPackLocator.labelsFile))
        try #"{"format":7,"app":"openlife"}"#.data(using: .utf8)!
            .write(to: ver.appendingPathComponent(CommandPackLocator.lineageFile))

        let audit = CommandPackLocator.auditCommandPacks(root: tmp)
        XCTAssertEqual(audit.selected?.version, "light_test")
        let failures = CommandPackLocator.validationFailures(directory: ver)
        XCTAssertTrue(failures.isEmpty)
    }
}