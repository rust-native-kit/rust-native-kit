// ios.py opens each link through simctl using the same running simulator.
import XCTest

final class OpenLinks: XCTestCase {
    @MainActor
    func testLifecycle() {
        continueAfterFailure = false
        let app = XCUIApplication(bundleIdentifier: "dev.rnkit.routebook")
        app.terminate()
        defer { app.terminate() }

        let system = XCUIApplication(bundleIdentifier: "com.apple.springboard")
        func open(_ name: String) {
            FileHandle.standardOutput.write(Data("RNKIT_LINK_REQUEST_\(name)\n".utf8))
            // A new simulator can ask whether to open the fixture.
            let consent = system.alerts.firstMatch
            if consent.waitForExistence(timeout: 1.2) {
                XCTAssertTrue(consent.staticTexts.matching(NSPredicate(format: "label CONTAINS[c] 'routebook'")).firstMatch.exists)
                let allow = consent.buttons.matching(NSPredicate(format: "label IN %@", ["열기", "Open"])).firstMatch
                XCTAssertTrue(allow.exists)
                allow.tap()
                XCTAssertTrue(consent.waitForNonExistence(timeout: 3))
            }
        }
        func expect(_ label: String) {
            if !app.staticTexts[label].waitForExistence(timeout: 6) {
                print(app.debugDescription)
                print(system.alerts.debugDescription)
                XCTFail("Missing " + label)
            }
        }
        open("photo")
        expect("봄 산책")
        open("chat")
        expect("Chat list")
        app.buttons["Diary"].tap()
        expect("봄 산책")
        for name in ["duplicate", "invalid", "separator", "denied"] {
            open(name)
            expect("봄 산책")
        }
        app.buttons["Close photo"].tap()
        expect("Entry 42")
        app.buttons["Close entry"].tap()
        expect("Diary list")
        open("entry")
        expect("Entry 42")
    }
}
