import Foundation

/// Explicit inference picker. One active mode, no autofailover.
/// Contract matches TacticMap's picker (Built-in / LAN / own key), not TacticMap's hosted SaaS.
enum InferenceMode: String, CaseIterable, Identifiable, Codable, Sendable {
    case onDevice
    case lanSidecar
    case ownProvider

    var id: String { rawValue }

    var title: String {
        switch self {
        case .onDevice: return "На пристрої"
        case .lanSidecar: return "LAN"
        case .ownProvider: return "Власний провайдер"
        }
    }

    var subtitle: String {
        switch self {
        case .onDevice:
            return "Офлайн. Модель на телефоні, Axum не викликається."
        case .lanSidecar:
            return "Ключ з LAN-сервера. Інференс на телефоні, не в Axum."
        case .ownProvider:
            return "Ключ на цьому пристрої. Телефон ходить до вендора напряму."
        }
    }

    var systemImage: String {
        switch self {
        case .onDevice: return "iphone"
        case .lanSidecar: return "home"
        case .ownProvider: return "key"
        }
    }
}

enum OwnProviderKind: String, CaseIterable, Identifiable, Codable, Sendable {
    case openrouter
    case openai
    case anthropic
    case custom

    var id: String { rawValue }

    var title: String {
        switch self {
        case .openrouter: return "OpenRouter"
        case .openai: return "OpenAI"
        case .anthropic: return "Anthropic"
        case .custom: return "OpenAI-compatible URL"
        }
    }

    var defaultBaseURL: String {
        switch self {
        case .openrouter: return "https://openrouter.ai/api/v1"
        case .openai: return "https://api.openai.com/v1"
        case .anthropic: return "https://api.anthropic.com"
        case .custom: return ""
        }
    }

    var requiresKey: Bool {
        true
    }

    var usesAnthropicMessages: Bool {
        self == .anthropic
    }

    var keyPlaceholder: String {
        switch self {
        case .openrouter: return "sk-or-v1-…"
        case .openai: return "sk-…"
        case .anthropic: return "sk-ant-…"
        case .custom: return "API key"
        }
    }

    var keychainAccount: String {
        "llm.\(rawValue).apiKey"
    }
}

enum LLMURL {
    static func normalize(_ value: String) -> String {
        var text = value.trimmingCharacters(in: .whitespacesAndNewlines)
        while text.hasSuffix("/") { text.removeLast() }
        return text
    }
}

extension InferenceMode {
    /// Picker contract: the chosen mode either runs or errors. It never switches itself.
    func resolve(hostReachable: Bool, hasOwnKey: Bool) -> Result<InferenceMode, LLMPickerError> {
        switch self {
        case .onDevice:
            return .success(.onDevice)
        case .lanSidecar:
            return hostReachable ? .success(.lanSidecar) : .failure(.lanUnavailable)
        case .ownProvider:
            return hasOwnKey ? .success(.ownProvider) : .failure(.ownProviderMissingKey)
        }
    }
}

struct LLMRuntime: Equatable, Sendable {
    var mode: InferenceMode
    var ownKind: OwnProviderKind
    var baseURL: String
    var model: String
    var hasKey: Bool
}

enum LLMPickerError: Error, LocalizedError, Equatable {
    case lanUnavailable
    case ownProviderMissingKey
    case noAutofailover

    var errorDescription: String? {
        switch self {
        case .lanUnavailable:
            return "LAN-чат недоступний. Пікер сам не перемикається."
        case .ownProviderMissingKey:
            return "Немає ключа власного провайдера на пристрої"
        case .noAutofailover:
            return "Немає автоперемикання між режимами"
        }
    }
}
