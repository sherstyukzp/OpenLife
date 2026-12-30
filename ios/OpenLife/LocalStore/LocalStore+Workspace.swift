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
            let ts = TimeStamp.now()
            try db.run(
                """
                INSERT INTO channels (
                    client_id, name, summary, tint, symbol, folder_client_id, is_inbox, sort_order,
                    created_at, updated_at, version, base_version, is_archived
                ) VALUES (?, ?, ?, 'orange', 'stack', NULL, 1, 0, ?, ?, 1, 0, 0)
                """,
                binds: [
                    .text(InboxChannel.clientId),
                    .text(InboxChannel.name),
                    .text(InboxChannel.summary),
                    .text(ts),
                    .text(ts),
                ]
            )
        }
    }

    func reloadWorkspace() throws {
        let folderRows = try db.query(
            """
            SELECT client_id, name, sort_order, is_expanded, version, base_version
            FROM folders
            WHERE is_archived = 0
            ORDER BY sort_order, name
            """
        )
        folders = folderRows.map { row in
            LocalFolder(
                clientId: row.required("client_id"),
                name: row.required("name"),
                sortOrder: row.int("sort_order"),
                isExpanded: row.bool("is_expanded"),
                version: row.int("version"),
                baseVersion: row.int("base_version")
            )
        }

        let channelRows = try db.query(
            """
            SELECT client_id, name, summary, tint, symbol, folder_client_id, is_inbox, sort_order,
                   version, base_version
            FROM channels
            WHERE is_archived = 0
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
                sortOrder: row.int("sort_order"),
                version: row.int("version"),
                baseVersion: row.int("base_version")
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
        let ts = TimeStamp.now()
        let payload = FolderPayload(name: trimmed, sortOrder: sort, isExpanded: isExpanded)
        try db.transaction {
            try db.run(
                """
                INSERT INTO folders (
                    client_id, name, sort_order, is_expanded, created_at, updated_at, version, base_version, is_archived
                ) VALUES (?, ?, ?, ?, ?, ?, 1, 0, 0)
                """,
                binds: [
                    .text(clientId),
                    .text(trimmed),
                    .int(sort),
                    .bool(isExpanded),
                    .text(ts),
                    .text(ts),
                ]
            )
            try enqueueLocked(
                entityType: "folder",
                clientId: clientId,
                op: "create",
                payloadJSON: try payload.json(),
                baseVersion: 0,
                version: 1
            )
        }
        try reloadWorkspace()
        return folders.first { $0.clientId == clientId }!
    }

    func setFolderExpanded(clientId: String, isExpanded: Bool) throws {
        guard let existing = folders.first(where: { $0.clientId == clientId }) else { return }
        let ts = TimeStamp.now()
        let payload = FolderPayload(name: existing.name, sortOrder: existing.sortOrder, isExpanded: isExpanded)
        try db.transaction {
            try db.run(
                "UPDATE folders SET is_expanded = ?, updated_at = ?, version = version + 1 WHERE client_id = ?",
                binds: [.bool(isExpanded), .text(ts), .text(clientId)]
            )
            try enqueueLocked(
                entityType: "folder",
                clientId: clientId,
                op: "update",
                payloadJSON: try payload.json(),
                baseVersion: existing.baseVersion,
                version: existing.version + 1
            )
        }
        try reloadWorkspace()
    }

    func renameFolder(clientId: String, name: String) throws {
        guard let existing = folders.first(where: { $0.clientId == clientId }) else { return }
        let trimmed = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { throw StoreError.emptyFolderName }
        let ts = TimeStamp.now()
        let payload = FolderPayload(name: trimmed, sortOrder: existing.sortOrder, isExpanded: existing.isExpanded)
        try db.transaction {
            try db.run(
                "UPDATE folders SET name = ?, updated_at = ?, version = version + 1 WHERE client_id = ?",
                binds: [.text(trimmed), .text(ts), .text(clientId)]
            )
            try enqueueLocked(
                entityType: "folder",
                clientId: clientId,
                op: "update",
                payloadJSON: try payload.json(),
                baseVersion: existing.baseVersion,
                version: existing.version + 1
            )
        }
        try reloadWorkspace()
    }

    func deleteFolder(clientId: String) throws {
        guard let existing = folders.first(where: { $0.clientId == clientId }) else { return }
        let ts = TimeStamp.now()
        let payload = FolderPayload(name: existing.name, sortOrder: existing.sortOrder, isExpanded: existing.isExpanded)
        try db.transaction {
            try db.run(
                "UPDATE channels SET folder_client_id = NULL, updated_at = ?, version = version + 1 WHERE folder_client_id = ?",
                binds: [.text(ts), .text(clientId)]
            )
            try db.run(
                "UPDATE folders SET is_archived = 1, updated_at = ?, version = version + 1 WHERE client_id = ?",
                binds: [.text(ts), .text(clientId)]
            )
            try enqueueLocked(
                entityType: "folder",
                clientId: clientId,
                op: "delete",
                payloadJSON: try payload.json(),
                baseVersion: existing.baseVersion,
                version: existing.version + 1
            )
        }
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
        let summaryValue = notes?.isEmpty == false ? notes : nil
        let ts = TimeStamp.now()
        let payload = ChannelPayload(
            name: trimmed,
            summary: summaryValue,
            tint: tint.rawValue,
            symbol: symbol.rawValue,
            folderClientId: folderClientId,
            isInbox: false,
            sortOrder: sort
        )
        try db.transaction {
            try db.run(
                """
                INSERT INTO channels (
                    client_id, name, summary, tint, symbol, folder_client_id, is_inbox, sort_order,
                    created_at, updated_at, version, base_version, is_archived
                ) VALUES (?, ?, ?, ?, ?, ?, 0, ?, ?, ?, 1, 0, 0)
                """,
                binds: [
                    .text(clientId),
                    .text(trimmed),
                    .opt(summaryValue),
                    .text(tint.rawValue),
                    .text(symbol.rawValue),
                    .opt(folderClientId),
                    .int(sort),
                    .text(ts),
                    .text(ts),
                ]
            )
            try enqueueLocked(
                entityType: "channel",
                clientId: clientId,
                op: "create",
                payloadJSON: try payload.json(),
                baseVersion: 0,
                version: 1
            )
        }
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
        let summaryValue = notes?.isEmpty == false ? notes : nil
        let ts = TimeStamp.now()
        let payload = ChannelPayload(
            name: trimmed,
            summary: summaryValue,
            tint: tint.rawValue,
            symbol: symbol.rawValue,
            folderClientId: folderClientId,
            isInbox: false,
            sortOrder: existing.sortOrder
        )
        try db.transaction {
            try db.run(
                """
                UPDATE channels
                SET name = ?, summary = ?, tint = ?, symbol = ?, folder_client_id = ?,
                    updated_at = ?, version = version + 1
                WHERE client_id = ?
                """,
                binds: [
                    .text(trimmed),
                    .opt(summaryValue),
                    .text(tint.rawValue),
                    .text(symbol.rawValue),
                    .opt(folderClientId),
                    .text(ts),
                    .text(clientId),
                ]
            )
            try enqueueLocked(
                entityType: "channel",
                clientId: clientId,
                op: "update",
                payloadJSON: try payload.json(),
                baseVersion: existing.baseVersion,
                version: existing.version + 1
            )
        }
        try reloadWorkspace()
        return channels.first { $0.clientId == clientId }!
    }

    func deleteChannel(clientId: String) throws {
        guard let existing = channel(clientId: clientId) else { return }
        if existing.isInbox {
            throw StoreError.cannotDeleteInbox
        }
        let ts = TimeStamp.now()
        let payload = ChannelPayload(
            name: existing.name,
            summary: existing.summary,
            tint: existing.tint.rawValue,
            symbol: existing.symbol.rawValue,
            folderClientId: existing.folderClientId,
            isInbox: false,
            sortOrder: existing.sortOrder
        )
        try db.transaction {
            try db.run(
                "DELETE FROM channel_messages WHERE channel_client_id = ?",
                binds: [.text(clientId)]
            )
            try db.run(
                "UPDATE channels SET is_archived = 1, updated_at = ?, version = version + 1 WHERE client_id = ?",
                binds: [.text(ts), .text(clientId)]
            )
            try enqueueLocked(
                entityType: "channel",
                clientId: clientId,
                op: "delete",
                payloadJSON: try payload.json(),
                baseVersion: existing.baseVersion,
                version: existing.version + 1
            )
        }
        try reloadWorkspace()
        try reloadChannelMessages()
    }

    func applyPulledFolder(_ record: SyncRecord) throws {
        guard record.entityType == "folder", record.clientId != InboxChannel.clientId else { return }
        if record.isArchived {
            try db.run("DELETE FROM folders WHERE client_id = ?", binds: [.text(record.clientId)])
            try reload()
            return
        }
        let payload = try FolderPayload.decode(record.payloadJSON)
        let ts = record.updatedAt
        let exists = try db.query(
            "SELECT client_id FROM folders WHERE client_id = ?",
            binds: [.text(record.clientId)]
        )
        if exists.isEmpty {
            try db.run(
                """
                INSERT INTO folders (
                    client_id, name, sort_order, is_expanded, created_at, updated_at, version, base_version, is_archived
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0)
                """,
                binds: [
                    .text(record.clientId),
                    .text(payload.name),
                    .int(payload.sortOrder),
                    .bool(payload.isExpanded),
                    .text(ts),
                    .text(ts),
                    .int(record.version),
                    .int(record.version),
                ]
            )
        } else {
            try db.run(
                """
                UPDATE folders SET name = ?, sort_order = ?, is_expanded = ?, updated_at = ?,
                    version = ?, base_version = ?, is_archived = 0
                WHERE client_id = ?
                """,
                binds: [
                    .text(payload.name),
                    .int(payload.sortOrder),
                    .bool(payload.isExpanded),
                    .text(ts),
                    .int(record.version),
                    .int(record.version),
                    .text(record.clientId),
                ]
            )
        }
        try reload()
    }

    func applyPulledChannel(_ record: SyncRecord) throws {
        guard record.entityType == "channel" else { return }
        if record.clientId == InboxChannel.clientId { return }
        let payload = (try? ChannelPayload.decode(record.payloadJSON))
            ?? ChannelPayload(
                name: record.clientId,
                summary: nil,
                tint: "green",
                symbol: "check",
                folderClientId: nil,
                isInbox: false,
                sortOrder: 0
            )
        if payload.isInbox { return }
        if record.isArchived {
            try db.run("DELETE FROM channel_messages WHERE channel_client_id = ?", binds: [.text(record.clientId)])
            try db.run("DELETE FROM channels WHERE client_id = ?", binds: [.text(record.clientId)])
            try reload()
            return
        }
        let ts = record.updatedAt
        let exists = try db.query(
            "SELECT client_id FROM channels WHERE client_id = ?",
            binds: [.text(record.clientId)]
        )
        if exists.isEmpty {
            try db.run(
                """
                INSERT INTO channels (
                    client_id, name, summary, tint, symbol, folder_client_id, is_inbox, sort_order,
                    created_at, updated_at, version, base_version, is_archived
                ) VALUES (?, ?, ?, ?, ?, ?, 0, ?, ?, ?, ?, ?, 0)
                """,
                binds: [
                    .text(record.clientId),
                    .text(payload.name),
                    .opt(payload.summary),
                    .text(payload.tint),
                    .text(payload.symbol),
                    .opt(payload.folderClientId),
                    .int(payload.sortOrder),
                    .text(ts),
                    .text(ts),
                    .int(record.version),
                    .int(record.version),
                ]
            )
        } else {
            try db.run(
                """
                UPDATE channels SET name = ?, summary = ?, tint = ?, symbol = ?, folder_client_id = ?,
                    sort_order = ?, updated_at = ?, version = ?, base_version = ?, is_archived = 0
                WHERE client_id = ?
                """,
                binds: [
                    .text(payload.name),
                    .opt(payload.summary),
                    .text(payload.tint),
                    .text(payload.symbol),
                    .opt(payload.folderClientId),
                    .int(payload.sortOrder),
                    .text(ts),
                    .int(record.version),
                    .int(record.version),
                    .text(record.clientId),
                ]
            )
        }
        try reload()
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
