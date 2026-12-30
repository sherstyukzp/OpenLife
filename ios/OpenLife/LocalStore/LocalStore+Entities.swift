import Foundation

extension LocalStore {
    func chatCatalog() -> ChatCatalog {
        var items: [ChatNamedItem] = tasks.map { task in
            ChatNamedItem(
                entity: .task,
                clientId: task.clientId,
                name: task.title,
                extra: ["completed": task.completedAt == nil ? "false" : "true"]
            )
        }
        items.append(contentsOf: lifeEntities.filter { !$0.isArchived }.map { row in
            ChatNamedItem(
                entity: row.entity,
                clientId: row.clientId,
                name: row.name,
                extra: payloadMap(row.payloadJSON)
            )
        })
        items.append(contentsOf: folders.map { folder in
            ChatNamedItem(entity: .folder, clientId: folder.clientId, name: folder.name, extra: [:])
        })
        items.append(contentsOf: channels.filter { !$0.isInbox }.map { channel in
            ChatNamedItem(entity: .channel, clientId: channel.clientId, name: channel.name, extra: [:])
        })
        return ChatCatalog(items: items)
    }

    func apply(_ action: ChatAction) throws {
        switch action.verb {
        case .list:
            return
        case .create:
            try createFromChat(action)
        case .update:
            try updateFromChat(action)
        case .delete:
            try deleteFromChat(action)
        case .complete:
            try completeFromChat(action)
        }
    }

    func applyPulledLifeEntity(_ record: SyncRecord) throws {
        guard let kind = ChatEntityKind.fromSyncType(record.entityType) else { return }
        if record.isArchived {
            try db.run("DELETE FROM life_entities WHERE client_id = ?", binds: [.text(record.clientId)])
            try reload()
            return
        }
        let name = payloadName(record.payloadJSON, fallback: record.clientId)
        let exists = try db.query(
            "SELECT client_id FROM life_entities WHERE client_id = ?",
            binds: [.text(record.clientId)]
        )
        if exists.isEmpty {
            try db.run(
                """
                INSERT INTO life_entities (
                    client_id, entity_type, name, payload, is_archived, created_at, updated_at, version, base_version
                ) VALUES (?, ?, ?, ?, 0, ?, ?, ?, ?)
                """,
                binds: [
                    .text(record.clientId),
                    .text(kind.rawValue),
                    .text(name),
                    .text(record.payloadJSON),
                    .text(record.updatedAt),
                    .text(record.updatedAt),
                    .int(record.version),
                    .int(record.version),
                ]
            )
        } else {
            try db.run(
                """
                UPDATE life_entities SET name = ?, payload = ?, updated_at = ?, version = ?, base_version = ?, is_archived = 0
                WHERE client_id = ?
                """,
                binds: [
                    .text(name),
                    .text(record.payloadJSON),
                    .text(record.updatedAt),
                    .int(record.version),
                    .int(record.version),
                    .text(record.clientId),
                ]
            )
        }
        try reload()
    }

    func reloadLifeEntities() throws {
        let pending = try pendingClientIds()
        let conflicted = try conflictedClientIds()
        let rows = try db.query(
            """
            SELECT client_id, entity_type, name, payload, is_archived, created_at, updated_at, version, base_version
            FROM life_entities
            WHERE is_archived = 0
            ORDER BY created_at
            """
        )
        replaceLifeEntities(rows.compactMap { row in
            guard let kind = ChatEntityKind(rawValue: row.required("entity_type")) else { return nil }
            let clientId = row.required("client_id")
            let status: MutationSyncStatus
            if conflicted.contains(clientId) {
                status = .conflicted
            } else if pending.contains(clientId) {
                status = .pending
            } else {
                status = .synced
            }
            return LocalLifeEntity(
                clientId: clientId,
                entity: kind,
                name: row.required("name"),
                payloadJSON: row.required("payload"),
                isArchived: row.bool("is_archived"),
                createdAt: row.required("created_at"),
                updatedAt: row.required("updated_at"),
                version: row.int("version"),
                baseVersion: row.int("base_version"),
                syncStatus: status
            )
        })
    }

