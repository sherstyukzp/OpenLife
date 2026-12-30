import XCTest
@testable import OpenLife

final class NluDecoderTests: XCTestCase {
    func testSoftmaxArgmax() {
        let (idx, conf) = NluDecoder.softmaxArgmax([0.1, 5, 0.2].map(Float.init))
        XCTAssertEqual(idx, 1)
        XCTAssertGreaterThan(conf, 0.99)
    }

    func testBioSlot() {
        let slots = NluDecoder.slotsFromTags(
            text: "goal: run",
            offsets: [(0, 4), (5, 9)],
            tags: ["O", "B-NAME"]
        )
        XCTAssertEqual(slots["NAME"], "run")
    }
}