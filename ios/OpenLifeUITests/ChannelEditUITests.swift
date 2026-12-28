import XCTest

final class ChannelEditUITests: XCTestCase {
    func testChannelEditorCanSaveAndDelete() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline", "--ui-testing-edit-channel"]
        app.launch()

        XCTAssertTrue(app.navigationBars["Канал"].waitForExistence(timeout: 6))
        XCTAssertTrue(app.textFields["channelName"].waitForExistence(timeout: 3))
        XCTAssertEqual(app.textFields["channelName"].value as? String, "tacticmap-ua")
        XCTAssertTrue(app.buttons["saveChannel"].exists)
        XCTAssertTrue(app.buttons["deleteChannel"].waitForExistence(timeout: 2))
        XCTAssertEqual(app.buttons["deleteChannel"].label, "Видалити канал")

        let screenshot = XCTAttachment(screenshot: app.screenshot())
        screenshot.name = "ios-channel-edit-delete"
        screenshot.lifetime = .keepAlways
        self.add(screenshot)
    }

    func testDrawerChannelMenuExists() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline", "--ui-testing-open-drawer"]
        app.launch()

        XCTAssertTrue(app.descendants(matching: .any)["drawer"].waitForExistence(timeout: 6))
        XCTAssertTrue(app.descendants(matching: .any)["channelMenu-tacticmap-ua"].waitForExistence(timeout: 3))
    }
}
