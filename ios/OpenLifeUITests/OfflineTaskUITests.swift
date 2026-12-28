import XCTest

/// Усе is a chat, not a task list. The composer is the input; there is no +.
final class OfflineTaskUITests: XCTestCase {
    func testUseScreenIsChatWithoutAddTask() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline"]
        app.launch()

        XCTAssertTrue(app.navigationBars["Усе"].waitForExistence(timeout: 6))
        let draft = app.textFields["channelDraft"].exists
            ? app.textFields["channelDraft"]
            : app.textViews["channelDraft"]
        XCTAssertTrue(draft.waitForExistence(timeout: 3))
        XCTAssertFalse(app.buttons["addTask"].exists)
    }
}
