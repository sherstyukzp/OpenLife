import Foundation

/// Which stored host URL the app prefers when talking to the home server.
enum ServerContext: String, CaseIterable, Identifiable, Codable, Sendable {
    case homeLAN
    case tailscale

    var id: String { rawValue }

    var title: String {
        switch self {
        case .homeLAN: return "Домашня мережа"
        case .tailscale: return "Tailscale"
        }
    }

    var shortTitle: String {
        switch self {
        case .homeLAN: return "Мій локальний домашній"
        case .tailscale: return "Tailscale"
        }
    }

    var urlPlaceholder: String {
        switch self {
        case .homeLAN: return ServerUrlHints.lanPlaceholder
        case .tailscale: return ServerUrlHints.tailscalePlaceholder
        }
    }

    var supportingText: String {
        switch self {
        case .homeLAN: return ServerUrlHints.lanSupportingText
        case .tailscale:
            return "Адреса OpenLife через Tailscale (наприклад \(ServerUrlHints.tailscalePlaceholder)). Той самий /v1 API, що й у Wi‑Fi."
        }
    }
}