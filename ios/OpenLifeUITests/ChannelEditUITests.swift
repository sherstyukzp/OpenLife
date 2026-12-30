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
        XCTAssertTrue(app.descendants(matching: .any)["folderMenu-Проєкти"].waitForExistence(timeout: 2))
    }

    func testChannelTitleOpensEditorWithHistoryDelete() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline"]
        app.launch()

        let menu = app.buttons["openDrawer"]
        XCTAssertTrue(menu.waitForExistence(timeout: 5))
        menu.tap()
        let row = app.descendants(matching: .any)["channel-tacticmap-ua"]
        XCTAssertTrue(row.waitForExistence(timeout: 4))
        row.tap()

        let title = app.descendants(matching: .any)["channelTitle"]
        XCTAssertTrue(title.waitForExistence(timeout: 4))
        title.tap()

        XCTAssertTrue(app.navigationBars["Канал"].waitForExistence(timeout: 4))
        XCTAssertTrue(app.textFields["channelName"].waitForExistence(timeout: 3))
        XCTAssertTrue(app.buttons["clearChannelHistory"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.buttons["deleteChannel"].exists)
    }
}