    private func createFromChat(_ action: ChatAction) throws {
        let name = action.name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !name.isEmpty else { throw StoreError.emptyTitle }
        switch action.entity {
        case .task:
            let projectId = try resolveProjectId(from: action.fields)
            _ = try createTask(title: name, isInbox: projectId == nil, projectClientId: projectId)
        case .project:
            if exactNamed(name, in: chatCatalog().of(.project)) == nil {
                _ = try insertLife(.project, name: name, fields: action.fields)
            }
        case .goal, .habit, .note, .book:
            _ = try insertLife(action.entity, name: name, fields: action.fields)
        case .budget:
            let bookId = try ensureDefaultBook()
            var fields = action.fields
            fields["budget_book_id"] = bookId
            if fields["category_id"] == nil {
                fields["category_id"] = try ensureDefaultCategory(bookId: bookId)
            }
            _ = try insertLife(.budget, name: name, fields: fields)
        case .account:
            let bookId = try ensureDefaultBook()
            var fields = action.fields
            fields["budget_book_id"] = bookId
            if fields["type"] == nil { fields["type"] = "cash" }
            _ = try insertLife(.account, name: name, fields: fields)
        case .category:
            let bookId = try ensureDefaultBook()
            var fields = action.fields
            fields["budget_book_id"] = bookId
            if fields["kind"] == nil { fields["kind"] = "expense" }
            _ = try insertLife(.category, name: name, fields: fields)
        case .transaction:
            try createTransaction(name: name, fields: action.fields)
        case .folder:
            _ = try createFolder(name: name)
        case .channel:
            let parentId = folderId(from: action.fields["query"] ?? action.fields["folder"])
            _ = try createChannel(name: name, folderClientId: parentId)
        }
    }

    private func updateFromChat(_ action: ChatAction) throws {
        let query = action.fields["query"] ?? action.name
        let newName = action.name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !newName.isEmpty else { throw StoreError.emptyTitle }
        switch action.entity {
        case .task:
            guard let match = ChatIntent.match(query, in: chatCatalog().of(.task), preferOpen: false) else { return }
            try updateTaskTitle(clientId: match.clientId, title: newName)
        case .folder:
            guard let match = ChatIntent.match(query, in: chatCatalog().of(.folder), preferOpen: false) else { return }
            try renameFolder(clientId: match.clientId, name: newName)
        case .channel:
            guard let match = ChatIntent.match(query, in: chatCatalog().of(.channel), preferOpen: false) else { return }
            guard let existing = channel(clientId: match.clientId) else { return }
            _ = try updateChannel(
                clientId: existing.clientId,
                name: newName,
                summary: existing.summary,
                folderClientId: existing.folderClientId,
                tint: existing.tint,
                symbol: existing.symbol
            )
        default:
            guard let match = ChatIntent.match(query, in: chatCatalog().of(action.entity), preferOpen: false) else { return }
            try updateLifeName(clientId: match.clientId, name: newName)
        }
    }

    private func deleteFromChat(_ action: ChatAction) throws {
        switch action.entity {
        case .task:
            if let match = ChatIntent.match(action.name, in: chatCatalog().of(.task), preferOpen: false) {
                try deleteTask(clientId: match.clientId)
            }
        case .folder:
            if let match = ChatIntent.match(action.name, in: chatCatalog().of(.folder), preferOpen: false) {
                try deleteFolder(clientId: match.clientId)
            }
        case .channel:
            if let match = ChatIntent.match(action.name, in: chatCatalog().of(.channel), preferOpen: false) {
                try deleteChannel(clientId: match.clientId)
            }
        default:
            if let match = ChatIntent.match(action.name, in: chatCatalog().of(action.entity), preferOpen: false) {
                try deleteLife(clientId: match.clientId)
            }
        }
    }

    private func completeFromChat(_ action: ChatAction) throws {
        switch action.entity {
        case .task:
            if let match = ChatIntent.match(action.name, in: chatCatalog().of(.task), preferOpen: true) {
                try completeTask(clientId: match.clientId)
            }
        case .habit:
            if let match = ChatIntent.match(action.name, in: chatCatalog().of(.habit), preferOpen: false) {
                try logHabit(clientId: match.clientId)
            }
        default:
            break
        }
    }

    private func resolveProjectId(from fields: [String: String]) throws -> String? {
        if let id = fields["project_client_id"]?.trimmingCharacters(in: .whitespacesAndNewlines), !id.isEmpty {
            return id
        }
        let raw = fields["project"] ?? fields["project_name"]
        guard let name = raw?.trimmingCharacters(in: .whitespacesAndNewlines), !name.isEmpty else {
            return nil
        }
        if let match = exactNamed(name, in: chatCatalog().of(.project))
            ?? ChatIntent.match(name, in: chatCatalog().of(.project), preferOpen: false)
        {
            return match.clientId
        }
        return try insertLife(.project, name: name, fields: [:])
    }

    private func exactNamed(_ name: String, in items: [ChatNamedItem]) -> ChatNamedItem? {
        let needle = name.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard !needle.isEmpty else { return nil }
        return items.first { $0.name.lowercased() == needle }
    }

