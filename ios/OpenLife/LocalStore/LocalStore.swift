import Foundation
import Observation

/// On-device SQLite. The UI always reads and writes here; LAN sync is a later push of `pending_mutations`.
@MainActor
@Observable
final class LocalStore {
    let db: SQLiteDatabase
    private(set) var tasks: [LocalTask] = []
    private(set) var lifeEntities: [LocalLifeEntity] = []
    func replaceLifeEntities(_ entities: [LocalLifeEntity]) { lifeEntities = entities }
    var folders: [LocalFolder] = []
    var channels: [LocalChannel] = []
    var channelMessages: [LocalMessage] = []

    init(path: String? = nil) throws {
        let file = path ?? Self.defaultPath()
        try FileManager.default.createDirectory(
            at: URL(fileURLWithPath: file).deletingLastPathComponent(),
            withIntermediateDirectories: true
        )
        db = try SQLiteDatabase(path: file)
        try Self.migrate(db)
        try Self.backfillWorkspaceMutations(db)
        try ensureInbox()
        try reload()
    }

    static func inMemory() throws -> LocalStore {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("openlife-tests-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return try LocalStore(path: dir.appendingPathComponent("openlife.sqlite3").path)
    }

    static func defaultPath() -> String {
        let dir = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
            ?? URL(fileURLWithPath: NSTemporaryDirectory())
        let folder = dir.appendingPathComponent("OpenLife", isDirectory: true)
        return folder.appendingPathComponent("openlife.sqlite3").path
    }

    func reload() throws {
        let pending = try pendingClientIds()
        let conflicted = try conflictedClientIds()
        let rows = try db.query(
            """
            SELECT client_id, title, notes, priority, due_date, scheduled_date, start_time, end_time,
                   completed_at, is_inbox, sort_order, is_archived, project_client_id, goal_client_id,
                   created_at, updated_at, version, base_version
            FROM tasks
            WHERE is_archived = 0
            ORDER BY sort_order, created_at
            """
        )
        tasks = rows.map { row in
            let clientId = row.required("client_id")
            let status: MutationSyncStatus
            if conflicted.contains(clientId) {
                status = .conflicted
            } else if pending.contains(clientId) {
                status = .pending
            } else {
                status = .synced
            }
            return LocalTask(
                clientId: clientId,
                title: row.required("title"),
                notes: row.string("notes"),
                priority: row.int("priority"),
                dueDate: row.string("due_date"),
                scheduledDate: row.string("scheduled_date"),
                startTime: row.string("start_time"),
                endTime: row.string("end_time"),
                completedAt: row.string("completed_at"),
                isInbox: row.bool("is_inbox"),
                sortOrder: row.int("sort_order"),
                isArchived: row.bool("is_archived"),
                projectClientId: row.string("project_client_id"),
                goalClientId: row.string("goal_client_id"),
                createdAt: row.required("created_at"),
                updatedAt: row.required("updated_at"),
                version: row.int("version"),
                baseVersion: row.int("base_version"),
                syncStatus: status
            )
        }
        try reloadWorkspace()
        try reloadChannelMessages()
        try reloadLifeEntities()
    }

    /// Writes locally and enqueues a mutation. Does not wait for the network.
    @discardableResult
    func createTask(
        title: String,
        notes: String? = nil,
        isInbox: Bool = true,
        projectClientId: String? = nil
    ) throws -> LocalTask {
        let trimmed = title.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            throw StoreError.emptyTitle
        }
        let clientId = UUID().uuidString.lowercased()
        let mutationId = UUID().uuidString.lowercased()
        let ts = TimeStamp.now()
        let inbox = projectClientId == nil ? isInbox : false
        let payload = TaskPayload(
            title: trimmed,
            notes: notes,
            priority: 0,
            dueDate: nil,
            scheduledDate: nil,
            startTime: nil,
            endTime: nil,
            isInbox: inbox,
            sortOrder: 0,
            projectClientId: projectClientId,
            goalClientId: nil
        )
        let payloadJSON = try payload.json()
        try db.transaction {
            try db.run(
                """
                INSERT INTO tasks (
                    client_id, title, notes, priority, due_date, scheduled_date, start_time, end_time,
                    completed_at, is_inbox, sort_order, is_archived, project_client_id, goal_client_id,
                    created_at, updated_at, version, base_version
                ) VALUES (?, ?, ?, 0, NULL, NULL, NULL, NULL, NULL, ?, 0, 0, ?, NULL, ?, ?, 1, 0)
                """,
                binds: [
                    .text(clientId),
                    .text(trimmed),
                    .opt(notes),
                    .bool(inbox),
                    .opt(projectClientId),
                    .text(ts),
                    .text(ts),
                ]
            )
            try db.run(
                """
                INSERT INTO pending_mutations (
                    id, entity_type, client_id, mutation_id, op, payload, base_version, version, created_at, status
                ) VALUES (?, 'task', ?, ?, 'create', ?, 0, 1, ?, 'pending')
                """,
                binds: [
                    .text(UUID().uuidString.lowercased()),
                    .text(clientId),
                    .text(mutationId),
                    .text(payloadJSON),
                    .text(ts),
                ]
            )
        }
        try reload()
        return tasks.first { $0.clientId == clientId }!
    }

