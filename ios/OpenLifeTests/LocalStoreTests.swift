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

    func testDeleteFolderUnfilesChannels() throws {
        let store = try LocalStore.inMemory()
        let folder = try store.createFolder(name: "Робота")
        let channel = try store.createChannel(name: "чат", folderClientId: folder.clientId)
        try store.deleteFolder(clientId: folder.clientId)
        XCTAssertTrue(store.folders.isEmpty)
        XCTAssertNil(store.channel(clientId: channel.clientId)?.folderClientId)
        XCTAssertTrue(store.unfiledChannels().contains { $0.clientId == channel.clientId })
        XCTAssertTrue(try store.pendingMutations().contains { $0.entityType == "folder" && $0.op == "delete" })
    }

    func testClearChannelHistoryRemovesMessagesAndEnqueuesDeletes() throws {
        let store = try LocalStore.inMemory()
        try store.seedDemoWorkspace()
        let channel = store.channels.first { $0.name == "tacticmap-ua" }!
        _ = try store.createMessage(channelClientId: channel.clientId, body: "привіт")
        _ = try store.createMessage(channelClientId: channel.clientId, body: "відповідь", role: .assistant)
        try store.deleteMessages(in: channel.clientId)
        XCTAssertTrue(store.messages(in: channel.clientId).isEmpty)
        let deletes = try store.pendingMutations().filter { $0.entityType == "channel_message" && $0.op == "delete" }
        XCTAssertEqual(deletes.count, 2)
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
        XCTAssertTrue(try store.pendingMutations().contains { $0.entityType == "channel" && $0.op == "delete" })
    }

    func testCreateFolderAndChannelEnqueueSync() throws {
        let store = try LocalStore.inMemory()
        let folder = try store.createFolder(name: "Робота")
        let channel = try store.createChannel(name: "chat", folderClientId: folder.clientId)
        let pending = try store.pendingMutations()
        XCTAssertTrue(pending.contains { $0.entityType == "folder" && $0.clientId == folder.clientId })
        XCTAssertTrue(pending.contains { $0.entityType == "channel" && $0.clientId == channel.clientId })
        XCTAssertFalse(pending.contains { $0.clientId == InboxChannel.clientId })
    }

    func testApplyPulledFolderAndChannelAppearInDrawer() throws {
        let store = try LocalStore.inMemory()
        try store.applyPulledFolder(
            SyncRecord(
                entityType: "folder",
                clientId: "f-work",
                updatedAt: TimeStamp.now(),
                isArchived: false,
                version: 3,
                payloadJSON: #"{"name":"Робота","sort_order":0,"is_expanded":true}"#
            )
        )
        try store.applyPulledChannel(
            SyncRecord(
                entityType: "channel",
                clientId: "c-chat",
                updatedAt: TimeStamp.now(),
                isArchived: false,
                version: 2,
                payloadJSON: #"{"name":"chat","tint":"green","symbol":"chat","folder_client_id":"f-work","is_inbox":false,"sort_order":0}"#
            )
        )
        XCTAssertEqual(store.folders.first { $0.clientId == "f-work" }?.name, "Робота")
        XCTAssertEqual(store.channels(in: "f-work").map(\.name), ["chat"])
        XCTAssertEqual(store.channel(clientId: "c-chat")?.symbol, .chat)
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

    func testMessageStaysOnItsChannelOnly() throws {
        let store = try LocalStore.inMemory()
        try store.seedDemoWorkspace()
        let channelA = store.channels.first { $0.name == "tacticmap-ua" }!
        let channelB = store.channels.first { $0.name == "english" }!
        let inboxId = store.inbox!.clientId

        _ = try store.createMessage(channelClientId: channelA.clientId, body: "only-in-A")
        _ = try store.createMessage(
            channelClientId: channelA.clientId,
            body: "reply-in-A",
            role: .assistant
        )

        XCTAssertEqual(store.messages(in: channelA.clientId).map(\.content), ["only-in-A", "reply-in-A"])
        XCTAssertEqual(store.messages(in: channelA.clientId).map(\.role), [.user, .assistant])
        XCTAssertTrue(store.messages(in: channelB.clientId).isEmpty)
        XCTAssertTrue(store.messages(in: inboxId).isEmpty)

        _ = try store.createMessage(channelClientId: inboxId, body: "only-in-use")
        XCTAssertEqual(store.messages(in: inboxId).map(\.content), ["only-in-use"])
        XCTAssertEqual(store.messages(in: channelA.clientId).map(\.content), ["only-in-A", "reply-in-A"])

        let pending = try store.pendingMutations().filter { $0.entityType == "channel_message" }
        XCTAssertEqual(pending.count, 3)
        let payload = try ChannelMessagePayload.decode(pending[0].payloadJSON)
        XCTAssertEqual(payload.body, "only-in-A")
        XCTAssertEqual(payload.channelClientId, channelA.clientId)
        XCTAssertEqual(payload.role, "user")

        try store.applyPulledChannelMessage(SyncRecord(
            entityType: "channel_message",
            clientId: "pulled-b",
            updatedAt: TimeStamp.now(),
            isArchived: false,
            version: 2,
            payloadJSON: try ChannelMessagePayload(body: "only-in-B", channelClientId: channelB.clientId).json()
        ))
        XCTAssertEqual(store.messages(in: channelB.clientId).map(\.content), ["only-in-B"])
        XCTAssertEqual(store.messages(in: channelA.clientId).map(\.content), ["only-in-A", "reply-in-A"])
        XCTAssertEqual(store.messages(in: inboxId).map(\.content), ["only-in-use"])
    }

    func testChatStubCreatesPendingTask() throws {
        let store = try LocalStore.inMemory()
        let inbox = store.inbox!.clientId
        _ = try store.appendMessage(channelClientId: inbox, role: .user, content: "Купити молоко")
        let result = ChatIntent.stub(userText: "Купити молоко", catalog: .empty)
        if let action = result.actions.first, action.entity == .task, action.verb == .create {
            try store.apply(action)
        } else {
            XCTFail("expected create_task")
        }
        _ = try store.appendMessage(channelClientId: inbox, role: .assistant, content: result.reply)
        XCTAssertEqual(store.tasks.first?.title, "Купити молоко")
        XCTAssertEqual(store.tasks.first?.syncStatus, .pending)
        XCTAssertEqual(store.messages(in: inbox).map(\.role), [.user, .assistant])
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

    func testDoesNotSeedOpenRouterProfile() {
        let defaults = UserDefaults(suiteName: "openlife.tests.\(UUID().uuidString)")!
        let store = LLMSettingsStore(defaults: defaults)
        XCTAssertTrue(store.profiles.isEmpty)
        XCTAssertNil(store.activeProfileId)
    }

    func testMcpIsNotAnInferenceMode() {
        XCTAssertEqual(InferenceMode.allCases.map(\.rawValue), ["onDevice", "lanSidecar", "ownProvider"])
    }
}

@MainActor
final class ChatIntentTests: XCTestCase {
    func testGoalAndTaskPhrases() {
        XCTAssertEqual(ChatIntent.parse("ціль: chat-goal-1")?.entity, .goal)
        XCTAssertEqual(ChatIntent.parse("ціль: chat-goal-1")?.verb, .create)
        XCTAssertEqual(ChatIntent.parse("ціль: chat-goal-1")?.name, "chat-goal-1")
        XCTAssertEqual(ChatIntent.parse("задача: chat-task-1")?.entity, .task)
        XCTAssertEqual(ChatIntent.parse("задача: chat-task-1")?.name, "chat-task-1")
        XCTAssertEqual(ChatIntent.parse("цілі")?.verb, .list)
        XCTAssertEqual(ChatIntent.parse("цілі")?.entity, .goal)
        XCTAssertEqual(ChatIntent.parse("створи проєкт Home")?.entity, .project)
        XCTAssertEqual(ChatIntent.parse("звичка: Біг")?.entity, .habit)
        XCTAssertEqual(ChatIntent.parse("нотатка: Ідея")?.entity, .note)
        XCTAssertEqual(ChatIntent.parse("книга: Особиста")?.entity, .book)
        XCTAssertEqual(ChatIntent.parse("рахунок: Картка")?.entity, .account)
        XCTAssertEqual(ChatIntent.parse("категорія: Їжа")?.entity, .category)
        XCTAssertEqual(ChatIntent.parse("бюджет: Грудень")?.entity, .budget)
        XCTAssertEqual(ChatIntent.parse("витрата 100 кава")?.entity, .transaction)
        XCTAssertEqual(ChatIntent.parse("видали ціль chat-goal-1")?.verb, .delete)
        XCTAssertEqual(ChatIntent.parse("онови ціль chat-goal-1 на chat-goal-2")?.verb, .update)
    }

    func testTwoLinesCreateGoalAndTask() {
        let actions = ChatIntent.parseAll("ціль: chat-goal-1\nзадача: chat-task-1")
        XCTAssertEqual(actions.count, 2)
        XCTAssertEqual(actions[0].entity, .goal)
        XCTAssertEqual(actions[0].name, "chat-goal-1")
        XCTAssertEqual(actions[1].entity, .task)
        XCTAssertEqual(actions[1].name, "chat-task-1")
    }

    func testOneSentenceCreatesProjectAndTask() {
        let text = "В проекті \"покупка авто\" створив задачу \"порахувати всі гроші.\""
        let actions = ChatIntent.parseAll(text)
        XCTAssertEqual(actions.count, 2)
        XCTAssertEqual(actions[0].entity, .project)
        XCTAssertEqual(actions[0].verb, .create)
        XCTAssertEqual(actions[0].name, "покупка авто")
        XCTAssertEqual(actions[1].entity, .task)
        XCTAssertEqual(actions[1].verb, .create)
        XCTAssertEqual(actions[1].name, "порахувати всі гроші")
        XCTAssertEqual(actions[1].fields["project"], "покупка авто")
    }

    func testConjunctionCreatesGoalAndTask() {
        let actions = ChatIntent.parseAll("створи ціль пробіжка і задачу купити молоко")
        XCTAssertEqual(actions.count, 2)
        XCTAssertEqual(actions[0].entity, .goal)
        XCTAssertEqual(actions[0].name, "пробіжка")
        XCTAssertEqual(actions[1].entity, .task)
        XCTAssertEqual(actions[1].name, "купити молоко")
    }

    func testChatCreatesGoalAndTaskPendingMutations() throws {
        let store = try LocalStore.inMemory()
        let inbox = store.inbox!.clientId
        _ = try store.appendMessage(channelClientId: inbox, role: .user, content: "ціль: chat-goal-1")
        let first = ChatIntent.stub(userText: "ціль: chat-goal-1", catalog: store.chatCatalog())
        for action in first.actions { try store.apply(action) }
        _ = try store.appendMessage(channelClientId: inbox, role: .user, content: "задача: chat-task-1")
        let second = ChatIntent.stub(userText: "задача: chat-task-1", catalog: store.chatCatalog())
        for action in second.actions { try store.apply(action) }
        XCTAssertEqual(store.lifeEntities.first { $0.entity == .goal }?.name, "chat-goal-1")
        XCTAssertEqual(store.tasks.first?.title, "chat-task-1")
        let types = try store.pendingMutations().map(\.entityType)
        XCTAssertTrue(types.contains("goal"))
        XCTAssertTrue(types.contains("task"))
    }

    func testChatCreatesProjectAndLinkedTaskFromOneSentence() throws {
        let store = try LocalStore.inMemory()
        let text = "В проекті \"покупка авто\" створив задачу \"порахувати всі гроші.\""
        let result = ChatIntent.stub(userText: text, catalog: store.chatCatalog())
        XCTAssertEqual(result.actions.count, 2)
        for action in result.actions { try store.apply(action) }
        let project = store.lifeEntities.first { $0.entity == .project }
        XCTAssertEqual(project?.name, "покупка авто")
        XCTAssertEqual(store.tasks.first?.title, "порахувати всі гроші")
        XCTAssertEqual(store.tasks.first?.projectClientId, project?.clientId)
        XCTAssertEqual(store.lifeEntities.filter { $0.entity == .project }.count, 1)
        let types = try store.pendingMutations().map(\.entityType)
        XCTAssertTrue(types.contains("project"))
        XCTAssertTrue(types.contains("task"))
    }

    func testProviderJsonCreatesGoal() {
        let raw = """
        ```openlife
        {"reply":"Ок","actions":[{"op":"create_goal","name":"chat-goal-1"}]}
        ```
        """
        let result = ChatIntent.mergeProviderReply(raw, userText: "ціль", catalog: .empty)
        XCTAssertEqual(result.actions.first?.entity, .goal)
        XCTAssertEqual(result.actions.first?.name, "chat-goal-1")
        XCTAssertFalse(result.usedStub)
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

final class UserMeResponseTests: XCTestCase {
    func testReadsDisplayNameNotEmail() throws {
        let json = """
        {"id":"u1","email":"a@home.local","display_name":"Ярослав","role":"user","created_at":"2026-01-01T00:00:00Z"}
        """.data(using: .utf8)!
        let me = try JSONDecoder().decode(UserMeResponse.self, from: json)
        XCTAssertEqual(me.displayName, "Ярослав")
        XCTAssertEqual(me.email, "a@home.local")
        XCTAssertNotEqual(me.displayName, me.email)
    }

    func testAcceptsCamelCaseNameWithoutRole() throws {
        let json = """
        {"id":"u1","email":"a@home.local","displayName":"Ярослав"}
        """.data(using: .utf8)!
        let me = try JSONDecoder().decode(UserMeResponse.self, from: json)
        XCTAssertEqual(me.displayName, "Ярослав")
        XCTAssertEqual(me.role, "user")
    }
}

final class UserMePatchTests: XCTestCase {
    func testEncodesDisplayNameSnakeCase() throws {
        let json = try JSONSerialization.jsonObject(
            with: JSONEncoder().encode(UserMePatch(displayName: "Ярослав"))
        ) as! [String: Any]
        XCTAssertEqual(json["display_name"] as? String, "Ярослав")
        XCTAssertNil(json["displayName"])
    }
}