    @discardableResult
    private func insertLife(_ kind: ChatEntityKind, name: String, fields: [String: String]) throws -> String {
        let clientId = UUID().uuidString.lowercased()
        let ts = TimeStamp.now()
        let payloadJSON = try lifePayload(kind: kind, name: name, fields: fields, clientId: clientId)
        try db.transaction {
            try db.run(
                """
                INSERT INTO life_entities (
                    client_id, entity_type, name, payload, is_archived, created_at, updated_at, version, base_version
                ) VALUES (?, ?, ?, ?, 0, ?, ?, 1, 0)
                """,
                binds: [
                    .text(clientId),
                    .text(kind.rawValue),
                    .text(name),
                    .text(payloadJSON),
                    .text(ts),
                    .text(ts),
                ]
            )
            try enqueueLocked(
                entityType: kind.syncType,
                clientId: clientId,
                op: "create",
                payloadJSON: payloadJSON,
                baseVersion: 0,
                version: 1
            )
        }
        try reload()
        return clientId
    }

    private func updateLifeName(clientId: String, name: String) throws {
        guard let existing = lifeEntities.first(where: { $0.clientId == clientId }) else { return }
        let ts = TimeStamp.now()
        var map = payloadMap(existing.payloadJSON)
        if existing.entity == .note {
            map["title"] = name
        } else {
            map["name"] = name
        }
        let payloadJSON = jsonObject(map)
        try db.transaction {
            try db.run(
                "UPDATE life_entities SET name = ?, payload = ?, updated_at = ?, version = version + 1 WHERE client_id = ?",
                binds: [.text(name), .text(payloadJSON), .text(ts), .text(clientId)]
            )
            try enqueueLocked(
                entityType: existing.entity.syncType,
                clientId: clientId,
                op: "update",
                payloadJSON: payloadJSON,
                baseVersion: existing.baseVersion,
                version: existing.version + 1
            )
        }
        try reload()
    }

    private func deleteLife(clientId: String) throws {
        guard let existing = lifeEntities.first(where: { $0.clientId == clientId }) else { return }
        try db.transaction {
            try db.run("DELETE FROM life_entities WHERE client_id = ?", binds: [.text(clientId)])
            try enqueueLocked(
                entityType: existing.entity.syncType,
                clientId: clientId,
                op: "delete",
                payloadJSON: existing.payloadJSON,
                baseVersion: existing.baseVersion,
                version: existing.version + 1
            )
        }
        try reload()
    }

    private func updateTaskTitle(clientId: String, title: String) throws {
        guard let existing = tasks.first(where: { $0.clientId == clientId }) else { return }
        let ts = TimeStamp.now()
        var payload = TaskPayload(from: existing)
        payload.title = title
        try db.transaction {
            try db.run(
                "UPDATE tasks SET title = ?, updated_at = ?, version = version + 1 WHERE client_id = ?",
                binds: [.text(title), .text(ts), .text(clientId)]
            )
            try enqueueLocked(
                entityType: "task",
                clientId: clientId,
                op: "update",
                payloadJSON: try payload.json(),
                baseVersion: existing.baseVersion,
                version: existing.version + 1
            )
        }
        try reload()
    }

    private func logHabit(clientId: String) throws {
        guard let existing = lifeEntities.first(where: { $0.clientId == clientId && $0.entity == .habit }) else {
            return
        }
        var map = payloadMap(existing.payloadJSON)
        map["last_logged"] = String(TimeStamp.now().prefix(10))
        let payloadJSON = jsonObject(map)
        let ts = TimeStamp.now()
        try db.transaction {
            try db.run(
                "UPDATE life_entities SET payload = ?, updated_at = ?, version = version + 1 WHERE client_id = ?",
                binds: [.text(payloadJSON), .text(ts), .text(clientId)]
            )
            try enqueueLocked(
                entityType: ChatEntityKind.habit.syncType,
                clientId: clientId,
                op: "update",
                payloadJSON: payloadJSON,
                baseVersion: existing.baseVersion,
                version: existing.version + 1
            )
        }
        try reload()
    }

    private func createTransaction(name: String, fields: [String: String]) throws {
        let bookId = try ensureDefaultBook()
        let accountId = try ensureDefaultAccount(bookId: bookId)
        var merged = fields
        merged["budget_book_id"] = bookId
        merged["account_id"] = accountId
        if merged["type"] == nil { merged["type"] = "expense" }
        if merged["amount"] == nil, merged["amount_minor"] == nil {
            merged["amount_minor"] = "0"
        }
        _ = try insertLife(.transaction, name: name, fields: merged)
    }

    @discardableResult
    private func ensureDefaultBook() throws -> String {
        if let book = lifeEntities.first(where: { $0.entity == .book }) {
            return book.clientId
        }
        return try insertLife(.book, name: "Особиста", fields: ["is_default": "true"])
    }