    func completeTask(clientId: String) throws {
        let ts = TimeStamp.now()
        guard let existing = tasks.first(where: { $0.clientId == clientId }) else { return }
        try db.transaction {
            try db.run(
                "UPDATE tasks SET completed_at = ?, updated_at = ?, version = version + 1 WHERE client_id = ?",
                binds: [.text(ts), .text(ts), .text(clientId)]
            )
            try enqueueLocked(
                entityType: "task",
                clientId: clientId,
                op: "update",
                payload: TaskPayload(from: existing, completedAt: ts),
                baseVersion: existing.baseVersion,
                version: existing.version + 1
            )
        }
        try reload()
    }

    func deleteTask(clientId: String) throws {
        guard let existing = tasks.first(where: { $0.clientId == clientId }) else { return }
        let ts = TimeStamp.now()
        try db.transaction {
            try db.run("DELETE FROM tasks WHERE client_id = ?", binds: [.text(clientId)])
            try enqueueLocked(
                entityType: "task",
                clientId: clientId,
                op: "delete",
                payload: TaskPayload(from: existing),
                baseVersion: existing.baseVersion,
                version: existing.version + 1
            )
        }
        try reload()
    }

    func pendingMutations() throws -> [PendingMutation] {
        let rows = try db.query(
            """
            SELECT id, entity_type, client_id, mutation_id, op, payload, base_version, version, created_at, status
            FROM pending_mutations
            WHERE status = 'pending'
            ORDER BY created_at
            """
        )
        return rows.map { row in
            PendingMutation(
                id: row.required("id"),
                entityType: row.required("entity_type"),
                clientId: row.required("client_id"),
                mutationId: row.required("mutation_id"),
                op: row.required("op"),
                payloadJSON: row.required("payload"),
                baseVersion: row.int("base_version"),
                version: row.int("version"),
                createdAt: row.required("created_at"),
                status: MutationSyncStatus(rawValue: row.required("status")) ?? .pending
            )
        }
    }

    func markMutation(mutationId: String, status: MutationSyncStatus, serverVersion: Int64?) throws {
        let rows = try db.query(
            "SELECT client_id, entity_type FROM pending_mutations WHERE mutation_id = ?",
            binds: [.text(mutationId)]
        )
        if status == .synced {
            try db.run(
                "DELETE FROM pending_mutations WHERE mutation_id = ?",
                binds: [.text(mutationId)]
            )
            if let serverVersion, let row = rows.first {
                let entityType = row.required("entity_type")
                let clientId = row.required("client_id")
                let table: String
                switch entityType {
                case "task":
                    table = "tasks"
                case "channel_message":
                    table = "channel_messages"
                case "folder":
                    table = "folders"
                case "channel":
                    table = "channels"
                default:
                    table = "life_entities"
                }
                try db.run(
                    "UPDATE \(table) SET version = ?, base_version = ? WHERE client_id = ?",
                    binds: [.int(serverVersion), .int(serverVersion), .text(clientId)]
                )
            }
        } else {
            try db.run(
                "UPDATE pending_mutations SET status = ? WHERE mutation_id = ?",
                binds: [.text(status.rawValue), .text(mutationId)]
            )
        }
        try reload()
    }

