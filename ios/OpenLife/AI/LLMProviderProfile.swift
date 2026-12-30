import Foundation

struct LLMProviderProfile: Codable, Identifiable, Equatable, Sendable {
    var id: String
    var displayName: String
    var kind: OwnProviderKind
    var baseURL: String
    var model: String

    var keychainAccount: String {
        "llm.provider.\(id).apiKey"
    }

    static func makeDefault(id: String = UUID().uuidString.lowercased(), kind: OwnProviderKind) -> LLMProviderProfile {
        LLMProviderProfile(
            id: id,
            displayName: kind.title,
            kind: kind,
            baseURL: kind.defaultBaseURL,
            model: ""
        )
    }
}