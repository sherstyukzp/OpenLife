import Foundation

extension LocalStore {
    func messages(in channelClientId: String) throws -> [LocalMessage] {
        let rows = try db.query(
            """
            SELECT client_id, channel_client_id, role, content, created_at
            FROM messages
            WHERE channel_client_id = ?
            ORDER BY created_at, client_id
            """,
            binds: [.text(channelClientId)]
        )
        return rows.map { row in
            LocalMessage(
                clientId: row.required("client_id"),
                channelClientId: row.required("channel_client_id"),
                role: ChatRole(rawValue: row.required("role")) ?? .user,
                content: row.required("content"),
                createdAt: row.required("created_at")
            )
        }
    }

    @discardableResult
    func appendMessage(
        channelClientId: String,
        role: ChatRole,
        content: String
    ) throws -> LocalMessage {
        let text = content.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else {
            throw StoreError.emptyMessage
        }
        let message = LocalMessage(
            clientId: UUID().uuidString.lowercased(),
            channelClientId: channelClientId,
            role: role,
            content: text,
            createdAt: TimeStamp.now()
        )
        try db.run(
            """
            INSERT INTO messages (client_id, channel_client_id, role, content, created_at)
            VALUES (?, ?, ?, ?, ?)
            """,
            binds: [
                .text(message.clientId),
                .text(message.channelClientId),
                .text(message.role.rawValue),
                .text(message.content),
                .text(message.createdAt),
            ]
        )
        return message
    }
}
