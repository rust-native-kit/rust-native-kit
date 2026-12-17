import XCTest

final class Taps: XCTestCase {
    @MainActor
    private func measureTaps(_ mode: String, samples: Int = 120) {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-comparison", mode, "-samples", String(samples)]
        app.launch()
        defer { app.terminate() }
        let plus = app.buttons.matching(identifier: "+").element(boundBy: 1)
        XCTAssertTrue(plus.waitForExistence(timeout: 20))
        let frame = plus.frame
        let point = app.coordinate(withNormalizedOffset: .zero)
            .withOffset(CGVector(dx: frame.midX, dy: frame.midY))
        for _ in 0..<(20 + samples) { point.tap() }
        XCTAssertTrue(app.staticTexts[String(20 + samples)].waitForExistence(timeout: 4))
    }

    @MainActor func testNative() { measureTaps("native") }
    @MainActor func testKit() { measureTaps("rnkit") }
    @MainActor func testFabric() { measureTaps("fabric") }
    @MainActor func testSmoke() {
        for mode in ["native", "rnkit", "fabric"] { measureTaps(mode, samples: 5) }
    }
}
