import XCTest

final class OfflineTaskUITests: XCTestCase {
    func testCreatingTaskOfflineShowsInLocalList() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline"]
        app.launch()

        let add = app.buttons["addTask"]
        XCTAssertTrue(add.waitForExistence(timeout: 5))
        add.tap()

        let title = app.textFields["taskTitle"]
        XCTAssertTrue(title.waitForExistence(timeout: 3))
        title.tap()
        title.typeText("Купити молоко")

        app.buttons["saveTask"].tap()

        let row = app.staticTexts["Купити молоко"]
        XCTAssertTrue(row.waitForExistence(timeout: 3))
        XCTAssertTrue(app.staticTexts["Очікує синхронізації"].exists)
        XCTAssertTrue(app.staticTexts["Офлайн"].exists)

        let screenshot = XCTAttachment(screenshot: app.screenshot())
        screenshot.name = "offline-task-in-local-list"
        screenshot.lifetime = .keepAlways
        self.add(screenshot)
    }
}