    func applyPulledTask(_ record: SyncRecord) throws {
        guard record.entityType == "task" else { return }
        let payload = try TaskPayload.decode(record.payloadJSON)
        let ts = record.updatedAt
        if record.isArchived {
            try db.run("DELETE FROM tasks WHERE client_id = ?", binds: [.text(record.clientId)])
            try reload()
            return
        }
        let exists = try db.query(
            "SELECT client_id FROM tasks WHERE client_id = ?",
            binds: [.text(record.clientId)]
        )
        if exists.isEmpty {
            try db.run(
                """
                INSERT INTO tasks (
                    client_id, title, notes, priority, due_date, scheduled_date, start_time, end_time,
                    completed_at, is_inbox, sort_order, is_archived, project_client_id, goal_client_id,
                    created_at, updated_at, version, base_version
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, NULL, ?, ?, 0, ?, ?, ?, ?, ?, ?)
                """,
                binds: [
                    .text(record.clientId),
                    .text(payload.title),
                    .opt(payload.notes),
                    .int(payload.priority ?? 0),
                    .opt(payload.dueDate),
                    .opt(payload.scheduledDate),
                    .opt(payload.startTime),
                    .opt(payload.endTime),
                    .bool(payload.isInbox ?? true),
                    .int(payload.sortOrder ?? 0),
                    .opt(payload.projectClientId),
                    .opt(payload.goalClientId),
                    .text(ts),
                    .text(ts),
                    .int(record.version),
                    .int(record.version),
                ]
            )
        } else {
            try db.run(
                """
                UPDATE tasks SET title = ?, notes = ?, priority = ?, due_date = ?, scheduled_date = ?,
                    start_time = ?, end_time = ?, is_inbox = ?, sort_order = ?,
                    project_client_id = ?, goal_client_id = ?, updated_at = ?, version = ?, base_version = ?
                WHERE client_id = ?
                """,
                binds: [
                    .text(payload.title),
                    .opt(payload.notes),
                    .int(payload.priority ?? 0),
                    .opt(payload.dueDate),
                    .opt(payload.scheduledDate),
                    .opt(payload.startTime),
                    .opt(payload.endTime),
                    .bool(payload.isInbox ?? true),
                    .int(payload.sortOrder ?? 0),
                    .opt(payload.projectClientId),
                    .opt(payload.goalClientId),
                    .text(ts),
                    .int(record.version),
                    .int(record.version),
                    .text(record.clientId),
                ]
            )
        }
        try reload()
    }

    func syncCursor() throws -> Int64 {
        let rows = try db.query("SELECT value FROM sync_state WHERE key = 'since_version'")
        return rows.first.map { Int64($0.required("value")) ?? 0 } ?? 0
    }

    func setSyncCursor(_ value: Int64) throws {
        try db.run(
            "INSERT INTO sync_state (key, value) VALUES ('since_version', ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            binds: [.text(String(value))]
        )
    }

    func pendingCount() throws -> Int {
        try pendingMutations().count
    }

    func pendingClientIds() throws -> Set<String> {
        let rows = try db.query(
            "SELECT DISTINCT client_id FROM pending_mutations WHERE status = 'pending'"
        )
        return Set(rows.map { $0.required("client_id") })
    }

    func conflictedClientIds() throws -> Set<String> {
        let rows = try db.query(
            "SELECT DISTINCT client_id FROM pending_mutations WHERE status = 'conflicted'"
        )
        return Set(rows.map { $0.required("client_id") })
    }

    private func enqueueLocked(
        entityType: String,
        clientId: String,
        op: String,
        payload: TaskPayload,
        baseVersion: Int64,
        version: Int64
    ) throws {
        try enqueueLocked(
            entityType: entityType,
            clientId: clientId,
            op: op,
            payloadJSON: try payload.json(),
            baseVersion: baseVersion,
            version: version
        )
    }

    func enqueueLocked(
        entityType: String,
        clientId: String,
        op: String,
        payloadJSON: String,
        baseVersion: Int64,
        version: Int64
    ) throws {
        try db.run(
            """
            INSERT INTO pending_mutations (
                id, entity_type, client_id, mutation_id, op, payload, base_version, version, created_at, status
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 'pending')
            """,
            binds: [
                .text(UUID().uuidString.lowercased()),
                .text(entityType),
                .text(clientId),
                .text(UUID().uuidString.lowercased()),
                .text(op),
                .text(payloadJSON),
                .int(baseVersion),
                .int(version),
                .text(TimeStamp.now()),
            ]
        )
    }

