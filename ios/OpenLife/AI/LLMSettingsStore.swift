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
    private static let profilesKey = "llm.profiles"
    private static let activeProfileKey = "llm.activeProfileId"

    var mode: InferenceMode
    var ownKind: OwnProviderKind
    var ownBaseURL: String
    var ownModel: String
    var profiles: [LLMProviderProfile]
    var activeProfileId: String?
    var keyDraft: String = ""
    var lastError: String?
    var lanConfigEnabled: Bool?
    private let client = APIClient()
    private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        let storedKind = OwnProviderKind(rawValue: defaults.string(forKey: Self.kindKey) ?? "") ?? .openrouter
        let storedBaseURL = defaults.string(forKey: Self.urlKey) ?? OwnProviderKind.openrouter.defaultBaseURL
        let storedModel = defaults.string(forKey: Self.modelKey) ?? ""

        mode = InferenceMode(rawValue: defaults.string(forKey: Self.modeKey) ?? "") ?? .onDevice
        ownKind = storedKind
        ownBaseURL = storedBaseURL
        ownModel = storedModel

        if let data = defaults.data(forKey: Self.profilesKey),
           let decoded = try? JSONDecoder().decode([LLMProviderProfile].self, from: data)
        {
            profiles = decoded.filter { !Self.isUnkeyedSeed($0) }
            persistProfiles()
        } else if let legacyKey = KeychainStore.load(account: storedKind.keychainAccount), !legacyKey.isEmpty {
            let legacyId = "legacy"
            profiles = [
                LLMProviderProfile(
                    id: legacyId,
                    displayName: storedKind.title,
                    kind: storedKind,
                    baseURL: storedBaseURL,
                    model: storedModel
                )
            ]
            KeychainStore.save(account: "llm.provider.\(legacyId).apiKey", value: legacyKey)
            persistProfiles()
        } else {
            profiles = []
        }
        let storedActive = defaults.string(forKey: Self.activeProfileKey)
        if let storedActive, profiles.contains(where: { $0.id == storedActive }) {
            activeProfileId = storedActive
        } else {
            activeProfileId = profiles.first?.id
        }
        applyActiveProfileToLegacyFields()
    }

    var activeProfile: LLMProviderProfile? {
        guard let activeProfileId else { return profiles.first }
        return profiles.first { $0.id == activeProfileId } ?? profiles.first
    }

    func setActiveProfile(_ id: String) {
        guard profiles.contains(where: { $0.id == id }) else { return }
        activeProfileId = id
        defaults.set(id, forKey: Self.activeProfileKey)
        applyActiveProfileToLegacyFields()
    }

    func upsertProfile(_ profile: LLMProviderProfile) {
        if let index = profiles.firstIndex(where: { $0.id == profile.id }) {
            profiles[index] = profile
        } else {
            profiles.append(profile)
        }
        persistProfiles()
        if activeProfileId == profile.id || activeProfileId == nil {
            setActiveProfile(profile.id)
        }
    }

    func removeProfile(id: String) {
        KeychainStore.delete(account: "llm.provider.\(id).apiKey")
        profiles.removeAll { $0.id == id }
        if profiles.isEmpty {
            activeProfileId = nil
            defaults.removeObject(forKey: Self.activeProfileKey)
        } else if activeProfileId == id {
            setActiveProfile(profiles[0].id)
        }
        persistProfiles()
    }

    func saveKey(for profileId: String) {
        let trimmed = keyDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, let profile = profiles.first(where: { $0.id == profileId }) else { return }
        KeychainStore.save(account: profile.keychainAccount, value: trimmed)
        keyDraft = ""
    }

    func hasKey(for profile: LLMProviderProfile) -> Bool {
        !(KeychainStore.load(account: profile.keychainAccount) ?? "").isEmpty
    }

    private func persistProfiles() {
        guard let data = try? JSONEncoder().encode(profiles) else { return }
        defaults.set(data, forKey: Self.profilesKey)
    }

    /// OpenRouter (or similar) that this app used to insert on first launch.
    private static func isUnkeyedSeed(_ profile: LLMProviderProfile) -> Bool {
        let key = KeychainStore.load(account: profile.keychainAccount) ?? ""
        guard key.isEmpty, profile.model.isEmpty else { return false }
        return profile.kind == .openrouter
            && (profile.displayName == OwnProviderKind.openrouter.title || profile.id == "legacy")
    }

    private func applyActiveProfileToLegacyFields() {
        guard let profile = activeProfile else { return }
        ownKind = profile.kind
        ownBaseURL = profile.baseURL
        ownModel = profile.model
        defaults.set(ownKind.rawValue, forKey: Self.kindKey)
        defaults.set(ownBaseURL, forKey: Self.urlKey)
        defaults.set(ownModel, forKey: Self.modelKey)
    }

    var hasOwnKey: Bool {
        if let profile = activeProfile {
            return hasKey(for: profile)
        }
        return !(KeychainStore.load(account: ownKind.keychainAccount) ?? "").isEmpty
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
        ownBaseURL = LLMURL.normalize(ownBaseURL)
        if var profile = activeProfile {
            profile.kind = ownKind
            profile.baseURL = ownBaseURL
            profile.model = ownModel
            upsertProfile(profile)
        }
        let trimmedKey = keyDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        if !trimmedKey.isEmpty, let profile = activeProfile {
            KeychainStore.save(account: profile.keychainAccount, value: trimmedKey)
            keyDraft = ""
        }
        defaults.set(ownKind.rawValue, forKey: Self.kindKey)
        defaults.set(ownBaseURL, forKey: Self.urlKey)
        defaults.set(ownModel, forKey: Self.modelKey)
        lastError = nil
    }

    func removeOwnKey() {
        if let profile = activeProfile {
            KeychainStore.delete(account: profile.keychainAccount)
        } else {
            KeychainStore.delete(account: ownKind.keychainAccount)
        }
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
            // Reachable host that stores a key is enough. Inference never runs here.
            lanConfigEnabled = config.storesKey == true || config.inference == "client"
            if lanConfigEnabled != true {
                lastError = LLMPickerError.lanUnavailable.localizedDescription
            }
        } catch {
            lanConfigEnabled = false
            lastError = LLMPickerError.lanUnavailable.localizedDescription
        }
    }

    func snapshot() -> LLMRuntimeSnapshot {
        let profile = activeProfile
        let account = profile?.keychainAccount ?? ownKind.keychainAccount
        return LLMRuntimeSnapshot(
            mode: mode,
            ownKind: profile?.kind ?? ownKind,
            baseURL: profile?.baseURL ?? ownBaseURL,
            model: profile?.model ?? ownModel,
            hasKey: hasOwnKey,
            localKey: KeychainStore.load(account: account)
        )
    }

    static func normalizeURL(_ value: String) -> String {
        LLMURL.normalize(value)
    }
}
