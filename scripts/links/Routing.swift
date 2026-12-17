// Run against a generated "rnotes" routing starter on both iPhone and iPad.
import XCTest

final class Routing: XCTestCase {
    @MainActor
    func testNativeDetailAndBack() {
        continueAfterFailure = false
        let app = XCUIApplication(bundleIdentifier: "dev.rnkit.rnotes")
        app.launch()
        defer { app.terminate() }

        let read = app.buttons["Read story"]
        let home = app.staticTexts.matching(
            NSPredicate(format: "label BEGINSWITH %@", "Weekend reading")
        ).firstMatch
        let finish = app.buttons["Finish reading"]
        // The root navigation item can remain visible while the body already
        // contains a detail. Only a button on the detail bar should count.
        let back = app.navigationBars["River walk"].buttons["BackButton"]
        XCTAssertTrue(home.waitForExistence(timeout: 8))
        read.tap()
        XCTAssertTrue(finish.waitForExistence(timeout: 5))
        XCTAssertTrue(back.waitForExistence(timeout: 5))
        back.tap()
        XCTAssertTrue(home.waitForExistence(timeout: 5))

        read.tap()
        XCTAssertTrue(finish.waitForExistence(timeout: 5))
        finish.tap()
        XCTAssertTrue(home.waitForExistence(timeout: 5))

        app.buttons["Saved"].firstMatch.tap()
        XCTAssertTrue(app.staticTexts["The reading list is empty"].waitForExistence(timeout: 5))
        app.buttons["Open featured story"].firstMatch.tap()
        XCTAssertTrue(back.waitForExistence(timeout: 5))
        back.tap()
        XCTAssertTrue(home.waitForExistence(timeout: 5))
    }
}