    private static func migrate(_ db: SQLiteDatabase) throws {
        try db.exec(
            """
            CREATE TABLE IF NOT EXISTS tasks (
                client_id TEXT PRIMARY KEY NOT NULL,
                title TEXT NOT NULL,
                notes TEXT,
                priority INTEGER NOT NULL DEFAULT 0,
                due_date TEXT,
                scheduled_date TEXT,
                start_time TEXT,
                end_time TEXT,
                completed_at TEXT,
                is_inbox INTEGER NOT NULL DEFAULT 1,
                sort_order INTEGER NOT NULL DEFAULT 0,
                is_archived INTEGER NOT NULL DEFAULT 0,
                project_client_id TEXT,
                goal_client_id TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                version INTEGER NOT NULL DEFAULT 1,
                base_version INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS pending_mutations (
                id TEXT PRIMARY KEY NOT NULL,
                entity_type TEXT NOT NULL,
                client_id TEXT NOT NULL,
                mutation_id TEXT NOT NULL UNIQUE,
                op TEXT NOT NULL,
                payload TEXT NOT NULL,
                base_version INTEGER NOT NULL,
                version INTEGER NOT NULL,
                created_at TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'pending'
            );
            CREATE TABLE IF NOT EXISTS sync_state (
                key TEXT PRIMARY KEY NOT NULL,
                value TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS pending_mutations_status ON pending_mutations (status);
            CREATE TABLE IF NOT EXISTS folders (
                client_id TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0,
                is_expanded INTEGER NOT NULL DEFAULT 1,
                created_at TEXT NOT NULL DEFAULT '',
                updated_at TEXT NOT NULL DEFAULT '',
                version INTEGER NOT NULL DEFAULT 1,
                base_version INTEGER NOT NULL DEFAULT 0,
                is_archived INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS channels (
                client_id TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                summary TEXT,
                tint TEXT NOT NULL DEFAULT 'green',
                symbol TEXT NOT NULL DEFAULT 'check',
                folder_client_id TEXT,
                is_inbox INTEGER NOT NULL DEFAULT 0,
                sort_order INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL DEFAULT '',
                updated_at TEXT NOT NULL DEFAULT '',
                version INTEGER NOT NULL DEFAULT 1,
                base_version INTEGER NOT NULL DEFAULT 0,
                is_archived INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS channel_messages (
                client_id TEXT PRIMARY KEY NOT NULL,
                channel_client_id TEXT NOT NULL,
                role TEXT NOT NULL DEFAULT 'user',
                body TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                version INTEGER NOT NULL DEFAULT 1,
                base_version INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS channel_messages_channel
                ON channel_messages (channel_client_id, created_at);
            CREATE TABLE IF NOT EXISTS life_entities (
                client_id TEXT PRIMARY KEY NOT NULL,
                entity_type TEXT NOT NULL,
                name TEXT NOT NULL,
                payload TEXT NOT NULL,
                is_archived INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                version INTEGER NOT NULL DEFAULT 1,
                base_version INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS life_entities_type
                ON life_entities (entity_type, is_archived);
            """
        )
        try addColumn(db, table: "folders", column: "created_at", sqlType: "TEXT NOT NULL DEFAULT ''")
        try addColumn(db, table: "folders", column: "updated_at", sqlType: "TEXT NOT NULL DEFAULT ''")
        try addColumn(db, table: "folders", column: "version", sqlType: "INTEGER NOT NULL DEFAULT 1")
        try addColumn(db, table: "folders", column: "base_version", sqlType: "INTEGER NOT NULL DEFAULT 0")
        try addColumn(db, table: "folders", column: "is_archived", sqlType: "INTEGER NOT NULL DEFAULT 0")
        try addColumn(db, table: "channels", column: "created_at", sqlType: "TEXT NOT NULL DEFAULT ''")
        try addColumn(db, table: "channels", column: "updated_at", sqlType: "TEXT NOT NULL DEFAULT ''")
        try addColumn(db, table: "channels", column: "version", sqlType: "INTEGER NOT NULL DEFAULT 1")
        try addColumn(db, table: "channels", column: "base_version", sqlType: "INTEGER NOT NULL DEFAULT 0")
        try addColumn(db, table: "channels", column: "is_archived", sqlType: "INTEGER NOT NULL DEFAULT 0")
    }

