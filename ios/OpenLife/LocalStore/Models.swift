import Foundation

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
