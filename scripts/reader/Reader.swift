// The unmodified app must already be installed on this simulator.
import XCTest

final class Reader: XCTestCase {
    @MainActor
    func testBoundaries() {
        continueAfterFailure = false
        let app = XCUIApplication(bundleIdentifier: "dev.rnkit.reader")
        app.launch()
        defer { app.terminate() }
        let previous = app.buttons["Previous page"]
        let next = app.buttons["Next page"]
        XCTAssertTrue(next.waitForExistence(timeout: 12))
        for step in 0...22 {
            let page = step < 11 ? step + 1 : 23 - step
            let label = app.staticTexts["\(page) / 12"]
            XCTAssertTrue(label.waitForExistence(timeout: 3))
            XCTAssertEqual(previous.isEnabled, page > 1)
            XCTAssertEqual(next.isEnabled, page < 12)
            if step < 11 {
                next.tap()
            } else if step < 22 {
                previous.tap()
            }
        }
    }
}
