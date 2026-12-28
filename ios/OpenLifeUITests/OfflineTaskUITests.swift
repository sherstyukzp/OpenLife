import XCTest

/// Усе is a chat, not a task list. The composer is the input; there is no +.
final class OfflineTaskUITests: XCTestCase {
    func testUseScreenIsChatWithoutAddTask() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline"]
        app.launch()

        XCTAssertTrue(app.navigationBars["Усе"].waitForExistence(timeout: 6))
        let byId = app.descendants(matching: .any)["channelDraft"]
        let draft = byId.waitForExistence(timeout: 2)
            ? byId
            : app.descendants(matching: .any)["Повідомлення"]
        XCTAssertTrue(draft.waitForExistence(timeout: 3))
        XCTAssertFalse(app.buttons["addTask"].exists)
    }
}
