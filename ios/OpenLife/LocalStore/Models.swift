import Foundation

struct LocalLifeEntity: Identifiable, Equatable, Sendable {
    var id: String { clientId }
    var clientId: String
    var entity: ChatEntityKind
    var name: String
    var payloadJSON: String
    var isArchived: Bool
    var createdAt: String
    var updatedAt: String
    var version: Int64
    var baseVersion: Int64
    var syncStatus: MutationSyncStatus
}

struct LocalTask: Identifiable, Equatable, Sendable {
    var id: String { clientId }
    var clientId: String
    var title: String
    var notes: String?
    var priority: Int64
    var dueDate: String?
    var scheduledDate: String?
    var startTime: String?
    var endTime: String?
    var completedAt: String?
    var isInbox: Bool
    var sortOrder: Int64
    var isArchived: Bool
    var projectClientId: String?
    var goalClientId: String?
    var createdAt: String
    var updatedAt: String
    var version: Int64
    /// Last version the server accepted; 0 if this row has never been pushed.
    var baseVersion: Int64
    var syncStatus: MutationSyncStatus
}

enum MutationSyncStatus: String, Sendable {
    case synced
    case pending
    case conflicted
}

/// Default workspace. Always present, cannot be deleted.
enum InboxChannel {
    static let clientId = "use-inbox"
    static let name = "Усе"
    static let summary = "Ваш основний канал"
}

struct LocalFolder: Identifiable, Equatable, Sendable {
    var id: String { clientId }
    var clientId: String
    var name: String
    var sortOrder: Int64
    var isExpanded: Bool
    var version: Int64 = 1
    var baseVersion: Int64 = 0
}

struct LocalChannel: Identifiable, Equatable, Sendable {
    var id: String { clientId }
    var clientId: String
    var name: String
    var summary: String?
    var tint: ChannelTint
    var symbol: ChannelSymbol
    var folderClientId: String?
    var isInbox: Bool
    var sortOrder: Int64
    var version: Int64 = 1
    var baseVersion: Int64 = 0
}

struct LocalMessage: Identifiable, Equatable, Sendable {
    var id: String { clientId }
    var clientId: String
    var channelClientId: String
    var role: ChatRole
    var content: String
    var createdAt: String
    var updatedAt: String
    var version: Int64
    var baseVersion: Int64
    var syncStatus: MutationSyncStatus
}

enum WorkspaceID: Equatable, Hashable {
    case inbox
    case channel(String)

    var clientId: String {
        switch self {
        case .inbox:
            return InboxChannel.clientId
        case .channel(let id):
            return id
        }
    }
}

enum ChannelTint: String, CaseIterable, Identifiable, Sendable {
    case green
    case purple
    case pink
    case teal
    case orange
    case blue

    var id: String { rawValue }

    var title: String {
        switch self {
        case .green: return "Зелений"
        case .purple: return "Фіолетовий"
        case .pink: return "Рожевий"
        case .teal: return "Бірюзовий"
        case .orange: return "Помаранчевий"
        case .blue: return "Синій"
        }
    }
}

enum ChannelSymbol: String, CaseIterable, Identifiable, Sendable {
    case stack
    case check
    case globe
    case chat
    case heart
    case star
    case bolt
    case folder

    var id: String { rawValue }

    var systemImage: String {
        switch self {
        case .stack: return "square.stack.3d.up.fill"
        case .check: return "checkmark.square.fill"
        case .globe: return "globe.europe.africa.fill"
        case .chat: return "bubble.left.and.bubble.right.fill"
        case .heart: return "heart.fill"
        case .star: return "star.fill"
        case .bolt: return "bolt.fill"
        case .folder: return "folder.fill"
        }
    }
}

struct PendingMutation: Identifiable, Equatable, Sendable {
    var id: String
    var entityType: String
    var clientId: String
    var mutationId: String
    var op: String
    var payloadJSON: String
    var baseVersion: Int64
    var version: Int64
    var createdAt: String
    var status: MutationSyncStatus
}

enum TimeStamp {
    static func now() -> String {
        ISO8601DateFormatter.string(from: Date())
    }
}

private extension ISO8601DateFormatter {
    static let rfc3339: ISO8601DateFormatter = {
        let f = ISO8601DateFormatter()
        f.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        return f
    }()

    static let rfc3339Plain: ISO8601DateFormatter = {
        let f = ISO8601DateFormatter()
        f.formatOptions = [.withInternetDateTime]
        return f
    }()

    static func string(from date: Date) -> String {
        rfc3339.string(from: date)
    }
}
