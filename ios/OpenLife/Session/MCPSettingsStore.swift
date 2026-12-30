import Foundation
import Observation

/// Local MCP client credentials (stdio `openlife mcp` uses the same values on desktop).
@MainActor
@Observable
final class MCPSettingsStore {
    private static let urlKey = "mcp.baseURL"
    private static let keyAccount = "mcp.apiKey"

    var baseURL: String {
        didSet { defaults.set(baseURL, forKey: Self.urlKey) }
    }

    var keyDraft: String = ""

    private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        baseURL = defaults.string(forKey: Self.urlKey) ?? ""
    }

    var hasKey: Bool {
        !(KeychainStore.load(account: Self.keyAccount) ?? "").isEmpty
    }

    func save() {
        let trimmedKey = keyDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        if !trimmedKey.isEmpty {
            KeychainStore.save(account: Self.keyAccount, value: trimmedKey)
            keyDraft = ""
        }
        baseURL = LLMURL.normalize(baseURL)
    }

    func removeKey() {
        KeychainStore.delete(account: Self.keyAccount)
        keyDraft = ""
    }

    static let helpCopy = """
    На Mac клієнт MCP запускається командою openlife mcp (stdio). \
    Потрібні OPENLIFE_URL (адреса вашого сервера) та OPENLIFE_API_KEY — \
    ключ можна створити в веб-кабінеті або CLI після входу. \
    HTTP /v1/mcp на сервері поки не реалізовано; телефон зберігає значення для зручності та копіювання.
    """
}