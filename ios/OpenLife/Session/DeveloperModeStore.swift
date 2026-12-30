import Foundation
import Observation

/// TacticMap-style developer feedback after on-device inference turns.
@MainActor
@Observable
final class DeveloperModeStore {
    private static let enabledKey = "developerMode.enabled"

    var isEnabled: Bool {
        didSet {
            defaults.set(isEnabled, forKey: Self.enabledKey)
        }
    }

    /// Shown once after a qualifying model turn completes.
    var pendingReview: DeveloperFeedbackPrompt?

    private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        isEnabled = defaults.bool(forKey: Self.enabledKey)
    }

    func offerReview(userText: String, assistantText: String, mode: InferenceMode) {
        guard isEnabled, mode == .onDevice else { return }
        pendingReview = DeveloperFeedbackPrompt(userText: userText, assistantText: assistantText)
    }

    func submitReview(correct: Bool) {
        guard let prompt = pendingReview else { return }
        DeveloperFeedbackLog.append(
            DeveloperFeedbackEntry(
                at: Date(),
                userText: prompt.userText,
                assistantText: prompt.assistantText,
                correct: correct
            )
        )
        pendingReview = nil
    }

    func dismissReview() {
        pendingReview = nil
    }
}

struct DeveloperFeedbackPrompt: Equatable, Sendable {
    var userText: String
    var assistantText: String
}

private struct DeveloperFeedbackEntry: Codable, Sendable {
    var at: Date
    var userText: String
    var assistantText: String
    var correct: Bool
}

private enum DeveloperFeedbackLog {
    private static let key = "developerMode.feedbackLog"
    private static let maxEntries = 200

    static func append(_ entry: DeveloperFeedbackEntry) {
        var items = load()
        items.append(entry)
        if items.count > maxEntries {
            items.removeFirst(items.count - maxEntries)
        }
        guard let data = try? JSONEncoder().encode(items) else { return }
        UserDefaults.standard.set(data, forKey: key)
    }

    private static func load() -> [DeveloperFeedbackEntry] {
        guard let data = UserDefaults.standard.data(forKey: key),
              let decoded = try? JSONDecoder().decode([DeveloperFeedbackEntry].self, from: data)
        else { return [] }
        return decoded
    }
}