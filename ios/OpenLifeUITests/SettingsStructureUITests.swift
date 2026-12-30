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
        XCTAssertTrue(app.buttons["developerModeToggle"].exists)
        XCTAssertFalse(app.buttons["refreshModels"].exists)
        XCTAssertFalse(app.buttons["syncRefresh"].exists)

        let screenshot = XCTAttachment(screenshot: app.screenshot())
        screenshot.name = "ios-settings-structure"
        screenshot.lifetime = .keepAlways
        self.add(screenshot)
    }
}