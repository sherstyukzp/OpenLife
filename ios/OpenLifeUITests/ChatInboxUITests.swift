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
    }

    private func composer(in app: XCUIApplication) -> XCUIElement {
        let byId = app.descendants(matching: .any)["channelDraft"]
        if byId.waitForExistence(timeout: 2) { return byId }
        return app.descendants(matching: .any)["Повідомлення"]
    }
}
