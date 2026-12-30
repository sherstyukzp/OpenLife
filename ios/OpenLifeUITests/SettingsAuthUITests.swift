import XCTest

final class SettingsAuthUITests: XCTestCase {
    func testOfflineSettingsOffersSignIn() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline", "--ui-testing-open-settings"]
        app.launch()

        XCTAssertTrue(app.navigationBars["Налаштування"].waitForExistence(timeout: 6))
        XCTAssertTrue(app.buttons["openAccountConnect"].waitForExistence(timeout: 3))

        let screenshot = XCTAttachment(screenshot: app.screenshot())
        screenshot.name = "ios-settings-offline-auth-entry"
        screenshot.lifetime = .keepAlways
        self.add(screenshot)
    }
}