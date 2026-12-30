import XCTest
@testable import OpenLife

final class NluToChatTests: XCTestCase {
    private func nlu(_ intent: String, _ slots: [String: String] = [:], confidence: Float = 0.9) -> NluResult {
        NluResult(intent: intent, confidence: confidence, slots: slots)
    }

    private func actions(_ intent: String, _ slots: [String: String] = [:]) -> [ChatAction] {
        NluToChat.mapActions(nlu(intent, slots))
    }

    func testOpenLifePackCrudMapsToChatActions() {
        let cases: [(intent: String, entity: ChatEntityKind, verb: ChatVerb)] = [
            ("goal_create", .goal, .create),
            ("goal_list", .goal, .list),
            ("goal_update", .goal, .update),
            ("goal_delete", .goal, .delete),
            ("project_create", .project, .create),
            ("project_list", .project, .list),
            ("project_update", .project, .update),
            ("project_delete", .project, .delete),
            ("habit_create", .habit, .create),
            ("habit_list", .habit, .list),
            ("habit_update", .habit, .update),
            ("habit_delete", .habit, .delete),
            ("habit_complete", .habit, .complete),
            ("habit_log", .habit, .complete),
            ("task_create", .task, .create),
            ("task_list", .task, .list),
            ("task_update", .task, .update),
            ("task_delete", .task, .delete),
            ("task_complete", .task, .complete),
            ("note_create", .note, .create),
            ("note_list", .note, .list),
            ("note_update", .note, .update),
            ("note_delete", .note, .delete),
            ("book_create", .book, .create),
            ("book_list", .book, .list),
            ("account_create", .account, .create),
            ("account_list", .account, .list),
            ("category_create", .category, .create),
            ("category_list", .category, .list),
            ("category_delete", .category, .delete),
            ("transaction_list", .transaction, .list),
            ("budget_create", .budget, .create),
            ("budget_list", .budget, .list),
            ("budget_update", .budget, .update),
            ("budget_delete", .budget, .delete),
            ("book_update", .book, .update),
            ("book_delete", .book, .delete),
            ("account_update", .account, .update),
            ("account_delete", .account, .delete),
            ("category_update", .category, .update),
            ("transaction_create", .transaction, .create),
            ("transaction_update", .transaction, .update),
            ("transaction_delete", .transaction, .delete),
            ("folder_create", .folder, .create),
            ("folder_list", .folder, .list),
            ("folder_update", .folder, .update),
            ("folder_delete", .folder, .delete),
            ("channel_create", .channel, .create),
            ("channel_list", .channel, .list),
            ("channel_update", .channel, .update),
            ("channel_delete", .channel, .delete),
        ]
        for item in cases {
            let mapped = actions(item.intent, ["NAME": "x", "QUERY": "x", "NEW_NAME": "y"])
            XCTAssertEqual(mapped.count, 1, item.intent)
            XCTAssertEqual(mapped.first?.entity, item.entity, item.intent)
            XCTAssertEqual(mapped.first?.verb, item.verb, item.intent)
        }
    }

    func testGoalCreateUsesNameSlot() {
        let mapped = actions("goal_create", ["NAME": "пробіжка"])
        XCTAssertEqual(mapped.first?.name, "пробіжка")
        XCTAssertEqual(mapped.first?.entity, .goal)
        XCTAssertEqual(mapped.first?.verb, .create)
    }

    func testIncomeAndExpenseBecomeTransactions() {
        let income = actions("income_create", ["NOTE": "зарплата", "AMOUNT": "100"])
        XCTAssertEqual(income.first?.entity, .transaction)
        XCTAssertEqual(income.first?.verb, .create)
        XCTAssertEqual(income.first?.name, "зарплата")
        XCTAssertEqual(income.first?.fields["type"], "income")
        XCTAssertEqual(income.first?.fields["amount"], "100")

        let expense = actions("expense_create", ["NOTE": "кава", "AMOUNT": "40"])
        XCTAssertEqual(expense.first?.entity, .transaction)
        XCTAssertEqual(expense.first?.fields["type"], "expense")
        XCTAssertEqual(expense.first?.fields["amount"], "40")

        let typed = actions(
            "transaction_create",
            ["NOTE": "кава", "AMOUNT": "40", "TYPE": "витрата"]
        )
        XCTAssertEqual(typed.first?.fields["type"], "expense")
    }

    func testTagsAndPeopleHaveNoBackend() {
        XCTAssertTrue(actions("tag_create", ["NAME": "робота"]).isEmpty)
        XCTAssertTrue(actions("person_create", ["NAME": "Іван"]).isEmpty)
        XCTAssertTrue(actions("people_list").isEmpty)
    }

    func testConfirmAndOtherAreNoop() {
        XCTAssertTrue(actions("confirm_yes").isEmpty)
        XCTAssertTrue(actions("confirm_no").isEmpty)
        XCTAssertTrue(actions("cancel").isEmpty)
        XCTAssertTrue(actions("other", ["NAME": "привіт"]).isEmpty)
    }

