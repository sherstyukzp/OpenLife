import XCTest
@testable import OpenLife

@MainActor
final class LocalStoreTests: XCTestCase {
    func testCreateTaskAppearsInLocalListWithoutNetwork() throws {
        let store = try LocalStore.inMemory()
        let task = try store.createTask(title: "Купити молоко")

        XCTAssertEqual(store.tasks.count, 1)
        XCTAssertEqual(store.tasks[0].title, "Купити молоко")
        XCTAssertEqual(store.tasks[0].clientId, task.clientId)
        XCTAssertEqual(store.tasks[0].syncStatus, .pending)
        XCTAssertEqual(store.tasks[0].version, 1)
        XCTAssertEqual(store.tasks[0].baseVersion, 0)

        let pending = try store.pendingMutations()
        XCTAssertEqual(pending.count, 1)
        XCTAssertEqual(pending[0].entityType, "task")
        XCTAssertEqual(pending[0].clientId, task.clientId)
        XCTAssertEqual(pending[0].baseVersion, 0)
    }

    func testEmptyTitleIsRejected() throws {
        let store = try LocalStore.inMemory()
        XCTAssertThrowsError(try store.createTask(title: "   "))
        XCTAssertTrue(store.tasks.isEmpty)
    }

    func testInboxChannelExistsWithoutNetwork() throws {
        let store = try LocalStore.inMemory()
        XCTAssertEqual(store.inbox?.name, "Усе")
        XCTAssertEqual(store.inbox?.clientId, InboxChannel.clientId)
        XCTAssertTrue(store.inbox?.isInbox == true)
    }

    func testSeededWorkspaceHasFolderOfChannels() throws {
        let store = try LocalStore.inMemory()
        try store.seedDemoWorkspace()

        XCTAssertEqual(store.inbox?.name, "Усе")
        let projects = store.folders.first { $0.name == "Проєкти" }
        XCTAssertNotNil(projects)
        XCTAssertTrue(projects?.isExpanded == true)
        let names = store.channels(in: projects!.clientId).map(\.name)
        XCTAssertTrue(names.contains("tacticmap-ua"))
        XCTAssertTrue(names.contains("english"))
        XCTAssertGreaterThanOrEqual(names.count, 2)

        let life = store.folders.first { $0.name == "Сфери життя" }
        XCTAssertEqual(life?.isExpanded, false)
        XCTAssertEqual(store.channels(in: life!.clientId).count, 1)
    }

    func testCreateChannelInNewFolder() throws {
        let store = try LocalStore.inMemory()
        let folder = try store.createFolder(name: "Робота")
        let channel = try store.createChannel(
            name: "openlife",
            summary: "Домашній LAN",
            folderClientId: folder.clientId,
            tint: .blue,
            symbol: .bolt
        )
        XCTAssertEqual(channel.name, "openlife")
        XCTAssertEqual(store.channels(in: folder.clientId).map(\.name), ["openlife"])
    }

    func testAcceptedMutationClearsPendingBadge() throws {
        let store = try LocalStore.inMemory()
        _ = try store.createTask(title: "Inbox")
        let mutationId = try store.pendingMutations()[0].mutationId
        try store.markMutation(mutationId: mutationId, status: .synced, serverVersion: 4)
        XCTAssertEqual(store.tasks[0].syncStatus, .synced)
        XCTAssertEqual(store.tasks[0].baseVersion, 4)
        XCTAssertTrue(try store.pendingMutations().isEmpty)
    }
}

@MainActor
final class LLMPickerTests: XCTestCase {
    func testDefaultModeIsOnDevice() {
        let defaults = UserDefaults(suiteName: "openlife.tests.\(UUID().uuidString)")!
        let store = LLMSettingsStore(defaults: defaults)
        XCTAssertEqual(store.mode, .onDevice)
    }

    func testLanDoesNotFallbackWhenHostIsDown() {
        let result = InferenceMode.lanSidecar.resolve(hostReachable: false, hasOwnKey: true)
        guard case .failure(let error) = result else {
            return XCTFail("LAN must fail closed")
        }
        XCTAssertEqual(error, .lanUnavailable)
    }

    func testOwnProviderDoesNotFallbackWithoutKey() {
        let result = InferenceMode.ownProvider.resolve(hostReachable: true, hasOwnKey: false)
        guard case .failure(let error) = result else {
            return XCTFail("own provider must fail closed")
        }
        XCTAssertEqual(error, .ownProviderMissingKey)
    }

    func testOnDeviceWorksWithoutHost() {
        let result = InferenceMode.onDevice.resolve(hostReachable: false, hasOwnKey: false)
        guard case .success(let mode) = result else {
            return XCTFail("on-device must work offline")
        }
        XCTAssertEqual(mode, .onDevice)
    }

    func testMcpIsNotAnInferenceMode() {
        XCTAssertEqual(InferenceMode.allCases.map(\.rawValue), ["onDevice", "lanSidecar", "ownProvider"])
    }
}

