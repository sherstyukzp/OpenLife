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
            userText: "створи ціль пробіжка",
            catalog: .empty,
            context: context
        )
        XCTAssertTrue(result.reply.contains(ChatOnDeviceRouting.noModelPhrase))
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