    func testTurnAttachesNluAndSkipsStub() {
        let predicted = nlu("goal_create", ["NAME": "пробіжка"])
        let turn = NluToChat.turn(userText: "створи ціль пробіжка", nlu: predicted, catalog: .empty)
        XCTAssertFalse(turn.usedStub)
        XCTAssertEqual(turn.nlu, predicted)
        XCTAssertEqual(turn.actions.first?.name, "пробіжка")
    }

    func testGoalListTurnNeverContainsNoModelPhrase() {
        let turn = NluToChat.turn(
            userText: "Які в мене цілі",
            nlu: nlu("goal_list"),
            catalog: .empty
        )
        XCTAssertFalse(turn.reply.contains(ChatOnDeviceRouting.noModelPhrase))
        XCTAssertFalse(turn.reply.contains("Напишіть «ціль: chat-goal-1»"))
        XCTAssertEqual(turn.reply, "Цілей немає.")
        XCTAssertFalse(turn.usedStub)
        XCTAssertTrue(turn.routingReason.contains("execute"))
    }

    func testGoalCreateMapperProducesGoalNotTask() {
        let mapped = actions("goal_create", ["NAME": "купити авто"])
        XCTAssertEqual(mapped.count, 1)
        XCTAssertEqual(mapped.first?.entity, .goal)
        XCTAssertEqual(mapped.first?.verb, .create)
        XCTAssertNotEqual(mapped.first?.entity, .task)

        let turn = NluToChat.turn(
            userText: "Створи ціль купити авто",
            nlu: nlu("goal_create", ["NAME": "купити авто"]),
            catalog: .empty
        )
        XCTAssertEqual(turn.actions.first?.entity, .goal)
        XCTAssertEqual(turn.actions.first?.name, "купити авто")
        XCTAssertTrue(turn.reply.contains("ціль"))
        XCTAssertFalse(turn.reply.contains("задачу"))
        XCTAssertFalse(turn.reply.contains(ChatOnDeviceRouting.noModelPhrase))
    }

    func testHabitCompleteMissingAsksClarifyingNotNoModel() {
        let turn = NluToChat.turn(
            userText: "Купити хліб",
            nlu: nlu("habit_complete", ["QUERY": "Купити хліб"]),
            catalog: .empty
        )
        XCTAssertTrue(turn.actions.isEmpty)
        XCTAssertFalse(turn.usedStub)
        XCTAssertFalse(turn.reply.contains(ChatOnDeviceRouting.noModelPhrase))
        XCTAssertTrue(turn.reply.contains("Не знайшов звичку"))
        XCTAssertTrue(turn.routingReason.contains("clarify"))
    }

    func testHabitCompleteExistingExecutes() {
        let catalog = ChatCatalog(items: [
            ChatNamedItem(entity: .habit, clientId: "h1", name: "Купити хліб", extra: [:]),
        ])
        let turn = NluToChat.turn(
            userText: "Купити хліб",
            nlu: nlu("habit_complete", ["QUERY": "Купити хліб"]),
            catalog: catalog
        )
        XCTAssertEqual(turn.actions.first?.entity, .habit)
        XCTAssertEqual(turn.actions.first?.verb, .complete)
        XCTAssertTrue(turn.reply.contains("Відмітив звичку"))
        XCTAssertFalse(turn.reply.contains(ChatOnDeviceRouting.noModelPhrase))
        XCTAssertTrue(turn.routingReason.contains("execute"))
    }

    func testOtherShoppingPhraseCreatesTask() {
        let turn = NluToChat.turn(
            userText: "Купити банани",
            nlu: nlu("other"),
            catalog: .empty
        )
        XCTAssertEqual(turn.actions.first?.entity, .task)
        XCTAssertEqual(turn.actions.first?.verb, .create)
        XCTAssertEqual(turn.actions.first?.name, "Купити банани")
        XCTAssertTrue(turn.reply.contains("задачу"))
        XCTAssertFalse(turn.reply.contains("Не розпізнав"))
        XCTAssertFalse(turn.reply.contains(ChatOnDeviceRouting.noModelPhrase))
    }

    func testCompoundSentenceWinsOverSingleNluIntent() {
        let turn = NluToChat.turn(
            userText: "В проекті \"покупка авто\" створив задачу \"порахувати всі гроші.\"",
            nlu: nlu("task_create", ["NAME": "порахувати всі гроші"]),
            catalog: .empty
        )
        XCTAssertEqual(turn.actions.count, 2)
        XCTAssertEqual(turn.actions[0].entity, .project)
        XCTAssertEqual(turn.actions[1].entity, .task)
        XCTAssertEqual(turn.actions[1].fields["project"], "покупка авто")
        XCTAssertTrue(turn.routingReason.contains("nlu_phrase_multi"))
    }

    func testUnmappedIntentHonestMessageListsSlots() {
        let turn = NluToChat.turn(
            userText: "додай тег робота",
            nlu: nlu("tag_create", ["NAME": "робота"]),
            catalog: .empty
        )
        XCTAssertTrue(turn.actions.isEmpty)
        XCTAssertTrue(turn.reply.contains("Зрозумів як tag_create"))
        XCTAssertTrue(turn.reply.contains("NAME=робота"))
        XCTAssertFalse(turn.reply.contains(ChatOnDeviceRouting.noModelPhrase))
    }
}
