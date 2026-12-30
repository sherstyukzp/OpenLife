import Foundation

enum CommandPackLocator {
    static let modelFile = "nlu.int8.onnx"
    static let labelsFile = "labels.json"
    static let lineageFile = "lineage.json"
    static let tokenizerFile = "tokenizer.json"

    struct CommandPack: Sendable, Equatable {
        var version: String
        var format: Int
        var directory: URL
        var labels: NluLabels
    }

    struct NluLabels: Decodable, Sendable, Equatable {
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

    struct PackRejection: Sendable, Equatable {
        var version: String
        var path: String
        var reasons: [String]
        var files: [String]
    }

    struct PackAudit: Sendable, Equatable {
        var selected: CommandPack?
        var rejections: [PackRejection]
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
        auditCommandPacks(root: root).selected
    }

    static func auditCommandPacks(root: URL) -> PackAudit {
        let commandRoot = root.appendingPathComponent("command", isDirectory: true)
        var isDir: ObjCBool = false
        guard FileManager.default.fileExists(atPath: commandRoot.path, isDirectory: &isDir), isDir.boolValue,
              let versions = try? FileManager.default.contentsOfDirectory(
                  at: commandRoot,
                  includingPropertiesForKeys: [.isDirectoryKey],
                  options: [.skipsHiddenFiles]
              )
        else {
            return PackAudit(selected: nil, rejections: [])
        }

        var rejections: [PackRejection] = []
        var packs: [CommandPack] = []
        for url in versions {
            let isDirectory = (try? url.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true
                || {
                    var dir: ObjCBool = false
                    return FileManager.default.fileExists(atPath: url.path, isDirectory: &dir) && dir.boolValue
                }()
            guard isDirectory else { continue }
            let version = url.lastPathComponent
            let listing = listFileNames(in: url)
            if !lineageAppOk(directory: url) {
                rejections.append(
                    PackRejection(
                        version: version,
                        path: url.path,
                        reasons: ["lineage app ≠ openlife"],
                        files: listing
                    )
                )
                continue
            }
            let reasons = validationFailures(directory: url)
            if let pack = load(directory: url) {
                packs.append(pack)
            } else if !reasons.isEmpty {
                rejections.append(
                    PackRejection(version: version, path: url.path, reasons: reasons, files: listing)
                )
            }
        }
        let selected = packs.sorted(by: { $0.version < $1.version }).last
        return PackAudit(selected: selected, rejections: rejections)
    }

    static func load(directory: URL) -> CommandPack? {
        guard validationFailures(directory: directory).isEmpty else { return nil }
        guard let format = readFormat(directory: directory), format == 7 else { return nil }
        let labelsURL = directory.appendingPathComponent(labelsFile)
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

    static func validationFailures(directory: URL) -> [String] {
        var reasons: [String] = []
        let onnx = directory.appendingPathComponent(modelFile)
        let labelsURL = directory.appendingPathComponent(labelsFile)
        let tokenizerURL = directory.appendingPathComponent(tokenizerFile)
        if !FileManager.default.fileExists(atPath: onnx.path) {
            reasons.append("missing \(modelFile)")
        } else if !FileManager.default.isReadableFile(atPath: onnx.path) {
            reasons.append("unreadable \(modelFile)")
        } else if onnxFileSizeBytes(at: onnx) <= 0 {
            reasons.append("empty \(modelFile)")
        }
        if !FileManager.default.fileExists(atPath: labelsURL.path) {
            reasons.append("missing \(labelsFile)")
        }
        if !FileManager.default.fileExists(atPath: tokenizerURL.path) {
            reasons.append("missing \(tokenizerFile)")
        } else if !FileManager.default.isReadableFile(atPath: tokenizerURL.path) {
            reasons.append("unreadable \(tokenizerFile)")
        }
        if let format = readFormat(directory: directory) {
            if format != 7 {
                reasons.append("format \(format) ≠ 7")
            }
        } else {
            reasons.append("invalid lineage format")
        }
        let lineageURL = directory.appendingPathComponent(lineageFile)
        if let data = try? Data(contentsOf: lineageURL),
           let lineage = try? JSONDecoder().decode(Lineage.self, from: data),
           let app = lineage.app,
           app != "openlife"
        {
            reasons.append("lineage app=\(app)")
        }
        return reasons
    }

    static func auditSummary(_ audit: PackAudit) -> String? {
        if let selected = audit.selected {
            return "runnable pack \(selected.version) at \(selected.directory.path)"
        }
        guard !audit.rejections.isEmpty else { return "no command/ folders under Models" }
        let parts = audit.rejections.prefix(3).map { rejection in
            "\(rejection.version): \(rejection.reasons.joined(separator: ", "))"
        }
        return "rejected packs — " + parts.joined(separator: "; ")
    }

    private static func listFileNames(in directory: URL) -> [String] {
        (try? FileManager.default.contentsOfDirectory(atPath: directory.path))?.sorted() ?? []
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