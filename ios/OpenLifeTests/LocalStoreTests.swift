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

    func testUpdateChannelRenamesAndMovesFolder() throws {
        let store = try LocalStore.inMemory()
        let work = try store.createFolder(name: "Робота")
        let home = try store.createFolder(name: "Особисте")
        let channel = try store.createChannel(
            name: "openlife",
            summary: "Домашній LAN",
            folderClientId: work.clientId,
            tint: .blue,
            symbol: .bolt
        )
        let updated = try store.updateChannel(
            clientId: channel.clientId,
            name: "openlife-ios",
            summary: "iOS клієнт",
            folderClientId: home.clientId,
            tint: .pink,
            symbol: .chat
        )
        XCTAssertEqual(updated.name, "openlife-ios")
        XCTAssertEqual(updated.summary, "iOS клієнт")
        XCTAssertEqual(updated.folderClientId, home.clientId)
        XCTAssertEqual(updated.tint, .pink)
        XCTAssertEqual(updated.symbol, .chat)
        XCTAssertTrue(store.channels(in: work.clientId).isEmpty)
        XCTAssertEqual(store.channels(in: home.clientId).map(\.name), ["openlife-ios"])
    }

    func testDeleteChannelRemovesIt() throws {
        let store = try LocalStore.inMemory()
        let folder = try store.createFolder(name: "Робота")
        let channel = try store.createChannel(
            name: "тимчасовий",
            folderClientId: folder.clientId
        )
        try store.deleteChannel(clientId: channel.clientId)
        XCTAssertTrue(store.channels(in: folder.clientId).isEmpty)
        XCTAssertNil(store.channel(clientId: channel.clientId))
    }

    func testInboxCannotBeEditedOrDeleted() throws {
        let store = try LocalStore.inMemory()
        let inboxId = store.inbox!.clientId
        XCTAssertThrowsError(try store.deleteChannel(clientId: inboxId)) { error in
            XCTAssertEqual(error as? StoreError, .cannotDeleteInbox)
        }
        XCTAssertThrowsError(
            try store.updateChannel(
                clientId: inboxId,
                name: "Inbox",
                folderClientId: nil,
                tint: .green,
                symbol: .check
            )
        ) { error in
            XCTAssertEqual(error as? StoreError, .cannotEditInbox)
        }
        XCTAssertEqual(store.inbox?.name, "Усе")
    }

    func testMessagesBelongToTheChannelTheyWereWrittenIn() throws {
        let store = try LocalStore.inMemory()
        try store.seedDemoWorkspace()
        let inbox = store.inbox!.clientId
        let channel = store.channels.first { !$0.isInbox }!.clientId
        _ = try store.appendMessage(channelClientId: inbox, role: .user, content: "у все")
        _ = try store.appendMessage(channelClientId: inbox, role: .assistant, content: "ок")
        _ = try store.appendMessage(channelClientId: channel, role: .user, content: "у каналі")
        XCTAssertEqual(try store.messages(in: inbox).map(\.content), ["у все", "ок"])
        XCTAssertEqual(try store.messages(in: channel).map(\.content), ["у каналі"])
        try store.deleteChannel(clientId: channel)
        XCTAssertTrue(try store.messages(in: channel).isEmpty)
    }

    func testChatStubCreatesPendingTask() throws {
        let store = try LocalStore.inMemory()
        let inbox = store.inbox!.clientId
        _ = try store.appendMessage(channelClientId: inbox, role: .user, content: "Купити молоко")
        let result = ChatIntent.stub(userText: "Купити молоко", tasks: [])
        if case .createTask(let title) = result.actions.first {
            _ = try store.createTask(title: title)
        } else {
            XCTFail("expected create_task")
        }
        _ = try store.appendMessage(channelClientId: inbox, role: .assistant, content: result.reply)
        XCTAssertEqual(store.tasks.first?.title, "Купити молоко")
        XCTAssertEqual(store.tasks.first?.syncStatus, .pending)
        XCTAssertEqual(try store.messages(in: inbox).map(\.role), [.user, .assistant])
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

final class ChatIntentTests: XCTestCase {
    func testBuyMilkCreatesTaskViaStub() {
        let result = ChatIntent.stub(userText: "Купити молоко", tasks: [])
        XCTAssertEqual(result.actions, [.createTask("Купити молоко")])
        XCTAssertTrue(result.usedStub)
        XCTAssertTrue(result.reply.contains("Створив задачу «Купити молоко»"))
        XCTAssertTrue(result.reply.contains("сервер OpenLife інференс не запускає"))
    }

    func testTaskPrefixCreatesTask() {
        XCTAssertEqual(ChatIntent.parse("задача: Помити авто"), .createTask("Помити авто"))
    }

    func testOnDeviceEngineUsesStubAndCreatesNoNetwork() async {
        let engine = ChatEngine()
        let result = await engine.complete(
            userText: "Купити молоко",
            history: [],
            tasks: [],
            llm: LLMRuntimeSnapshot(
                mode: .onDevice,
                ownKind: .openrouter,
                baseURL: "",
                model: "",
                hasKey: false,
                localKey: nil
            ),
            host: nil,
            token: nil
        )
        XCTAssertTrue(result.usedStub)
        XCTAssertEqual(result.actions, [.createTask("Купити молоко")])
    }

    func testListAndComplete() {
        let tasks = [
            ChatTaskRef(clientId: "1", title: "Купити молоко", completed: false),
            ChatTaskRef(clientId: "2", title: "Пошта", completed: true),
        ]
        XCTAssertEqual(ChatIntent.parse("задачі"), .listTasks)
        let done = ChatIntent.stub(userText: "заверши задачу молоко", tasks: tasks)
        XCTAssertEqual(done.actions, [.completeTask("молоко")])
        XCTAssertTrue(done.reply.contains("Купити молоко"))
    }
}

final class ModelStoreTests: XCTestCase {
    func testJobsDownloadsLatestWhenMissingLocally() {
        let remote = [
            ModelRelease(
                kind: "command",
                version: "old",
                format: 7,
                level: 1,
                role: nil,
                latest: false,
                files: [ModelFile(name: "nlu.int8.onnx", bytes: 3, sha256: "aaa", path: "/v1/models/command/old/nlu.int8.onnx")]
            ),
            ModelRelease(
                kind: "command",
                version: "light_2026.12.29",
                format: 7,
                level: 1,
                role: nil,
                latest: true,
                files: [ModelFile(name: "nlu.int8.onnx", bytes: 4, sha256: "bbb", path: "/v1/models/command/light_2026.12.29/nlu.int8.onnx")]
            ),
        ]
        let jobs = ModelStore.jobs(remote: remote, installed: [])
        XCTAssertEqual(jobs.map(\.version), ["light_2026.12.29"])
    }

    func testJobsSkipsMatchingChecksum() {
        let file = ModelFile(name: "nlu.int8.onnx", bytes: 4, sha256: "bbb", path: "/x")
        let remote = [
            ModelRelease(kind: "command", version: "v1", format: nil, level: nil, role: nil, latest: true, files: [file]),
        ]
        let installed = [
            ModelStore.InstalledModel(kind: "command", version: "v1", files: ["nlu.int8.onnx": "bbb"]),
        ]
        XCTAssertTrue(ModelStore.jobs(remote: remote, installed: installed).isEmpty)
    }

    func testJobsRedownloadsWhenHashDiffers() {
        let file = ModelFile(name: "nlu.int8.onnx", bytes: 4, sha256: "new", path: "/x")
        let remote = [
            ModelRelease(kind: "command", version: "v1", format: nil, level: nil, role: nil, latest: true, files: [file]),
        ]
        let installed = [
            ModelStore.InstalledModel(kind: "command", version: "v1", files: ["nlu.int8.onnx": "old"]),
        ]
        XCTAssertEqual(ModelStore.jobs(remote: remote, installed: installed).map(\.version), ["v1"])
    }
}

final class RegisterRequestTests: XCTestCase {
    func testRegisterBodyHasNameEmailPasswordAndOmitsInviteCode() throws {
        let body = RegisterRequest(
            email: "user@home.local",
            password: "secret1",
            displayName: "Ярослав"
        )
        let json = try JSONSerialization.jsonObject(with: JSONEncoder().encode(body)) as! [String: Any]
        XCTAssertNil(json["invite_code"])
        XCTAssertEqual(json["email"] as? String, "user@home.local")
        XCTAssertEqual(json["display_name"] as? String, "Ярослав")
        XCTAssertEqual(json["password"] as? String, "secret1")
    }
}

