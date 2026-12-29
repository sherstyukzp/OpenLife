import Foundation

extension LocalStore {
    var inbox: LocalChannel? {
        channels.first(where: \.isInbox)
    }

    func channel(clientId: String) -> LocalChannel? {
        channels.first { $0.clientId == clientId }
    }

    func channels(in folderId: String) -> [LocalChannel] {
        channels
            .filter { $0.folderClientId == folderId }
            .sorted { $0.sortOrder < $1.sortOrder }
    }

    func unfiledChannels() -> [LocalChannel] {
        channels
            .filter { !$0.isInbox && $0.folderClientId == nil }
            .sorted { $0.sortOrder < $1.sortOrder }
    }

    func ensureInbox() throws {
        let rows = try db.query(
            "SELECT client_id FROM channels WHERE is_inbox = 1"
        )
        if rows.isEmpty {
            try db.run(
                """
                INSERT INTO channels (
                    client_id, name, summary, tint, symbol, folder_client_id, is_inbox, sort_order
                ) VALUES (?, ?, ?, 'orange', 'stack', NULL, 1, 0)
                """,
                binds: [
                    .text(InboxChannel.clientId),
                    .text(InboxChannel.name),
                    .text(InboxChannel.summary),
                ]
            )
        }
    }

    func reloadWorkspace() throws {
        let folderRows = try db.query(
            "SELECT client_id, name, sort_order, is_expanded FROM folders ORDER BY sort_order, name"
        )
        folders = folderRows.map { row in
            LocalFolder(
                clientId: row.required("client_id"),
                name: row.required("name"),
                sortOrder: row.int("sort_order"),
                isExpanded: row.bool("is_expanded")
            )
        }

        let channelRows = try db.query(
            """
            SELECT client_id, name, summary, tint, symbol, folder_client_id, is_inbox, sort_order
            FROM channels
            ORDER BY is_inbox DESC, sort_order, name
            """
        )
        channels = channelRows.map { row in
            LocalChannel(
                clientId: row.required("client_id"),
                name: row.required("name"),
                summary: row.string("summary"),
                tint: ChannelTint(rawValue: row.required("tint")) ?? .green,
                symbol: ChannelSymbol(rawValue: row.required("symbol")) ?? .check,
                folderClientId: row.string("folder_client_id"),
                isInbox: row.bool("is_inbox"),
                sortOrder: row.int("sort_order")
            )
        }
        if inbox == nil {
            try ensureInbox()
            try reloadWorkspace()
        }
    }

    @discardableResult
    func createFolder(name: String, isExpanded: Bool = true) throws -> LocalFolder {
        let trimmed = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { throw StoreError.emptyFolderName }
        let clientId = UUID().uuidString.lowercased()
        let sort = (folders.map(\.sortOrder).max() ?? -1) + 1
        try db.run(
            "INSERT INTO folders (client_id, name, sort_order, is_expanded) VALUES (?, ?, ?, ?)",
            binds: [.text(clientId), .text(trimmed), .int(sort), .bool(isExpanded)]
        )
        try reloadWorkspace()
        return folders.first { $0.clientId == clientId }!
    }

    func setFolderExpanded(clientId: String, isExpanded: Bool) throws {
        try db.run(
            "UPDATE folders SET is_expanded = ? WHERE client_id = ?",
            binds: [.bool(isExpanded), .text(clientId)]
        )
        try reloadWorkspace()
    }

    @discardableResult
    func createChannel(
        name: String,
        summary: String? = nil,
        folderClientId: String?,
        tint: ChannelTint = .green,
        symbol: ChannelSymbol = .check
    ) throws -> LocalChannel {
        let trimmed = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { throw StoreError.emptyChannelName }
        let clientId = UUID().uuidString.lowercased()
        let siblings = channels.filter { $0.folderClientId == folderClientId && !$0.isInbox }
        let sort = (siblings.map(\.sortOrder).max() ?? -1) + 1
        let notes = summary?.trimmingCharacters(in: .whitespacesAndNewlines)
        try db.run(
            """
            INSERT INTO channels (
                client_id, name, summary, tint, symbol, folder_client_id, is_inbox, sort_order
            ) VALUES (?, ?, ?, ?, ?, ?, 0, ?)
            """,
            binds: [
                .text(clientId),
                .text(trimmed),
                .opt(notes?.isEmpty == false ? notes : nil),
                .text(tint.rawValue),
                .text(symbol.rawValue),
                .opt(folderClientId),
                .int(sort),
            ]
        )
        try reloadWorkspace()
        return channels.first { $0.clientId == clientId }!
    }

    @discardableResult
    func updateChannel(
        clientId: String,
        name: String,
        summary: String? = nil,
        folderClientId: String?,
        tint: ChannelTint,
        symbol: ChannelSymbol
    ) throws -> LocalChannel {
        guard let existing = channel(clientId: clientId) else {
            throw StoreError.channelMissing
        }
        if existing.isInbox {
            throw StoreError.cannotEditInbox
        }
        let trimmed = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { throw StoreError.emptyChannelName }
        let notes = summary?.trimmingCharacters(in: .whitespacesAndNewlines)
        try db.run(
            """
            UPDATE channels
            SET name = ?, summary = ?, tint = ?, symbol = ?, folder_client_id = ?
            WHERE client_id = ?
            """,
            binds: [
                .text(trimmed),
                .opt(notes?.isEmpty == false ? notes : nil),
                .text(tint.rawValue),
                .text(symbol.rawValue),
                .opt(folderClientId),
                .text(clientId),
            ]
        )
        try reloadWorkspace()
        return channels.first { $0.clientId == clientId }!
    }

    func deleteChannel(clientId: String) throws {
        guard let existing = channel(clientId: clientId) else { return }
        if existing.isInbox {
            throw StoreError.cannotDeleteInbox
        }
        try db.transaction {
            try db.run(
                "DELETE FROM channel_messages WHERE channel_client_id = ?",
                binds: [.text(clientId)]
            )
            try db.run("DELETE FROM channels WHERE client_id = ?", binds: [.text(clientId)])
        }
        try reloadWorkspace()
        try reloadChannelMessages()
    }

    /// Demo tree for UI tests / screenshots: Усе + a folder of channels.
    func seedDemoWorkspace() throws {
        try ensureInbox()
        if channels.contains(where: { !$0.isInbox }) {
            try reloadWorkspace()
            return
        }
        let projects = try createFolder(name: "Проєкти", isExpanded: true)
        _ = try createChannel(
            name: "tacticmap-ua",
            summary: "TacticMap (Android, iOS, Web): релізи й канали",
            folderClientId: projects.clientId,
            tint: .green,
            symbol: .check
        )
        _ = try createChannel(
            name: "tacticmap-en",
            summary: "Англомовні соцмережі, канали й контент",
            folderClientId: projects.clientId,
            tint: .purple,
            symbol: .check
        )
        _ = try createChannel(
            name: "mygun",
            summary: "MyGun (Android, iOS): релізи, соцмережі",
            folderClientId: projects.clientId,
            tint: .green,
            symbol: .check
        )
        _ = try createChannel(
            name: "english",
            summary: nil,
            folderClientId: projects.clientId,
            tint: .pink,
            symbol: .globe
        )
        let life = try createFolder(name: "Сфери життя", isExpanded: false)
        _ = try createChannel(
            name: "Здоровʼя",
            summary: "Сон, тренування, харчування",
            folderClientId: life.clientId,
            tint: .teal,
            symbol: .heart
        )
        try reloadWorkspace()
    }
}
