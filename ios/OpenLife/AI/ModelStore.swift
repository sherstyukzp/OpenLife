import CryptoKit
import Foundation
import Observation

/// Pulls voice and command/NLU artifacts from the LAN server into a local folder,
/// TacticMap-style: compare versions, download, SHA-256, then swap.
@MainActor
@Observable
final class ModelStore {
    static let shared = ModelStore()

    private(set) var lastMessage: String?
    private(set) var isPulling = false
    private(set) var installed: [InstalledModel] = []
    private(set) var remoteReleases: [ModelRelease] = []

    struct InstalledModel: Codable, Equatable, Identifiable {
        var kind: String
        var version: String
        var files: [String: String]
        var id: String { "\(kind)/\(version)" }
    }

    private let root: URL
    private let list: @MainActor (String, String) async throws -> ModelCatalog
    private let download: @MainActor (String, String, String) async throws -> URL

    init(
        root: URL = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("OpenLife/Models", isDirectory: true),
        list: ((String, String) async throws -> ModelCatalog)? = nil,
        download: ((String, String, String) async throws -> URL)? = nil
    ) {
        self.root = root
        self.list = list ?? { base, token in try await APIClient().listModels(baseURL: base, token: token) }
        self.download = download ?? { base, path, token in
            try await APIClient().downloadModel(baseURL: base, path: path, token: token)
        }
        installed = Self.loadInstalled(root: root)
    }

    func reloadInstalled() {
        installed = Self.loadInstalled(root: root)
    }

    func refreshRemoteCatalog(baseURL: String?, token: String?) async {
        guard let baseURL, let token else {
            remoteReleases = []
            return
        }
        do {
            let catalog = try await list(baseURL, token)
            remoteReleases = catalog.models
        } catch {
            remoteReleases = []
        }
    }

    /// True when the server advertises a newer or hash-mismatched pack for this kind.
    func updateAvailable(for kind: String) -> Bool {
        let remote = remoteReleases.filter { $0.kind == kind }
        guard !remote.isEmpty else { return false }
        let pending = Self.jobs(remote: remote, installed: installed)
        return !pending.isEmpty
    }

    func deleteInstalled(_ model: InstalledModel) {
        let folder = root
            .appendingPathComponent(model.kind, isDirectory: true)
            .appendingPathComponent(model.version, isDirectory: true)
        try? FileManager.default.removeItem(at: folder)
        installed = Self.loadInstalled(root: root)
        lastMessage = "Видалено \(model.kind) \(model.version)"
        Task {
            await NluEngine.shared.invalidate()
            await NluEngine.shared.refreshRuntime()
        }
    }

    /// Releases the client should fetch: latest on the server, missing or hash-mismatched locally.
    static func jobs(remote: [ModelRelease], installed: [InstalledModel]) -> [ModelRelease] {
        remote.filter(\.latest).filter { release in
            guard let local = installed.first(where: {
                $0.kind == release.kind && $0.version == release.version
            }) else {
                return true
            }
            return release.files.contains { file in
                local.files[file.name] != file.sha256
            }
        }
    }

    func pull(baseURL: String?, token: String?) async {
        guard !isPulling else { return }
        guard let baseURL, let token else {
            lastMessage = "Спочатку увійдіть, щоб оновити моделі"
            return
        }
        isPulling = true
        defer { isPulling = false }
        do {
            try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
            let catalog = try await list(baseURL, token)
            remoteReleases = catalog.models
            let pending = Self.jobs(remote: catalog.models, installed: installed)
            if pending.isEmpty {
                lastMessage = catalog.models.isEmpty
                    ? "На сервері ще немає моделей"
                    : "Моделі вже актуальні"
                return
            }
            for release in pending {
                try await install(release, baseURL: baseURL, token: token)
                if release.kind == "command" {
                    pruneOtherVersions(kind: release.kind, keeping: release.version)
                }
            }
            installed = Self.loadInstalled(root: root)
            await NluEngine.shared.invalidate()
            await NluEngine.shared.refreshRuntime()
            lastMessage = "Оновлено моделей: \(pending.count)"
        } catch {
            lastMessage = error.localizedDescription
        }
    }

    private func pruneOtherVersions(kind: String, keeping version: String) {
        let kindDir = root.appendingPathComponent(kind, isDirectory: true)
        guard let versions = try? FileManager.default.contentsOfDirectory(
            at: kindDir,
            includingPropertiesForKeys: [.isDirectoryKey],
            options: [.skipsHiddenFiles]
        ) else {
            return
        }
        for dir in versions where dir.lastPathComponent != version {
            var isDir: ObjCBool = false
            guard FileManager.default.fileExists(atPath: dir.path, isDirectory: &isDir), isDir.boolValue else {
                continue
            }
            try? FileManager.default.removeItem(at: dir)
        }
    }

    private func install(_ release: ModelRelease, baseURL: String, token: String) async throws {
        let staging = root.appendingPathComponent("download-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: staging, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: staging) }
        var hashes: [String: String] = [:]
        for file in release.files {
            let temp = try await download(baseURL, file.path, token)
            let sha = try Self.sha256(of: temp)
            guard sha == file.sha256 else {
                throw APIClientError.http(0, "Контрольна сума \(file.name) не збіглася")
            }
            let dest = staging.appendingPathComponent(file.name)
            if FileManager.default.fileExists(atPath: dest.path) {
                try FileManager.default.removeItem(at: dest)
            }
            try FileManager.default.moveItem(at: temp, to: dest)
            hashes[file.name] = sha
        }
        let record = InstalledModel(kind: release.kind, version: release.version, files: hashes)
        let data = try JSONEncoder().encode(record)
        try data.write(to: staging.appendingPathComponent("release.json"))
        let folder = root.appendingPathComponent(release.kind, isDirectory: true)
            .appendingPathComponent(release.version, isDirectory: true)
        try FileManager.default.createDirectory(at: folder.deletingLastPathComponent(), withIntermediateDirectories: true)
        if FileManager.default.fileExists(atPath: folder.path) {
            try FileManager.default.removeItem(at: folder)
        }
        try FileManager.default.moveItem(at: staging, to: folder)
        var values = URLResourceValues()
        values.isExcludedFromBackup = true
        var excluded = folder
        try? excluded.setResourceValues(values)
    }

    private static func loadInstalled(root: URL) -> [InstalledModel] {
        let kinds = (try? FileManager.default.contentsOfDirectory(at: root, includingPropertiesForKeys: nil)) ?? []
        var result: [InstalledModel] = []
        for kindDir in kinds where kindDir.hasDirectoryPath {
            let versions = (try? FileManager.default.contentsOfDirectory(at: kindDir, includingPropertiesForKeys: nil)) ?? []
            for versionDir in versions where versionDir.hasDirectoryPath {
                let releaseFile = versionDir.appendingPathComponent("release.json")
                guard let data = try? Data(contentsOf: releaseFile),
                      let record = try? JSONDecoder().decode(InstalledModel.self, from: data)
                else { continue }
                result.append(record)
            }
        }
        return result
    }

    nonisolated static func sha256(of url: URL) throws -> String {
        let handle = try FileHandle(forReadingFrom: url)
        defer { try? handle.close() }
        var hasher = SHA256()
        while let chunk = try handle.read(upToCount: 1 << 20), !chunk.isEmpty {
            hasher.update(data: chunk)
        }
        return hasher.finalize().map { String(format: "%02x", $0) }.joined()
    }
}
