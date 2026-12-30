import XCTest

final class SettingsStructureUITests: XCTestCase {
    func testSettingsShowsModelsAndProviders() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline", "--ui-testing-open-settings"]
        app.launch()

        XCTAssertTrue(app.navigationBars["Налаштування"].waitForExistence(timeout: 6))
        XCTAssertTrue(app.buttons["voiceModelsLink"].waitForExistence(timeout: 3))
        XCTAssertTrue(app.buttons["commandModelsLink"].exists)
        XCTAssertTrue(app.buttons["llmProvidersLink"].exists)
        XCTAssertTrue(app.buttons["mcpSettingsLink"].exists)
        let devToggle = app.switches["developerModeToggle"]
        if !devToggle.waitForExistence(timeout: 2) {
            app.swipeUp()
        }
        XCTAssertTrue(
            devToggle.waitForExistence(timeout: 5)
                || app.descendants(matching: .any)["developerModeToggle"].waitForExistence(timeout: 2)
        )
        if devToggle.exists, (devToggle.value as? String) != "1" {
            devToggle.tap()
        }
        XCTAssertTrue(
            app.buttons["developerReportsLink"].waitForExistence(timeout: 3)
                || app.descendants(matching: .any)["developerReportsLink"].waitForExistence(timeout: 2)
        )
        XCTAssertFalse(app.buttons["refreshModels"].exists)
        XCTAssertFalse(app.buttons["syncRefresh"].exists)

        let screenshot = XCTAttachment(screenshot: app.screenshot())
        screenshot.name = "ios-settings-structure"
        screenshot.lifetime = .keepAlways
        self.add(screenshot)
    }
}