    @discardableResult
    private func ensureDefaultAccount(bookId: String) throws -> String {
        if let account = lifeEntities.first(where: { $0.entity == .account }) {
            return account.clientId
        }
        return try insertLife(
            .account,
            name: "Готівка",
            fields: ["budget_book_id": bookId, "type": "cash", "currency": "UAH"]
        )
    }

    @discardableResult
    private func ensureDefaultCategory(bookId: String) throws -> String {
        if let category = lifeEntities.first(where: { $0.entity == .category }) {
            return category.clientId
        }
        return try insertLife(
            .category,
            name: "Загальні",
            fields: ["budget_book_id": bookId, "kind": "expense"]
        )
    }

    private func lifePayload(kind: ChatEntityKind, name: String, fields: [String: String], clientId: String) throws -> String {
        var map: [String: String] = ["client_id": clientId]
        switch kind {
        case .task:
            map["title"] = name
        case .note:
            map["title"] = name
            if let content = fields["content"] { map["content"] = content }
        case .transaction:
            map["note"] = name
            map["budget_book_id"] = fields["budget_book_id"] ?? ""
            map["account_id"] = fields["account_id"] ?? ""
            map["type"] = fields["type"] ?? "expense"
            if let minor = fields["amount_minor"] {
                map["amount_minor"] = minor
            } else if let major = fields["amount"], let value = Double(major.replacingOccurrences(of: ",", with: ".")) {
                map["amount_minor"] = String(Int64((value * 100).rounded()))
            } else {
                map["amount_minor"] = "0"
            }
            if let cat = fields["category_id"] { map["category_id"] = cat }
        case .account:
            map["name"] = name
            map["budget_book_id"] = fields["budget_book_id"] ?? ""
            map["type"] = fields["type"] ?? "cash"
            map["currency"] = fields["currency"] ?? "UAH"
        case .category:
            map["name"] = name
            map["budget_book_id"] = fields["budget_book_id"] ?? ""
            map["kind"] = fields["kind"] ?? "expense"
        case .budget:
            map["name"] = name
            map["budget_book_id"] = fields["budget_book_id"] ?? ""
            map["category_id"] = fields["category_id"] ?? ""
            map["amount_limit"] = fields["amount_limit"] ?? fields["amount"] ?? "0"
            map["period_type"] = fields["period_type"] ?? "monthly"
            map["start_date"] = fields["start_date"] ?? String(TimeStamp.now().prefix(10))
        case .book:
            map["name"] = name
            if fields["is_default"] == "true" { map["is_default"] = "true" }
        case .goal, .project, .habit:
            map["name"] = name
            if let notes = fields["notes"] { map["notes"] = notes }
        case .folder, .channel:
            map["name"] = name
        }
        for (key, value) in fields where map[key] == nil {
            map[key] = value
        }
        return jsonObject(map)
    }

    private func payloadMap(_ json: String) -> [String: String] {
        guard let data = json.data(using: .utf8),
              let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            return [:]
        }
        var out: [String: String] = [:]
        for (key, value) in obj {
            if let text = value as? String {
                out[key] = text
            } else if let num = value as? NSNumber {
                out[key] = num.stringValue
            } else if let flag = value as? Bool {
                out[key] = flag ? "true" : "false"
            }
        }
        return out
    }

    private func payloadName(_ json: String, fallback: String) -> String {
        let map = payloadMap(json)
        return map["name"] ?? map["title"] ?? map["note"] ?? fallback
    }

    private func jsonObject(_ map: [String: String]) -> String {
        var native: [String: Any] = [:]
        for (key, value) in map {
            if value == "true" { native[key] = true; continue }
            if value == "false" { native[key] = false; continue }
            if let intVal = Int64(value) { native[key] = intVal; continue }
            native[key] = value
        }
        guard let data = try? JSONSerialization.data(withJSONObject: native),
              let raw = String(data: data, encoding: .utf8) else {
            return "{}"
        }
        return raw
    }

    private func folderId(from query: String?) -> String? {
        let needle = query?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        guard !needle.isEmpty else { return nil }
        return ChatIntent.match(needle, in: chatCatalog().of(.folder), preferOpen: false)?.clientId
    }
}

extension ChatEntityKind {
    static func fromSyncType(_ raw: String) -> ChatEntityKind? {
        if raw == "budget_book" { return .book }
        guard let kind = ChatEntityKind(rawValue: raw) else { return nil }
        switch kind {
        case .folder, .channel, .task:
            return nil
        case .goal, .project, .habit, .note, .book, .account, .category, .transaction, .budget:
            return kind
        }
    }
}
