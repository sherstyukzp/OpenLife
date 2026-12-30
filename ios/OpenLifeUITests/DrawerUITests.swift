import XCTest

final class DrawerUITests: XCTestCase {
    func testDrawerShowsUseAndFolderOfChannels() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline", "--ui-testing-open-drawer"]
        app.launch()

        let drawer = app.descendants(matching: .any)["drawer"]
        XCTAssertTrue(drawer.waitForExistence(timeout: 6))

        XCTAssertTrue(app.staticTexts["Усе"].waitForExistence(timeout: 3))
        XCTAssertTrue(app.staticTexts["Ваш основний канал"].exists)
        XCTAssertTrue(app.descendants(matching: .any)["folder-Проєкти"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.descendants(matching: .any)["folderMenu-Проєкти"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.descendants(matching: .any)["channel-tacticmap-ua"].exists)
        XCTAssertTrue(app.descendants(matching: .any)["channel-english"].exists)
        XCTAssertTrue(app.buttons["newChannel"].exists)

        let screenshot = XCTAttachment(screenshot: app.screenshot())
        screenshot.name = "ios-drawer-use-and-folder"
        screenshot.lifetime = .keepAlways
        self.add(screenshot)
    }

    func testMenuButtonOpensDrawer() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-offline"]
        app.launch()

        let menu = app.buttons["openDrawer"]
        XCTAssertTrue(menu.waitForExistence(timeout: 5))
        menu.tap()

        XCTAssertTrue(app.descendants(matching: .any)["drawer"].waitForExistence(timeout: 3))
        XCTAssertTrue(app.staticTexts["Усе"].exists)
        XCTAssertTrue(app.staticTexts["Проєкти"].exists)
    }
}
