import CryptoKit
import XCTest
@testable import OpenLife

@MainActor
final class ModelStoreDownloadTests: XCTestCase {
    func testDownloadReportsByteFractions() async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("ol-model-progress-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }

        let payload = Data("openlife-model-bytes".utf8)
        let source = root.appendingPathComponent("payload.bin")
        try payload.write(to: source)
        let sha = SHA256.hash(data: payload).map { String(format: "%02x", $0) }.joined()

        let release = ModelRelease(
            kind: "command",
            version: "1.0.0",
            format: 7,
            level: 1,
            role: nil,
            latest: true,
            files: [
                ModelFile(name: "nlu.int8.onnx", bytes: 100, sha256: sha, path: "/v1/models/nlu.int8.onnx"),
            ]
        )

        final class Box: @unchecked Sendable {
            var store: ModelStore?
            var mid: Double?
        }
        let box = Box()
        let store = ModelStore(
            root: root,
            list: { _, _ in ModelCatalog(models: [release]) },
            download: { _, _, _, onBytes in
                onBytes?(50, 100)
                box.mid = box.store?.downloadProgress(for: release)
                onBytes?(100, 100)
                let copy = FileManager.default.temporaryDirectory
                    .appendingPathComponent("ol-dl-\(UUID().uuidString)")
                try FileManager.default.copyItem(at: source, to: copy)
                return copy
            }
        )
        box.store = store

        await store.download(release: release, baseURL: "http://lan.test", token: "t")

        XCTAssertEqual(try XCTUnwrap(box.mid), 0.5, accuracy: 0.001)
        XCTAssertNil(store.downloadProgress(for: release))
        XCTAssertEqual(store.installed(for: release)?.version, "1.0.0")
    }
}
