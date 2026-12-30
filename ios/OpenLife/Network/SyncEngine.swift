import Foundation
import Observation

/// One sync engine for LAN and Tailscale. Push the local queue, then pull. Never blocks the UI.
@MainActor
@Observable
final class SyncEngine {
    private let client = APIClient()
    private(set) var isSyncing = false
    private(set) var lastHost: String?
    private(set) var lastMessage: String?
    var hostReachable = false

    func probe(session: SessionStore) async {
        lastHost = await client.firstReachableHost(session.candidateURLs())
        hostReachable = lastHost != nil
    }

    func syncNow(store: LocalStore, session: SessionStore) async {
        guard !isSyncing else { return }
        isSyncing = true
        defer { isSyncing = false }
        await probe(session: session)
        guard let host = lastHost else {
            lastMessage = "Хост недоступний — черга лишається на пристрої"
            return
        }
        guard let token = session.accessToken else {
            lastMessage = "Спочатку увійдіть або завершіть pairing"
            return
        }
        do {
            try await pushQueue(store: store, session: session, host: host, token: token)
            try await pullChanges(store: store, host: host, token: token)
            lastMessage = "Синхронізовано з \(host)"
            await ModelStore.shared.pull(baseURL: host, token: token)
        } catch {
            lastMessage = error.localizedDescription
        }
    }

    private func pushQueue(store: LocalStore, session: SessionStore, host: String, token: String) async throws {
        let pending = try store.pendingMutations()
        guard !pending.isEmpty else { return }
        let batchId = UUID().uuidString.lowercased()
        let records: [PushRecordBody] = pending.map { item in
            PushRecordBody(
                entityType: item.entityType,
                clientId: item.clientId,
                updatedAt: item.createdAt,
                isArchived: item.op == "delete",
                version: item.version,
                baseVersion: item.baseVersion,
                deviceId: session.deviceId,
                mutationId: item.mutationId,
                payload: JSONValue.parse(item.payloadJSON)
            )
        }
        let body = PushRequestBody(deviceId: session.deviceId, mutationId: batchId, records: records)
        let response = try await client.push(baseURL: host, token: token, body: body)
        for (index, result) in response.results.enumerated() {
            let mutationId = pending[index].mutationId
            if result.status == "accepted" {
                try store.markMutation(mutationId: mutationId, status: .synced, serverVersion: result.serverVersion)
            } else {
                try store.markMutation(mutationId: mutationId, status: .conflicted, serverVersion: result.serverVersion)
            }
        }
        try store.setSyncCursor(response.syncVersion)
    }

    private func pullChanges(store: LocalStore, host: String, token: String) async throws {
        var since = try store.syncCursor()
        var guardLoop = 0
        while guardLoop < 20 {
            guardLoop += 1
            let page = try await client.pull(baseURL: host, token: token, since: since)
            for record in page.records {
                let payloadJSON = record.payload?.jsonString() ?? "{}"
                let syncRecord = SyncRecord(
                    entityType: record.entityType,
                    clientId: record.clientId,
                    updatedAt: record.updatedAt,
                    isArchived: record.isArchived ?? false,
                    version: record.version,
                    payloadJSON: payloadJSON
                )
                switch record.entityType {
                case "task":
                    try store.applyPulledTask(syncRecord)
                case "folder":
                    try store.applyPulledFolder(syncRecord)
                case "channel":
                    try store.applyPulledChannel(syncRecord)
                case "channel_message":
                    try store.applyPulledChannelMessage(syncRecord)
                case "goal", "project", "habit", "note", "budget_book", "account",
                     "category", "transaction", "budget":
                    try store.applyPulledLifeEntity(syncRecord)
                default:
                    break
                }
            }
            try store.setSyncCursor(page.syncVersion)
            since = page.syncVersion
            if page.hasMore != true { break }
        }
    }
}
