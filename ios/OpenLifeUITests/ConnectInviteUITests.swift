import XCTest

final class ConnectInviteUITests: XCTestCase {
    func testFirstInstallShowsLoginRegisterButtons() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-connect"]
        app.launch()

        XCTAssertTrue(app.navigationBars["OpenLife"].waitForExistence(timeout: 6))
        XCTAssertTrue(app.buttons["welcomeLogin"].waitForExistence(timeout: 3))
        XCTAssertTrue(app.buttons["welcomeRegister"].exists)
        XCTAssertTrue(app.buttons["welcomeServerSetup"].exists)
        XCTAssertFalse(app.staticTexts["Вітаємо в OpenLife"].exists)

        let screenshot = XCTAttachment(screenshot: app.screenshot())
        screenshot.name = "ios-welcome-login-register"
        screenshot.lifetime = .keepAlways
        self.add(screenshot)
    }

    func testLoginFlowFromWelcome() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-connect"]
        app.launch()

        XCTAssertTrue(app.buttons["welcomeLogin"].waitForExistence(timeout: 6))
        app.buttons["welcomeLogin"].tap()
        XCTAssertTrue(app.buttons["Увійти"].waitForExistence(timeout: 3) || app.buttons["connectSubmit"].exists)
        XCTAssertTrue(app.textFields["email"].exists || app.textFields["Email"].exists)
        XCTAssertTrue(app.secureTextFields["password"].exists || app.secureTextFields["Пароль"].exists)
    }

    func testRegisterFlowFromWelcome() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-connect"]
        app.launch()

        app.buttons["welcomeRegister"].tap()
        XCTAssertTrue(app.buttons["Зареєструватися"].waitForExistence(timeout: 3))
        XCTAssertTrue(app.textFields["displayName"].exists || app.textFields["Імʼя"].exists)
        XCTAssertFalse(app.textFields["inviteCode"].exists)
    }

    func testServerSetupSheetOpens() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-connect"]
        app.launch()

        app.buttons["welcomeServerSetup"].tap()
        XCTAssertTrue(app.navigationBars["Сервер"].waitForExistence(timeout: 3))
        XCTAssertTrue(app.textFields["serverAddress"].exists)
        XCTAssertTrue(app.buttons["pairDevice"].exists)
    }
}