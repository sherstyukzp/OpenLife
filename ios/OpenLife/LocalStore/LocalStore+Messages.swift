import Foundation

extension LocalStore {
    func messages(in channelClientId: String) -> [LocalMessage] {
        channelMessages.filter { $0.channelClientId == channelClientId }
    }

    func reloadChannelMessages() throws {
        let pending = try pendingClientIds()
        let conflicted = try conflictedClientIds()
        let rows = try db.query(
            """
            SELECT client_id, channel_client_id, role, body, created_at, updated_at, version, base_version
            FROM channel_messages
            ORDER BY created_at
            """
        )
        channelMessages = rows.map { row in
            let clientId = row.required("client_id")
            let status: MutationSyncStatus
            if conflicted.contains(clientId) {
                status = .conflicted
            } else if pending.contains(clientId) {
                status = .pending
            } else {
                status = .synced
            }
            return LocalMessage(
                clientId: clientId,
                channelClientId: row.required("channel_client_id"),
                role: ChatRole.parse(row.string("role")),
                content: row.required("body"),
                createdAt: row.required("created_at"),
                updatedAt: row.required("updated_at"),
                version: row.int("version"),
                baseVersion: row.int("base_version"),
                syncStatus: status
            )
        }
    }

    /// Persist one transcript line on `channelClientId`. Composer uses `.user`;
    /// a later LLM pass writes `.assistant` into the same channel.
    @discardableResult
    func createMessage(
        channelClientId: String,
        body: String,
        role: ChatRole = .user
    ) throws -> LocalMessage {
        let trimmed = body.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { throw StoreError.emptyMessage }
        guard channel(clientId: channelClientId) != nil else {
            throw StoreError.channelMissing
        }
        let clientId = UUID().uuidString.lowercased()
        let ts = TimeStamp.now()
        let payload = ChannelMessagePayload(
            body: trimmed,
            channelClientId: channelClientId,
            role: role.rawValue
        )
        try db.transaction {
            try db.run(
                """
                INSERT INTO channel_messages (
                    client_id, channel_client_id, role, body, created_at, updated_at, version, base_version
                ) VALUES (?, ?, ?, ?, ?, ?, 1, 0)
                """,
                binds: [
                    .text(clientId),
                    .text(channelClientId),
                    .text(role.rawValue),
                    .text(trimmed),
                    .text(ts),
                    .text(ts),
                ]
            )
            try enqueueLocked(
                entityType: "channel_message",
                clientId: clientId,
                op: "create",
                payloadJSON: try payload.json(),
                baseVersion: 0,
                version: 1
            )
        }
        try reloadChannelMessages()
        return channelMessages.first { $0.clientId == clientId }!
    }

    @discardableResult
    func appendMessage(
        channelClientId: String,
        role: ChatRole,
        content: String
    ) throws -> LocalMessage {
        try createMessage(channelClientId: channelClientId, body: content, role: role)
    }

    func applyPulledChannelMessage(_ record: SyncRecord) throws {
        guard record.entityType == "channel_message" else { return }
        let payload = try ChannelMessagePayload.decode(record.payloadJSON)
        if record.isArchived {
            try db.run("DELETE FROM channel_messages WHERE client_id = ?", binds: [.text(record.clientId)])
            try reloadChannelMessages()
            return
        }
        let channelId = payload.channelClientId.trimmingCharacters(in: .whitespacesAndNewlines)
        let body = payload.body.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !channelId.isEmpty, !body.isEmpty else { return }
        let role = ChatRole.parse(payload.role).rawValue
        let ts = record.updatedAt
        let exists = try db.query(
            "SELECT client_id FROM channel_messages WHERE client_id = ?",
            binds: [.text(record.clientId)]
        )
        if exists.isEmpty {
            try db.run(
                """
                INSERT INTO channel_messages (
                    client_id, channel_client_id, role, body, created_at, updated_at, version, base_version
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
                """,
                binds: [
                    .text(record.clientId),
                    .text(channelId),
                    .text(role),
                    .text(body),
                    .text(ts),
                    .text(ts),
                    .int(record.version),
                    .int(record.version),
                ]
            )
        } else {
            try db.run(
                """
                UPDATE channel_messages
                SET channel_client_id = ?, role = ?, body = ?, updated_at = ?, version = ?, base_version = ?
                WHERE client_id = ?
                """,
                binds: [
                    .text(channelId),
                    .text(role),
                    .text(body),
                    .text(ts),
                    .int(record.version),
                    .int(record.version),
                    .text(record.clientId),
                ]
            )
        }
        try reloadChannelMessages()
    }

    func deleteMessages(in channelClientId: String) throws {
        let existing = messages(in: channelClientId)
        try db.transaction {
            for message in existing {
                let payload = ChannelMessagePayload(
                    body: message.content,
                    channelClientId: message.channelClientId,
                    role: message.role.rawValue
                )
                try enqueueLocked(
                    entityType: "channel_message",
                    clientId: message.clientId,
                    op: "delete",
                    payloadJSON: try payload.json(),
                    baseVersion: message.baseVersion,
                    version: message.version + 1
                )
            }
            try db.run(
                "DELETE FROM channel_messages WHERE channel_client_id = ?",
                binds: [.text(channelClientId)]
            )
        }
        try reloadChannelMessages()
    }
}

struct ChannelMessagePayload: Codable, Equatable {
    var body: String
    var channelClientId: String
    var role: String?

    enum CodingKeys: String, CodingKey {
        case body
        case channelClientId = "channel_client_id"
        case role
    }

    func json() throws -> String {
        let data = try JSONEncoder().encode(self)
        return String(data: data, encoding: .utf8) ?? "{}"
    }

    static func decode(_ json: String) throws -> ChannelMessagePayload {
        guard let data = json.data(using: .utf8) else {
            return ChannelMessagePayload(body: "", channelClientId: "")
        }
        return try JSONDecoder().decode(ChannelMessagePayload.self, from: data)
    }
}