    private static func addColumn(_ db: SQLiteDatabase, table: String, column: String, sqlType: String) throws {
        do {
            try db.exec("ALTER TABLE \(table) ADD COLUMN \(column) \(sqlType)")
        } catch {
            let message = error.localizedDescription.lowercased()
            if !message.contains("duplicate column") {
                throw error
            }
        }
    }

    /// Existing local folders/channels never entered the sync queue. Push them once.
    private static func backfillWorkspaceMutations(_ db: SQLiteDatabase) throws {
        let ts = TimeStamp.now()
        try db.exec(
            """
            UPDATE folders SET created_at = '\(ts)' WHERE created_at IS NULL OR created_at = '';
            UPDATE folders SET updated_at = '\(ts)' WHERE updated_at IS NULL OR updated_at = '';
            UPDATE channels SET created_at = '\(ts)' WHERE created_at IS NULL OR created_at = '';
            UPDATE channels SET updated_at = '\(ts)' WHERE updated_at IS NULL OR updated_at = '';
            """
        )
        let pending = try db.query(
            "SELECT DISTINCT entity_type || ':' || client_id AS k FROM pending_mutations"
        )
        let queued = Set(pending.map { $0.required("k") })
        let folders = try db.query(
            """
            SELECT client_id, name, sort_order, is_expanded, version, base_version
            FROM folders WHERE is_archived = 0 AND base_version = 0
            """
        )
        for row in folders {
            let clientId = row.required("client_id")
            if queued.contains("folder:\(clientId)") { continue }
            let payload = FolderPayload(
                name: row.required("name"),
                sortOrder: row.int("sort_order"),
                isExpanded: row.bool("is_expanded")
            )
            try insertPendingLocked(
                db,
                entityType: "folder",
                clientId: clientId,
                op: "create",
                payloadJSON: try payload.json(),
                baseVersion: row.int("base_version"),
                version: max(row.int("version"), Int64(1)),
                createdAt: ts
            )
        }
        let channels = try db.query(
            """
            SELECT client_id, name, summary, tint, symbol, folder_client_id, is_inbox, sort_order, version, base_version
            FROM channels WHERE is_archived = 0 AND base_version = 0
            """
        )
        for row in channels {
            let clientId = row.required("client_id")
            if clientId == InboxChannel.clientId || row.bool("is_inbox") { continue }
            if queued.contains("channel:\(clientId)") { continue }
            let payload = ChannelPayload(
                name: row.required("name"),
                summary: row.string("summary"),
                tint: row.required("tint"),
                symbol: row.required("symbol"),
                folderClientId: row.string("folder_client_id"),
                isInbox: false,
                sortOrder: row.int("sort_order")
            )
            try insertPendingLocked(
                db,
                entityType: "channel",
                clientId: clientId,
                op: "create",
                payloadJSON: try payload.json(),
                baseVersion: row.int("base_version"),
                version: max(row.int("version"), Int64(1)),
                createdAt: ts
            )
        }
    }

    fileprivate static func insertPendingLocked(
        _ db: SQLiteDatabase,
        entityType: String,
        clientId: String,
        op: String,
        payloadJSON: String,
        baseVersion: Int64,
        version: Int64,
        createdAt: String
    ) throws {
        try db.run(
            """
            INSERT INTO pending_mutations (
                id, entity_type, client_id, mutation_id, op, payload, base_version, version, created_at, status
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 'pending')
            """,
            binds: [
                .text(UUID().uuidString.lowercased()),
                .text(entityType),
                .text(clientId),
                .text(UUID().uuidString.lowercased()),
                .text(op),
                .text(payloadJSON),
                .int(baseVersion),
                .int(version),
                .text(createdAt),
            ]
        )
    }
}

enum StoreError: Error, LocalizedError, Equatable {
        case emptyTitle
        case emptyChannelName
        case emptyFolderName
        case emptyMessage
        case cannotEditInbox
        case cannotDeleteInbox
        case channelMissing

    var errorDescription: String? {
        switch self {
        case .emptyTitle:
            return "Назва задачі порожня"
        case .emptyMessage:
            return "Повідомлення порожнє"
        case .emptyChannelName:
            return "Назва каналу порожня"
        case .emptyFolderName:
            return "Назва теки порожня"
        case .cannotEditInbox:
            return "Канал «Усе» не можна змінити"
        case .cannotDeleteInbox:
            return "Канал «Усе» не можна видалити"
        case .channelMissing:
            return "Канал не знайдено"
        }
    }
}

