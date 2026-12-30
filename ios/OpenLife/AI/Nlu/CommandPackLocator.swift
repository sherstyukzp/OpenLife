import Foundation

enum CommandPackLocator {
    static let modelFile = "nlu.int8.onnx"
    static let labelsFile = "labels.json"
    static let lineageFile = "lineage.json"
    static let tokenizerFile = "tokenizer.json"

    struct CommandPack: Sendable {
        var version: String
        var format: Int
        var directory: URL
        var labels: NluLabels
    }

    struct NluLabels: Decodable, Sendable {
        var intents: [String]
        var tags: [String]
        var terms: [String]

        enum CodingKeys: String, CodingKey {
            case intents, tags, terms
        }

        init(intents: [String], tags: [String], terms: [String] = []) {
            self.intents = intents
            self.tags = tags
            self.terms = terms
        }

        init(from decoder: Decoder) throws {
            let container = try decoder.container(keyedBy: CodingKeys.self)
            intents = try container.decode([String].self, forKey: .intents)
            tags = try container.decode([String].self, forKey: .tags)
            terms = try container.decodeIfPresent([String].self, forKey: .terms) ?? []
        }
    }

    private struct Lineage: Decodable {
        var format: Int?
        var app: String?
    }

    private static func lineageAppOk(directory: URL) -> Bool {
        let lineageURL = directory.appendingPathComponent(lineageFile)
        guard let data = try? Data(contentsOf: lineageURL),
              let lineage = try? JSONDecoder().decode(Lineage.self, from: data),
              let app = lineage.app
        else {
            return true
        }
        return app == "openlife"
    }

    static func findLatest(root: URL) -> CommandPack? {
        let commandRoot = root.appendingPathComponent("command", isDirectory: true)
        guard let versions = try? FileManager.default.contentsOfDirectory(
            at: commandRoot,
            includingPropertiesForKeys: [.isDirectoryKey],
            options: [.skipsHiddenFiles]
        ) else {
            return nil
        }
        var isDir: ObjCBool = false
        guard FileManager.default.fileExists(atPath: commandRoot.path, isDirectory: &isDir), isDir.boolValue else {
            return nil
        }
        let packs = versions.compactMap { url -> CommandPack? in
            let isDirectory = (try? url.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true
                || {
                    var dir: ObjCBool = false
                    return FileManager.default.fileExists(atPath: url.path, isDirectory: &dir) && dir.boolValue
                }()
            guard isDirectory, lineageAppOk(directory: url) else { return nil }
            return load(directory: url)
        }
        return packs.sorted(by: { $0.version < $1.version }).last
    }

    static func load(directory: URL) -> CommandPack? {
        let onnx = directory.appendingPathComponent(modelFile)
        let labelsURL = directory.appendingPathComponent(labelsFile)
        let tokenizerURL = directory.appendingPathComponent(tokenizerFile)
        guard FileManager.default.fileExists(atPath: onnx.path),
              FileManager.default.isReadableFile(atPath: onnx.path),
              onnxFileSizeBytes(at: onnx) > 0,
              FileManager.default.fileExists(atPath: labelsURL.path),
              FileManager.default.fileExists(atPath: tokenizerURL.path),
              FileManager.default.isReadableFile(atPath: tokenizerURL.path),
              let format = readFormat(directory: directory)
        else { return nil }
        guard format == 7 else { return nil }
        guard let data = try? Data(contentsOf: labelsURL),
              let labels = try? JSONDecoder().decode(NluLabels.self, from: data)
        else { return nil }
        return CommandPack(
            version: directory.lastPathComponent,
            format: format,
            directory: directory,
            labels: labels
        )
    }

    private static func readFormat(directory: URL) -> Int? {
        let lineageURL = directory.appendingPathComponent(lineageFile)
        if let data = try? Data(contentsOf: lineageURL),
           let lineage = try? JSONDecoder().decode(Lineage.self, from: data),
           let format = lineage.format {
            return format
        }
        return 7
    }

    private static func onnxFileSizeBytes(at url: URL) -> Int64 {
        let values = try? url.resourceValues(forKeys: [.fileSizeKey])
        if let size = values?.fileSize { return Int64(size) }
        let attrs = try? FileManager.default.attributesOfItem(atPath: url.path)
        return attrs?[.size] as? Int64 ?? 0
    }
}