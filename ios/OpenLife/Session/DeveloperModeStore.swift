import Foundation
import Observation

/// A request the user marked as handled wrong, with the command-model reading.
struct DeveloperReport: Codable, Equatable, Identifiable, Sendable {
    struct Line: Codable, Equatable, Sendable {
        enum Kind: String, Codable, Sendable { case user, assistant }
        var kind: Kind
        var text: String
    }

    struct Reading: Codable, Equatable, Sendable {
        var phrase: String
        var intent: String
        var confidence: Double
        var slots: [String: String]
    }

    var id = UUID()
    var date: Date
    var assistant: String
    var isVoice: Bool
    var lines: [Line]
    var readings: [Reading] = []
    var commandModel: String?
    var comment: String?

    static func json(_ reports: [DeveloperReport]) -> Data {
        let encoder = JSONEncoder()
        encoder.dateEncodingStrategy = .iso8601
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        return (try? encoder.encode(reports)) ?? Data()
    }
}

struct DeveloperExportBundle: Codable, Equatable, Sendable {
    var reports: [DeveloperReport]
    var diagnostics: [String]
}

/// TacticMap-style developer feedback after on-device inference turns.
@MainActor
@Observable
final class DeveloperModeStore {
    private static let enabledKey = "developerMode.enabled"
    static let maxReports = 300

    var isEnabled: Bool {
        didSet {
            defaults.set(isEnabled, forKey: Self.enabledKey)
        }
    }

    /// Shown once after a qualifying model turn completes.
    var pendingReview: DeveloperFeedbackPrompt?

    /// Wrong answers, newest first. Never leaves this device by itself.
    private(set) var reports: [DeveloperReport] = []

    private let defaults: UserDefaults
    private let reportsURL: URL?
    private var isLoaded = false

    init(
        defaults: UserDefaults = .standard,
        reportsURL: URL? = DeveloperModeStore.defaultReportsURL
    ) {
        self.defaults = defaults
        self.reportsURL = reportsURL
        isEnabled = defaults.bool(forKey: Self.enabledKey)
        load()
        migrateLegacyLog()
    }

    nonisolated static var defaultReportsURL: URL {
        FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("OpenLife/reports.json")
    }

    func offerReview(
        userText: String,
        assistantText: String,
        mode: InferenceMode,
        nlu: NluResult?,
        commandModel: String?,
        isVoice: Bool
    ) {
        guard isEnabled, mode == .onDevice else { return }
        pendingReview = DeveloperFeedbackPrompt(
            userText: userText,
            assistantText: assistantText,
            nlu: nlu,
            commandModel: commandModel,
            isVoice: isVoice,
            assistant: mode.title
        )
    }

    func submitReview(correct: Bool) {
        guard let prompt = pendingReview else { return }
        if !correct {
            var readings: [DeveloperReport.Reading] = []
            if let nlu = prompt.nlu {
                readings.append(
                    DeveloperReport.Reading(
                        phrase: prompt.userText,
                        intent: nlu.intent,
                        confidence: Double(nlu.confidence),
                        slots: nlu.slots
                    )
                )
            }
            add(
                DeveloperReport(
                    date: Date(),
                    assistant: prompt.assistant,
                    isVoice: prompt.isVoice,
                    lines: [
                        .init(kind: .user, text: prompt.userText),
                        .init(kind: .assistant, text: prompt.assistantText),
                    ],
                    readings: readings,
                    commandModel: prompt.commandModel
                )
            )
        }
        pendingReview = nil
    }

    func dismissReview() {
        pendingReview = nil
    }

    func add(_ report: DeveloperReport) {
        load()
        reports.insert(report, at: 0)
        save()
    }

    func remove(_ ids: Set<UUID>) {
        load()
        reports.removeAll { ids.contains($0.id) }
        save()
    }

    func removeAll() {
        reports = []
        isLoaded = true
        if let reportsURL { try? FileManager.default.removeItem(at: reportsURL) }
    }

    func exportBundle() -> DeveloperExportBundle {
        DeveloperExportBundle(
            reports: reports,
            diagnostics: OpenLifeDiagnostics.lines.reversed()
        )
    }

    nonisolated static func jsonExport(_ bundle: DeveloperExportBundle) -> Data {
        let encoder = JSONEncoder()
        encoder.dateEncodingStrategy = .iso8601
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        return (try? encoder.encode(bundle)) ?? Data()
    }

    func load() {
        guard !isLoaded else { return }
        guard let reportsURL, FileManager.default.fileExists(atPath: reportsURL.path) else {
            isLoaded = true
            return
        }
        guard let data = try? Data(contentsOf: reportsURL) else {
            isLoaded = true
            return
        }
        isLoaded = true
        reports += (try? JSONDecoder().decode([DeveloperReport].self, from: data)) ?? []
    }

    private func save() {
        load()
        reports = Array(reports.prefix(Self.maxReports))
        guard isLoaded, let reportsURL, let data = try? JSONEncoder().encode(reports) else { return }
        try? FileManager.default.createDirectory(
            at: reportsURL.deletingLastPathComponent(),
            withIntermediateDirectories: true
        )
        try? data.write(to: reportsURL, options: [.atomic])
    }

    private func migrateLegacyLog() {
        let key = "developerMode.feedbackLog"
        guard let data = defaults.data(forKey: key),
              let decoded = try? JSONDecoder().decode([LegacyFeedbackEntry].self, from: data)
        else { return }
        let wrong = decoded.filter { !$0.correct }
        if !wrong.isEmpty {
            load()
            let existing = Set(reports.map { "\($0.lines.map(\.text).joined())|\($0.date.timeIntervalSince1970)" })
            for entry in wrong.reversed() {
                let fingerprint = "\(entry.userText)\(entry.assistantText)|\(entry.at.timeIntervalSince1970)"
                if existing.contains(fingerprint) { continue }
                reports.append(
                    DeveloperReport(
                        date: entry.at,
                        assistant: InferenceMode.onDevice.title,
                        isVoice: false,
                        lines: [
                            .init(kind: .user, text: entry.userText),
                            .init(kind: .assistant, text: entry.assistantText),
                        ]
                    )
                )
            }
            reports.sort { $0.date > $1.date }
            save()
        }
        defaults.removeObject(forKey: key)
    }
}

struct DeveloperFeedbackPrompt: Equatable, Sendable {
    var userText: String
    var assistantText: String
    var nlu: NluResult?
    var commandModel: String?
    var isVoice: Bool
    var assistant: String
}

private struct LegacyFeedbackEntry: Codable, Sendable {
    var at: Date
    var userText: String
    var assistantText: String
    var correct: Bool
}
