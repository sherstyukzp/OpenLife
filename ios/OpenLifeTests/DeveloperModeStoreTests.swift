import XCTest
@testable import OpenLife

@MainActor
final class DeveloperModeStoreTests: XCTestCase {
    func testIncorrectReviewPersistsNluReading() {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("ol-reports-\(UUID().uuidString).json")
        defer { try? FileManager.default.removeItem(at: url) }
        let defaults = UserDefaults(suiteName: "ol-dev-\(UUID().uuidString)")!
        defaults.set(true, forKey: "developerMode.enabled")
        let store = DeveloperModeStore(defaults: defaults, reportsURL: url)
        XCTAssertTrue(store.isEnabled)

        let nlu = NluResult(intent: "goal_create", confidence: 0.8, slots: ["NAME": "x"])
        store.offerReview(
            userText: "створи ціль x",
            assistantText: "Створив ціль x",
            mode: .onDevice,
            nlu: nlu,
            commandModel: "1.0.0",
            isVoice: true
        )
        store.submitReview(correct: true)
        XCTAssertTrue(store.reports.isEmpty)

        store.offerReview(
            userText: "створи ціль x",
            assistantText: "Створив ціль x",
            mode: .onDevice,
            nlu: nlu,
            commandModel: "1.0.0",
            isVoice: true
        )
        store.submitReview(correct: false)
        XCTAssertEqual(store.reports.count, 1)
        XCTAssertEqual(store.reports[0].readings.first?.intent, "goal_create")
        XCTAssertEqual(store.reports[0].commandModel, "1.0.0")
        XCTAssertTrue(store.reports[0].isVoice)
    }
}
