import XCTest

final class ConnectInviteUITests: XCTestCase {
    func testRegisterShowsInviteCodeField() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--ui-testing-connect"]
        app.launch()

        XCTAssertTrue(app.navigationBars["OpenLife"].waitForExistence(timeout: 6))
        XCTAssertTrue(app.textFields["inviteCode"].waitForExistence(timeout: 3))
        XCTAssertTrue(app.buttons["Створити дім"].exists || app.buttons["Приєднатися"].exists)
    }
}
