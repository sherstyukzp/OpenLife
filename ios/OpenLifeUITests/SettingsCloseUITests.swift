import XCTest

final class SettingsCloseUITests: XCTestCase {
    func testSettingsHasCloseButton() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline", "--ui-testing-open-settings"]
        app.launch()

        XCTAssertTrue(app.navigationBars["Налаштування"].waitForExistence(timeout: 6))
        let close = app.buttons["closeSettings"]
        XCTAssertTrue(close.waitForExistence(timeout: 3))
        XCTAssertTrue(close.label.contains("Закрити") || app.buttons["Закрити"].exists)

        let screenshot = XCTAttachment(screenshot: app.screenshot())
        screenshot.name = "ios-settings-close"
        screenshot.lifetime = .keepAlways
        self.add(screenshot)

        close.tap()
        XCTAssertTrue(app.navigationBars["Усе"].waitForExistence(timeout: 3))
    }
}