struct TaskPayload: Codable, Equatable {
    var title: String
    var notes: String?
    var priority: Int64?
    var dueDate: String?
    var scheduledDate: String?
    var startTime: String?
    var endTime: String?
    var completedAt: String?
    var isInbox: Bool?
    var sortOrder: Int64?
    var projectClientId: String?
    var goalClientId: String?

    enum CodingKeys: String, CodingKey {
        case title, notes, priority
        case dueDate = "due_date"
        case scheduledDate = "scheduled_date"
        case startTime = "start_time"
        case endTime = "end_time"
        case completedAt = "completed_at"
        case isInbox = "is_inbox"
        case sortOrder = "sort_order"
        case projectClientId = "project_client_id"
        case goalClientId = "goal_client_id"
    }

    init(
        title: String,
        notes: String? = nil,
        priority: Int64? = 0,
        dueDate: String? = nil,
        scheduledDate: String? = nil,
        startTime: String? = nil,
        endTime: String? = nil,
        completedAt: String? = nil,
        isInbox: Bool? = true,
        sortOrder: Int64? = 0,
        projectClientId: String? = nil,
        goalClientId: String? = nil
    ) {
        self.title = title
        self.notes = notes
        self.priority = priority
        self.dueDate = dueDate
        self.scheduledDate = scheduledDate
        self.startTime = startTime
        self.endTime = endTime
        self.completedAt = completedAt
        self.isInbox = isInbox
        self.sortOrder = sortOrder
        self.projectClientId = projectClientId
        self.goalClientId = goalClientId
    }

    init(from task: LocalTask, completedAt: String? = nil) {
        self.init(
            title: task.title,
            notes: task.notes,
            priority: task.priority,
            dueDate: task.dueDate,
            scheduledDate: task.scheduledDate,
            startTime: task.startTime,
            endTime: task.endTime,
            completedAt: completedAt ?? task.completedAt,
            isInbox: task.isInbox,
            sortOrder: task.sortOrder,
            projectClientId: task.projectClientId,
            goalClientId: task.goalClientId
        )
    }

    func json() throws -> String {
        let data = try JSONEncoder().encode(self)
        return String(data: data, encoding: .utf8) ?? "{}"
    }

    static func decode(_ json: String) throws -> TaskPayload {
        guard let data = json.data(using: .utf8) else {
            return TaskPayload(title: "")
        }
        return try JSONDecoder().decode(TaskPayload.self, from: data)
    }
}

struct FolderPayload: Codable, Equatable {
    var name: String
    var sortOrder: Int64
    var isExpanded: Bool

    enum CodingKeys: String, CodingKey {
        case name
        case sortOrder = "sort_order"
        case isExpanded = "is_expanded"
    }

    func json() throws -> String {
        let data = try JSONEncoder().encode(self)
        return String(data: data, encoding: .utf8) ?? "{}"
    }

    static func decode(_ json: String) throws -> FolderPayload {
        guard let data = json.data(using: .utf8) else {
            return FolderPayload(name: "", sortOrder: 0, isExpanded: true)
        }
        return try JSONDecoder().decode(FolderPayload.self, from: data)
    }
}

struct ChannelPayload: Codable, Equatable {
    var name: String
    var summary: String?
    var tint: String
    var symbol: String
    var folderClientId: String?
    var isInbox: Bool
    var sortOrder: Int64

    enum CodingKeys: String, CodingKey {
        case name, summary, tint, symbol
        case folderClientId = "folder_client_id"
        case isInbox = "is_inbox"
        case sortOrder = "sort_order"
    }

    func json() throws -> String {
        let data = try JSONEncoder().encode(self)
        return String(data: data, encoding: .utf8) ?? "{}"
    }

    static func decode(_ json: String) throws -> ChannelPayload {
        guard let data = json.data(using: .utf8) else {
            return ChannelPayload(
                name: "",
                summary: nil,
                tint: "green",
                symbol: "check",
                folderClientId: nil,
                isInbox: false,
                sortOrder: 0
            )
        }
        return try JSONDecoder().decode(ChannelPayload.self, from: data)
    }
}

struct SyncRecord: Equatable, Sendable {
    var entityType: String
    var clientId: String
    var updatedAt: String
    var isArchived: Bool
    var version: Int64
    var payloadJSON: String
}
