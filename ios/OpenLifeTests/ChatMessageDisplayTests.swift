import XCTest
@testable import OpenLife

final class ChatMessageDisplayTests: XCTestCase {
    func testStripsOpenLifeFence() {
        let raw = "Привіт!\n\n```openlife\n{\"reply\":\"x\"}\n```"
        XCTAssertEqual(
            ChatMessageDisplay.visibleText(raw, showWireFormat: false),
            "Привіт!"
        )
    }

    func testParsesReplyFromJSONBlob() {
        let raw = #"{"reply":"Вітаю! Чим можу допомогти?","actions":[]}"#
        XCTAssertEqual(
            ChatMessageDisplay.visibleText(raw, showWireFormat: false),
            "Вітаю! Чим можу допомогти?"
        )
    }

    func testShowsWireWhenDeveloperMode() {
        let raw = "```openlife\n{}\n```"
        XCTAssertTrue(
            ChatMessageDisplay.visibleText(raw, showWireFormat: true).contains("openlife")
        )
    }
}