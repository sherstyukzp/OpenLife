import XCTest

final class ConnectInviteUITests: XCTestCase {
    func testFirstInstallShowsLoginRegisterAndServerAddress() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-connect"]
        app.launch()

        XCTAssertTrue(app.navigationBars["OpenLife"].waitForExistence(timeout: 6))
        XCTAssertTrue(app.staticTexts["Сервер"].waitForExistence(timeout: 3))
        XCTAssertTrue(app.textFields["serverAddress"].exists)
        XCTAssertTrue(app.segmentedControls.buttons["Реєстрація"].exists)
        XCTAssertTrue(app.segmentedControls.buttons["Вхід"].exists)
        app.segmentedControls.buttons["Реєстрація"].tap()
        XCTAssertTrue(app.textFields["Імʼя"].exists || app.textFields["displayName"].exists)
        XCTAssertTrue(app.textFields["Email"].exists || app.textFields["email"].exists)
        XCTAssertTrue(app.secureTextFields["Пароль"].exists || app.secureTextFields["password"].exists)
        XCTAssertTrue(app.buttons["Зареєструватися"].exists)
        XCTAssertFalse(app.textFields["inviteCode"].exists)
        XCTAssertFalse(app.textFields["Код запрошення"].exists)
        XCTAssertFalse(app.staticTexts["Реєстрація за запрошенням"].exists)
        XCTAssertFalse(app.staticTexts["Код запрошення"].exists)
        XCTAssertFalse(app.staticTexts.matching(NSPredicate(format: "label CONTAINS %@", "адміністратора")).firstMatch.exists)
        XCTAssertFalse(app.staticTexts["Дім"].exists)
        XCTAssertFalse(app.buttons["Створити дім"].exists)
        XCTAssertFalse(app.buttons["Приєднатися"].exists)

        let screenshot = XCTAttachment(screenshot: app.screenshot())
        screenshot.name = "ios-first-install-connect"
        screenshot.lifetime = .keepAlways
        self.add(screenshot)
    }

    func testRegisterHasNoInviteCodeField() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-connect"]
        app.launch()

        XCTAssertTrue(app.navigationBars["OpenLife"].waitForExistence(timeout: 6))
        XCTAssertFalse(app.textFields["inviteCode"].exists)
        XCTAssertFalse(app.textFields["Код запрошення"].exists)
        app.segmentedControls.buttons["Реєстрація"].tap()
        XCTAssertTrue(app.buttons["Зареєструватися"].exists)
    }

    func testLoginTabShowsEmailAndPassword() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-connect"]
        app.launch()

        XCTAssertTrue(app.navigationBars["OpenLife"].waitForExistence(timeout: 6))
        let login = app.segmentedControls.buttons["Вхід"]
        XCTAssertTrue(login.waitForExistence(timeout: 3))
        login.tap()
        XCTAssertTrue(app.textFields["Email"].waitForExistence(timeout: 2) || app.textFields["email"].exists)
        XCTAssertTrue(app.secureTextFields["Пароль"].exists || app.secureTextFields["password"].exists)
        XCTAssertTrue(app.buttons["Увійти"].exists)
        XCTAssertFalse(app.textFields["inviteCode"].exists)
        XCTAssertFalse(app.textFields["Імʼя"].exists)
        XCTAssertFalse(app.textFields["displayName"].exists)
    }
}
