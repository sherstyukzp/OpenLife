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
    /// Per-row download fraction keyed by `ModelRelease.rowID`.
    private(set) var downloadProgress: [String: Double] = [:]

    struct InstalledModel: Codable, Equatable, Identifiable {
        var kind: String
        var version: String
        var files: [String: String]
        var id: String { "\(kind)/\(version)" }
    }

    typealias FileDownload = @MainActor (
        _ baseURL: String,
        _ path: String,
        _ token: String,
        _ onBytes: (@Sendable (Int64, Int64) -> Void)?
    ) async throws -> URL

    private let root: URL
    private let list: @MainActor (String, String) async throws -> ModelCatalog
    private let download: FileDownload

    init(
        root: URL = ModelStorePaths.modelsRoot,
        list: ((String, String) async throws -> ModelCatalog)? = nil,
        download: FileDownload? = nil
    ) {
        self.root = root
        self.list = list ?? { base, token in try await APIClient().listModels(baseURL: base, token: token) }
        self.download = download ?? { base, path, token, onBytes in
            try await APIClient().downloadModel(baseURL: base, path: path, token: token, onBytes: onBytes)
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
            logCatalog(catalog, baseURL: baseURL, token: token)
        } catch {
            remoteReleases = []
            OpenLifeDiagnostics.record(.models, "catalog fetch failed: \(error.localizedDescription)")
        }
    }

    /// True when the server advertises a newer or hash-mismatched pack for this kind.
    func updateAvailable(for kind: String) -> Bool {
        let remote = remoteReleases.filter { $0.kind == kind }
        guard !remote.isEmpty else { return false }
        let pending = Self.jobs(remote: remote, installed: installed)
        return !pending.isEmpty
    }

    func latestReleases(kind: String) -> [ModelRelease] {
        remoteReleases.filter { $0.kind == kind && $0.latest }
    }

    func installed(for release: ModelRelease) -> InstalledModel? {
        installed.first { $0.kind == release.kind && $0.version == release.version }
    }

    func needsDownload(_ release: ModelRelease) -> Bool {
        Self.jobs(remote: [release], installed: installed).contains(where: {
            $0.kind == release.kind && $0.version == release.version
        })
    }

    func hasUpdate(_ release: ModelRelease) -> Bool {
        guard installed(for: release) != nil else { return false }
        return needsDownload(release)
    }

    func isDownloading(_ release: ModelRelease) -> Bool {
        downloadProgress[release.rowID] != nil
    }

    func downloadProgress(for release: ModelRelease) -> Double? {
        downloadProgress[release.rowID]
    }

    /// Fetches and installs one catalog release (per-row Завантажити / Оновити).
    func download(release: ModelRelease, baseURL: String?, token: String?) async {
        guard downloadProgress[release.rowID] == nil else { return }
        guard let baseURL, let token else {
            lastMessage = "Потрібен вхід"
            return
        }
        let rowID = release.rowID
        downloadProgress[rowID] = 0
        defer { self.downloadProgress[rowID] = nil }
        do {
            OpenLifeDiagnostics.record(
                .models,
                "download start kind=\(release.kind) version=\(release.version) level=\(release.level ?? 1) "
                    + "files=\(release.files.map(\.name).joined(separator: ","))"
            )
            try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
            let folder = try await install(release, baseURL: baseURL, token: token) { fraction in
                self.downloadProgress[rowID] = fraction
            }
            if release.kind == "command" {
                pruneOtherVersions(kind: release.kind, keeping: release.version)
                logInstalledPackValidation(version: release.version, folder: folder)
            }
            installed = Self.loadInstalled(root: root)
            await NluEngine.shared.invalidate()
            await NluEngine.shared.refreshRuntime()
            OpenLifeDiagnostics.record(
                .models,
                "download ok kind=\(release.kind) version=\(release.version) path=\(folder.path)"
            )
            lastMessage = nil
        } catch {
            lastMessage = error.localizedDescription
            OpenLifeDiagnostics.record(
                .models,
                "download failed kind=\(release.kind) version=\(release.version): \(error.localizedDescription)"
            )
        }
    }

    func delete(release: ModelRelease) {
        guard let local = installed(for: release) else { return }
        deleteInstalled(local)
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
            logCatalog(catalog, baseURL: baseURL, token: token)
            for release in pending {
                OpenLifeDiagnostics.record(
                    .models,
                    "pull install kind=\(release.kind) version=\(release.version)"
                )
                let folder = try await install(release, baseURL: baseURL, token: token, progress: nil)
                if release.kind == "command" {
                    pruneOtherVersions(kind: release.kind, keeping: release.version)
                    logInstalledPackValidation(version: release.version, folder: folder)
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

    private func install(
        _ release: ModelRelease,
        baseURL: String,
        token: String,
        progress: (@MainActor (Double) -> Void)?
    ) async throws -> URL {
        let staging = root.appendingPathComponent("download-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: staging, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: staging) }
        var hashes: [String: String] = [:]
        let weights = release.files.map { max($0.bytes, 1) }
        let totalBytes = max(weights.reduce(0, +), 1)
        var completedBytes: Int64 = 0
        for (index, file) in release.files.enumerated() {
            let fileWeight = weights[index]
            progress?(Double(completedBytes) / Double(totalBytes))
            let bytesBeforeFile = completedBytes
            let temp = try await download(baseURL, file.path, token) { received, expected in
                let denom = expected > 0 ? expected : fileWeight
                let fileFrac = min(1, Double(received) / Double(denom))
                let overall = (Double(bytesBeforeFile) + fileFrac * Double(fileWeight)) / Double(totalBytes)
                Self.reportProgress(progress, fraction: min(1, overall))
            }
            completedBytes += fileWeight
            progress?(min(1, Double(completedBytes) / Double(totalBytes)))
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
        return folder
    }

    private func logCatalog(_ catalog: ModelCatalog, baseURL: String, token: String) {
        let commands = catalog.models.filter { $0.kind == "command" }
        let byLevel = Dictionary(grouping: commands.filter(\.latest)) { $0.level ?? 1 }
        for level in byLevel.keys.sorted() {
            let versions = byLevel[level]?.map(\.version).joined(separator: ", ") ?? ""
            OpenLifeDiagnostics.record(
                .models,
                "catalog \(baseURL) command level=\(level) latest=[\(versions)]"
            )
        }
        OpenLifeDiagnostics.record(
            .models,
            "catalog total models=\(catalog.models.count) token=\(OpenLifeDiagnostics.redactToken(token))"
        )
    }

    private func logInstalledPackValidation(version: String, folder: URL) {
        let failures = CommandPackLocator.validationFailures(directory: folder)
        if failures.isEmpty {
            OpenLifeDiagnostics.record(
                .models,
                "pack validation ok version=\(version) format=7 app=openlife"
            )
        } else {
            OpenLifeDiagnostics.record(
                .models,
                "pack validation FAILED version=\(version): \(failures.joined(separator: ", "))"
            )
        }
        let audit = CommandPackLocator.auditCommandPacks(root: root)
        if let summary = CommandPackLocator.auditSummary(audit) {
            OpenLifeDiagnostics.record(.models, "resolve local pack: \(summary)")
        }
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

    /// `ByteDownloadProgress` invokes `onBytes` off the main actor. Hop UI progress.
    nonisolated private static func reportProgress(
        _ progress: (@MainActor (Double) -> Void)?,
        fraction: Double
    ) {
        Task { @MainActor in
            progress?(fraction)
        }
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
