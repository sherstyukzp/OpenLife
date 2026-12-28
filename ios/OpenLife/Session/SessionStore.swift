import Foundation
import Observation

/// JWT, device id and host URLs. Secrets stay in Keychain; URLs in UserDefaults.
@MainActor
@Observable
final class SessionStore {
    private static let accessAccount = "session.accessToken"
    private static let refreshAccount = "session.refreshToken"
    private static let deviceAccount = "session.deviceId"
    private static let lanURLKey = "host.lanURL"
    private static let tailscaleURLKey = "host.tailscaleURL"
    private static let offlineOnlyKey = "session.offlineOnly"

    var lanURL: String
    var tailscaleURL: String
    var deviceId: String
    var isPaired: Bool
    var offlineOnly: Bool
    var lastError: String?

    init() {
        let defaults = UserDefaults.standard
        lanURL = defaults.string(forKey: Self.lanURLKey) ?? "http://openlife.local:8787"
        tailscaleURL = defaults.string(forKey: Self.tailscaleURLKey) ?? ""
        if let existing = KeychainStore.load(account: Self.deviceAccount), !existing.isEmpty {
            deviceId = existing
        } else {
            let id = UUID().uuidString.lowercased()
            KeychainStore.save(account: Self.deviceAccount, value: id)
            deviceId = id
        }
        isPaired = KeychainStore.load(account: Self.accessAccount) != nil
        let args = ProcessInfo.processInfo.arguments
        if args.contains("--ui-testing-connect") {
            KeychainStore.delete(account: Self.accessAccount)
            KeychainStore.delete(account: Self.refreshAccount)
            isPaired = false
            offlineOnly = false
        } else if args.contains("--ui-testing-offline") {
            offlineOnly = true
        } else {
            offlineOnly = defaults.bool(forKey: Self.offlineOnlyKey)
        }
    }

    var accessToken: String? {
        KeychainStore.load(account: Self.accessAccount)
    }

    var refreshToken: String? {
        KeychainStore.load(account: Self.refreshAccount)
    }

    var deviceName: String {
        #if targetEnvironment(simulator)
        return "iOS Simulator"
        #else
        return ProcessInfo.processInfo.hostName
        #endif
    }

    func saveHosts() {
        UserDefaults.standard.set(lanURL.trimmingCharacters(in: .whitespacesAndNewlines), forKey: Self.lanURLKey)
        UserDefaults.standard.set(tailscaleURL.trimmingCharacters(in: .whitespacesAndNewlines), forKey: Self.tailscaleURLKey)
    }

    func candidateURLs() -> [String] {
        [lanURL, tailscaleURL]
            .map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
            .map { $0.hasSuffix("/") ? String($0.dropLast()) : $0 }
            .filter { !$0.isEmpty }
    }

    func applyTokens(access: String, refresh: String) {
        KeychainStore.save(account: Self.accessAccount, value: access)
        KeychainStore.save(account: Self.refreshAccount, value: refresh)
        isPaired = true
        offlineOnly = false
        UserDefaults.standard.set(false, forKey: Self.offlineOnlyKey)
        saveHosts()
    }

    func enterOfflineMode() {
        offlineOnly = true
        UserDefaults.standard.set(true, forKey: Self.offlineOnlyKey)
        lastError = nil
    }

    func signOut() {
        KeychainStore.delete(account: Self.accessAccount)
        KeychainStore.delete(account: Self.refreshAccount)
        isPaired = false
        offlineOnly = false
        UserDefaults.standard.set(false, forKey: Self.offlineOnlyKey)
    }

    var hasEnteredApp: Bool {
        isPaired || offlineOnly
    }
}
