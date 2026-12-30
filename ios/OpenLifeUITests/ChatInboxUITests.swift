import XCTest

final class ChatInboxUITests: XCTestCase {
    func testUseScreenHasComposerAndNoPlus() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline"]
        app.launch()

        XCTAssertTrue(app.navigationBars["Усе"].waitForExistence(timeout: 6))
        let draft = composer(in: app)
        XCTAssertTrue(draft.waitForExistence(timeout: 3))
        XCTAssertFalse(app.buttons["addTask"].exists)
        XCTAssertEqual(app.buttons.matching(identifier: "addTask").count, 0)

        let screenshot = XCTAttachment(screenshot: app.screenshot())
        screenshot.name = "ios-use-chat-composer"
        screenshot.lifetime = .keepAlways
        self.add(screenshot)
    }

    func testMessageSentInNamedChannelDoesNotAppearInUseOrOtherChannel() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline"]
        app.launch()

        openChannel(named: "tacticmap-ua", in: app)
        XCTAssertTrue(app.navigationBars["tacticmap-ua"].waitForExistence(timeout: 4))
        send("only-in-A", in: app)
        XCTAssertTrue(app.staticTexts["only-in-A"].waitForExistence(timeout: 3))
        attachScreenshot(app, name: "ios-channel-a-has-message")

        openChannel(named: "Усе", in: app)
        XCTAssertTrue(app.navigationBars["Усе"].waitForExistence(timeout: 4))
        XCTAssertFalse(app.staticTexts["only-in-A"].exists)
        attachScreenshot(app, name: "ios-use-without-channel-a-message")

        openChannel(named: "english", in: app)
        XCTAssertTrue(app.navigationBars["english"].waitForExistence(timeout: 4))
        XCTAssertFalse(app.staticTexts["only-in-A"].exists)
        attachScreenshot(app, name: "ios-channel-b-without-channel-a-message")

        openChannel(named: "tacticmap-ua", in: app)
        XCTAssertTrue(app.navigationBars["tacticmap-ua"].waitForExistence(timeout: 4))
        XCTAssertTrue(app.staticTexts["only-in-A"].waitForExistence(timeout: 3))
    }

    func testOneSentenceCreatesProjectAndTask() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline"]
        app.launch()

        send("В проекті \"покупка авто\" створив задачу \"порахувати всі гроші.\"", in: app)
        let assistant = app.descendants(matching: .any)["assistantMessage"]
        XCTAssertTrue(assistant.waitForExistence(timeout: 12))
        XCTAssertTrue(
            assistant.label.contains("покупка авто")
                || app.staticTexts.matching(
                    NSPredicate(format: "label CONTAINS %@", "покупка авто")
                ).firstMatch.waitForExistence(timeout: 2)
        )
        XCTAssertTrue(
            assistant.label.contains("порахувати всі гроші")
                || app.staticTexts.matching(
                    NSPredicate(format: "label CONTAINS %@", "порахувати всі гроші")
                ).firstMatch.waitForExistence(timeout: 2)
        )
    }

    func testSendingMessageOnUse() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline"]
        app.launch()

        let draft = composer(in: app)
        XCTAssertTrue(draft.waitForExistence(timeout: 5))
        draft.tap()
        draft.typeText("Купити молоко")
        app.buttons["sendChannelMessage"].tap()
        XCTAssertTrue(app.staticTexts["Купити молоко"].waitForExistence(timeout: 3))
        let assistant = app.descendants(matching: .any)["assistantMessage"]
        XCTAssertTrue(assistant.waitForExistence(timeout: 12))
        XCTAssertTrue(
            assistant.label.contains("Створив задачу")
                || app.staticTexts.matching(
                    NSPredicate(format: "label CONTAINS %@", "Створив задачу")
                ).firstMatch.waitForExistence(timeout: 2)
        )

        let screenshot = XCTAttachment(screenshot: app.screenshot())
        screenshot.name = "ios-use-chat-ai-reply"
        screenshot.lifetime = .keepAlways
        self.add(screenshot)
    }

    private func composer(in app: XCUIApplication) -> XCUIElement {
        let byId = app.descendants(matching: .any)["channelDraft"]
        if byId.waitForExistence(timeout: 2) { return byId }
        return app.descendants(matching: .any)["Повідомлення"]
    }

    private func send(_ text: String, in app: XCUIApplication) {
        let draft = composer(in: app)
        XCTAssertTrue(draft.waitForExistence(timeout: 5))
        draft.tap()
        draft.typeText(text)
        app.buttons["sendChannelMessage"].tap()
    }

    private func openChannel(named name: String, in app: XCUIApplication) {
        let menu = app.buttons["openDrawer"]
        XCTAssertTrue(menu.waitForExistence(timeout: 5))
        menu.tap()
        let identifier = name == "Усе" ? "inboxChannel" : "channel-\(name)"
        let row = app.descendants(matching: .any)[identifier]
        XCTAssertTrue(row.waitForExistence(timeout: 4), identifier)
        row.tap()
    }

    private func attachScreenshot(_ app: XCUIApplication, name: String) {
        let screenshot = XCTAttachment(screenshot: app.screenshot())
        screenshot.name = name
        screenshot.lifetime = .keepAlways
        add(screenshot)
    }
}
