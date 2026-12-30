import Foundation

enum CommandPackLocator {
    static let modelFile = "nlu.int8.onnx"
    static let labelsFile = "labels.json"
    static let lineageFile = "lineage.json"

    struct CommandPack: Sendable {
        var version: String
        var format: Int
        var directory: URL
        var labels: NluLabels
    }

    struct NluLabels: Decodable, Sendable {
        var intents: [String]
        var tags: [String]
        var terms: [String] = []
    }

    private struct Lineage: Decodable {
        var format: Int?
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
        let packs = versions.compactMap { url -> CommandPack? in
            let isDir = (try? url.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true
                || url.hasDirectoryPath
            guard isDir else { return nil }
            return load(directory: url)
        }
        return packs.sorted(by: { $0.version < $1.version }).last
    }

    static func load(directory: URL) -> CommandPack? {
        let onnx = directory.appendingPathComponent(modelFile)
        let labelsURL = directory.appendingPathComponent(labelsFile)
        guard FileManager.default.fileExists(atPath: onnx.path),
              FileManager.default.fileExists(atPath: labelsURL.path),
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
}