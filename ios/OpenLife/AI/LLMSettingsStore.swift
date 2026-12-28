import Foundation
import Observation

/// Picker state. Keys never leave the device (Keychain). Mode is never auto-switched.
@MainActor
@Observable
final class LLMSettingsStore {
    private static let modeKey = "llm.mode"
    private static let kindKey = "llm.ownKind"
    private static let urlKey = "llm.ownBaseURL"
    private static let modelKey = "llm.ownModel"

    var mode: InferenceMode
    var ownKind: OwnProviderKind
    var ownBaseURL: String
    var ownModel: String
    var keyDraft: String = ""
    var lastError: String?
    var lanConfigEnabled: Bool?
    private let client = APIClient()
    private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        mode = InferenceMode(rawValue: defaults.string(forKey: Self.modeKey) ?? "") ?? .onDevice
        ownKind = OwnProviderKind(rawValue: defaults.string(forKey: Self.kindKey) ?? "") ?? .openrouter
        ownBaseURL = defaults.string(forKey: Self.urlKey) ?? OwnProviderKind.openrouter.defaultBaseURL
        ownModel = defaults.string(forKey: Self.modelKey) ?? ""
    }

    var hasOwnKey: Bool {
        !(KeychainStore.load(account: ownKind.keychainAccount) ?? "").isEmpty
    }

    var runtime: LLMRuntime {
        LLMRuntime(
            mode: mode,
            ownKind: ownKind,
            baseURL: ownBaseURL,
            model: ownModel,
            hasKey: hasOwnKey
        )
    }

    func setMode(_ next: InferenceMode) {
        mode = next
        lastError = nil
        defaults.set(next.rawValue, forKey: Self.modeKey)
    }

    func setOwnKind(_ next: OwnProviderKind) {
        ownKind = next
        if ownBaseURL.isEmpty || ownKind.defaultBaseURL == next.defaultBaseURL {
            ownBaseURL = next.defaultBaseURL
        }
        defaults.set(next.rawValue, forKey: Self.kindKey)
        defaults.set(ownBaseURL, forKey: Self.urlKey)
    }

    func saveOwnProvider() {
        let trimmedKey = keyDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        if !trimmedKey.isEmpty {
            KeychainStore.save(account: ownKind.keychainAccount, value: trimmedKey)
            keyDraft = ""
        }
        ownBaseURL = LLMSettingsStore.normalizeURL(ownBaseURL)
        defaults.set(ownKind.rawValue, forKey: Self.kindKey)
        defaults.set(ownBaseURL, forKey: Self.urlKey)
        defaults.set(ownModel, forKey: Self.modelKey)
        lastError = nil
    }

    func removeOwnKey() {
        KeychainStore.delete(account: ownKind.keychainAccount)
        keyDraft = ""
    }

    /// Resolve where a chat turn should go. Never falls over to another mode.
    func resolveTurn(hostReachable: Bool) -> Result<InferenceMode, LLMPickerError> {
        let result = mode.resolve(hostReachable: hostReachable, hasOwnKey: hasOwnKey)
        if case .failure(let error) = result {
            lastError = error.localizedDescription
        }
        return result
    }

    func refreshLanConfig(baseURL: String?, token: String?) async {
        guard mode == .lanSidecar else {
            lanConfigEnabled = nil
            return
        }
        guard let baseURL, let token else {
            lanConfigEnabled = false
            lastError = LLMPickerError.lanUnavailable.localizedDescription
            return
        }
        do {
            let config = try await client.aiConfig(baseURL: baseURL, token: token)
            lanConfigEnabled = config.enabled ?? config.sidecar?.reachable ?? false
            if lanConfigEnabled != true {
                lastError = LLMPickerError.lanUnavailable.localizedDescription
            }
        } catch {
            lanConfigEnabled = false
            lastError = LLMPickerError.lanUnavailable.localizedDescription
        }
    }

    static func normalizeURL(_ value: String) -> String {
        var text = value.trimmingCharacters(in: .whitespacesAndNewlines)
        while text.hasSuffix("/") { text.removeLast() }
        return text
    }
}
