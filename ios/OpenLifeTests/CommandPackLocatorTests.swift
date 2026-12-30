import XCTest
@testable import OpenLife

final class CommandPackLocatorTests: XCTestCase {
    func testFindLatestFormat7Pack() throws {
        let tmp = FileManager.default.temporaryDirectory
            .appendingPathComponent("ol-pack-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tmp) }

        let commandRoot = tmp.appendingPathComponent("command", isDirectory: true)
        let older = commandRoot.appendingPathComponent("pack_a", isDirectory: true)
        let newer = commandRoot.appendingPathComponent("pack_z", isDirectory: true)
        try FileManager.default.createDirectory(at: older, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: newer, withIntermediateDirectories: true)

        for dir in [older, newer] {
            try Data([0x01]).write(to: dir.appendingPathComponent(CommandPackLocator.modelFile))
            try Data([0x7B, 0x7D]).write(to: dir.appendingPathComponent(CommandPackLocator.tokenizerFile))
            try #"{"intents":["goal_create"],"tags":["O","B-NAME"],"terms":[]}"#.data(using: .utf8)!
                .write(to: dir.appendingPathComponent(CommandPackLocator.labelsFile))
            try #"{"format":7}"#.data(using: .utf8)!
                .write(to: dir.appendingPathComponent(CommandPackLocator.lineageFile))
        }

        let pack = CommandPackLocator.findLatest(root: tmp)
        XCTAssertEqual(pack?.version, "pack_z")
        XCTAssertEqual(pack?.format, 7)
    }

    func testRejectsNonFormat7() throws {
        let tmp = FileManager.default.temporaryDirectory
            .appendingPathComponent("ol-pack-\(UUID().uuidString)", isDirectory: true)
        let commandRoot = tmp.appendingPathComponent("command", isDirectory: true)
        let ver = commandRoot.appendingPathComponent("v1", isDirectory: true)
        try FileManager.default.createDirectory(at: ver, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tmp) }

        try Data([0x01]).write(to: ver.appendingPathComponent(CommandPackLocator.modelFile))
        try Data([0x7B, 0x7D]).write(to: ver.appendingPathComponent(CommandPackLocator.tokenizerFile))
        try #"{"intents":[],"tags":[]}"#.data(using: .utf8)!
            .write(to: ver.appendingPathComponent(CommandPackLocator.labelsFile))
        try #"{"format":6}"#.data(using: .utf8)!
            .write(to: ver.appendingPathComponent(CommandPackLocator.lineageFile))

        XCTAssertNil(CommandPackLocator.findLatest(root: tmp))
    }

    func testFindLatestSkipsBrokenNewerFolder() throws {
        let tmp = FileManager.default.temporaryDirectory
            .appendingPathComponent("ol-pack-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tmp) }

        let commandRoot = tmp.appendingPathComponent("command", isDirectory: true)
        let good = commandRoot.appendingPathComponent("pack_a", isDirectory: true)
        let broken = commandRoot.appendingPathComponent("pack_z", isDirectory: true)
        try FileManager.default.createDirectory(at: good, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: broken, withIntermediateDirectories: true)

        for dir in [good] {
            try Data([0x01]).write(to: dir.appendingPathComponent(CommandPackLocator.modelFile))
            try Data([0x7B, 0x7D]).write(to: dir.appendingPathComponent(CommandPackLocator.tokenizerFile))
            try #"{"intents":["goal_create"],"tags":["O","B-NAME"]}"#.data(using: .utf8)!
                .write(to: dir.appendingPathComponent(CommandPackLocator.labelsFile))
            try #"{"format":7}"#.data(using: .utf8)!
                .write(to: dir.appendingPathComponent(CommandPackLocator.lineageFile))
        }
        // pack_z missing onnx — simulates partial install or stale folder name after sync
        try Data([0x7B, 0x7D]).write(to: broken.appendingPathComponent(CommandPackLocator.tokenizerFile))
        try #"{"intents":[],"tags":[]}"#.data(using: .utf8)!
            .write(to: broken.appendingPathComponent(CommandPackLocator.labelsFile))

        let pack = CommandPackLocator.findLatest(root: tmp)
        XCTAssertEqual(pack?.version, "pack_a")
    }
}