import XCTest
import UIKit

final class CounterUITests: XCTestCase {
    /// An orientation request can update only the sensor on Simulator.
    /// Exercise the actual UIKit scene, or the enclosing split pane on iPad.
    @MainActor
    private func landscapeHost(_ app: XCUIApplication) -> XCUIElement {
        let pane = app.otherElements["test-pane"]
        let embedded = pane.exists
        let surface = embedded ? pane : app.windows.firstMatch
        if !embedded { XCUIDevice.shared.orientation = .landscapeLeft }
        if surface.frame.width < surface.frame.height { app.swipeLeft() }
        return surface
    }

    @MainActor
    func testShares() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-shares"]
        app.launch()
        defer { app.terminate() }
        let labels = app.buttons
        XCTAssertTrue(labels["하단"].waitForExistence(timeout: 4))
        XCTAssertEqual(abs(app.staticTexts["끝"].frame.minX - app.staticTexts["시작"].frame.minX), 212, accuracy: 0.5)
        XCTAssertEqual(labels["하나"].frame.width, 86, accuracy: 0.5)
        XCTAssertEqual(labels["둘"].frame.width, 172, accuracy: 0.5)
        XCTAssertEqual(labels["상단"].frame.height, 48, accuracy: 0.5)
        XCTAssertEqual(labels["하단"].frame.height, 96, accuracy: 0.5)
    }

    @MainActor
    func testDialogs() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-dialogs"]
        app.launch()
        defer { app.terminate() }
        XCTAssertTrue(app.buttons["대화상자"].waitForExistence(timeout: 4))
        app.buttons["대화상자"].tap()
        XCTAssertTrue(app.buttons["민트"].waitForExistence(timeout: 4))
        app.buttons["민트"].tap()
        XCTAssertTrue(app.staticTexts["표지 · 민트"].waitForExistence(timeout: 4))
        app.buttons["시트"].tap()
        XCTAssertTrue(app.buttons["취소"].waitForExistence(timeout: 4))
        app.buttons["취소"].tap()
        XCTAssertTrue(app.staticTexts["닫은 횟수 2"].waitForExistence(timeout: 4))
        XCTAssertTrue(app.staticTexts["표지 · 민트"].exists)
        app.buttons["시트"].tap()
        XCTAssertTrue(app.staticTexts["표지 선택"].waitForExistence(timeout: 4))
        let origin = app.staticTexts["표지 선택"].coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        let end = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.97))
        origin.press(forDuration: 0.12, thenDragTo: end, withVelocity: .fast, thenHoldForDuration: 0.05)
        XCTAssertTrue(app.staticTexts["닫은 횟수 3"].waitForExistence(timeout: 4))
    }

    @MainActor
    private func pixel(_ pad: XCUIElement, _ x: CGFloat, _ y: CGFloat) -> [UInt8] {
        guard let image = pad.screenshot().image.cgImage else { XCTFail("Missing surface pixels"); return [] }
        let sample = CGRect(x: x * CGFloat(image.width)/pad.frame.width, y: y * CGFloat(image.height)/pad.frame.height,
                            width: 1, height: 1).integral
        guard let cropped = image.cropping(to: sample) else { XCTFail("Invalid sample rect"); return [] }
        var bytes = [UInt8](repeating: 0, count: 4)
        bytes.withUnsafeMutableBytes { raw in
            let target = CGContext(data: raw.baseAddress, width: 1, height: 1, bitsPerComponent: 8,
                                   bytesPerRow: 4, space: CGColorSpace(name: CGColorSpace.sRGB)!,
                                   bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
            target.draw(cropped, in: CGRect(x: 0, y: 0, width: 1, height: 1))
        }
        return bytes
    }
    private func check(_ rgba: [UInt8], _ expected: [Int]) {
        XCTAssertEqual(rgba.count, expected.count)
        for (actual, goal) in zip(rgba,expected) { XCTAssertLessThanOrEqual(abs(Int(actual) - goal), 7) }
    }

    @MainActor
    func testInk() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-ink"]
        app.launch()
        defer { app.terminate() }
        let pad = app.images["밤하늘 엽서"]
        XCTAssertTrue(pad.waitForExistence(timeout: 4))
        XCTAssertEqual(pad.frame.width, 264, accuracy: 1)
        XCTAssertEqual(pad.frame.height, 174, accuracy: 1)
        XCTAssertFalse(app.buttons["한 획 취소"].isEnabled)
        check(pixel(pad, 200,42),[252,210,135,255])
        check(pixel(pad, 100,87),[26,40,79,255])
        let start = pad.coordinate(withNormalizedOffset: CGVector(dx: 0.16, dy: 0.5))
        let end = pad.coordinate(withNormalizedOffset: CGVector(dx: 0.84, dy: 0.5))
        start.press(forDuration: 0.08, thenDragTo: end)
        XCTAssertTrue(app.staticTexts["1획"].waitForExistence(timeout: 3))
        check(pixel(pad, 100,87),[255,246,214,255])
        app.buttons["한 획 취소"].tap()
        XCTAssertTrue(app.staticTexts["0획"].waitForExistence(timeout: 3))
        check(pixel(pad, 100,87),[26,40,79,255])
        pad.tap()
        XCTAssertTrue(app.buttons["모두 지우기"].isEnabled)
        app.buttons["모두 지우기"].tap()
        XCTAssertFalse(app.buttons["한 획 취소"].isEnabled)
    }

    @MainActor
    func testOrbit() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-orbit"]
        app.launch()
        defer { app.terminate() }
        let star = app.images["별자리"]
        XCTAssertTrue(star.waitForExistence(timeout:4))
        star.tap()
        XCTAssertTrue(app.staticTexts["색 변경"].waitForExistence(timeout:2))
        star.doubleTap()
        XCTAssertTrue(app.staticTexts["위치 복원"].waitForExistence(timeout:2))
        star.press(forDuration:0.7)
        XCTAssertTrue(app.staticTexts["빛 전환"].waitForExistence(timeout:2))
        let mid=star.coordinate(withNormalizedOffset:CGVector(dx:0.5,dy:0.5))
        mid.press(forDuration:0.05,thenDragTo:mid.withOffset(CGVector(dx:50,dy:-12)),withVelocity:.fast,thenHoldForDuration:0)
        XCTAssertTrue(app.staticTexts["별 이동"].waitForExistence(timeout:2))
        star.pinch(withScale:1.5,velocity:1.5)
        XCTAssertTrue(app.staticTexts["두 손가락"].waitForExistence(timeout:2))
        app.buttons["처음으로"].tap()
        XCTAssertTrue(app.staticTexts["별을 움직여 보세요"].waitForExistence(timeout:2))
    }

    @MainActor
    func testChapters() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-chapters"]
        app.launch()
        defer { app.terminate() }
        func tap(_ title: String) {
            let item = app.buttons[title]
            XCTAssertTrue(item.waitForExistence(timeout: 4))
            item.tap()
        }
        func swipe(_ distance: CGFloat) {
            let window = app.windows.firstMatch
            let start = window.coordinate(withNormalizedOffset: CGVector(dx: 0.001, dy: 0.48))
            let end = window.coordinate(withNormalizedOffset: CGVector(dx: distance, dy: 0.48))
            start.press(forDuration: 0.05, thenDragTo: end, withVelocity: .fast, thenHoldForDuration: 0.20)
        }
        tap("한 줄 쓰기")
        let input = app.textFields.firstMatch
        XCTAssertTrue(input.waitForExistence(timeout: 2))
        input.tap()
        input.typeText("Mira")
        tap("대화")
        XCTAssertFalse(input.exists)
        tap("대화 열기")
        tap("책갈피")
        XCTAssertFalse(app.buttons["대화 닫기"].exists)
        tap("일기")
        XCTAssertEqual(input.value as? String, "Mira")
        // Even after moving quickly, pausing with less than half of the
        // page exposed must not pop the editor or discard its draft.
        swipe(0.31)
        XCTAssertEqual(input.value as? String, "Mira")
        XCTAssertFalse(app.buttons["한 줄 쓰기"].exists)
        tap("저장")
        XCTAssertTrue(app.staticTexts["Mira"].waitForExistence(timeout: 3))
        swipe(0.82)
        XCTAssertTrue(app.buttons["한 줄 쓰기"].exists)
        tap("대화")
        XCTAssertTrue(app.buttons["대화 닫기"].waitForExistence(timeout: 3))
        swipe(0.14)
        XCTAssertTrue(app.buttons["대화 닫기"].exists)
        swipe(0.84)
        XCTAssertTrue(app.buttons["대화 열기"].waitForExistence(timeout: 3))
        XCTAssertFalse(app.buttons["대화 닫기"].exists)
        XCTAssertFalse(app.buttons["대화"].isEnabled)
    }

    @MainActor
    func testTints() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-tints"]
        app.launch()
        defer { app.terminate() }
        let save=app.buttons["기록 남기기"]
        XCTAssertTrue(save.waitForExistence(timeout: 4))
        let bounds=save.frame
        XCTAssertEqual(bounds.width,230,accuracy:1)
        XCTAssertEqual(bounds.height,52,accuracy:1)
        save.tap()
        XCTAssertTrue(app.staticTexts["기록 1개"].waitForExistence(timeout:2))
        app.buttons["잠그기"].tap()
        XCTAssertFalse(save.isEnabled)
        app.buttons["색 바꾸기"].tap()
        app.buttons["풀기"].tap()
        XCTAssertEqual(save.frame,bounds)
        XCTAssertTrue(save.isEnabled)
        save.tap()
        XCTAssertTrue(app.staticTexts["기록 2개"].waitForExistence(timeout:2))
    }

    @MainActor
    func testDynamicType() throws {
        guard #available(iOS 17.0, *) else { throw XCTSkip("Requires trait overrides") }
        let app = XCUIApplication()
        app.launchArguments = ["-adaptive", "-test-type"]
        app.launch()
        defer { app.terminate() }
        let label = app.staticTexts.matching(NSPredicate(format: "label ENDSWITH %@", " 모드")).firstMatch
        let button = app.buttons["시스템"]
        XCTAssertTrue(label.waitForExistence(timeout: 4))
        let body = label.frame
        let action = button.frame
        app.buttons["기록 0개"].tap()
        app.swipeLeft()
        XCTAssertGreaterThan(label.frame.height, body.height + 2)
        XCTAssertGreaterThan(button.frame.width, action.width + 2)
        XCTAssertTrue(button.isHittable)
        XCTAssertTrue(app.buttons["기록 1개"].exists)
        app.swipeRight()
        XCTAssertEqual(label.frame.height, body.height, accuracy: 1)
        XCTAssertEqual(button.frame.width, action.width, accuracy: 1)
        app.terminate()

        app.launchArguments = ["-reading", "-test-type"]
        app.launch()
        let input = app.textFields["book-title"]
        let title = app.staticTexts["reading-title"]
        XCTAssertTrue(input.waitForExistence(timeout: 4))
        let initial = input.frame
        let heading = title.frame
        app.swipeLeft()
        XCTAssertGreaterThan(title.frame.height, heading.height + 2)
        XCTAssertGreaterThan(input.frame.height, initial.height + 2)
        XCTAssertEqual(input.value as? String, "여름의 책")
        app.swipeRight()
        XCTAssertEqual(input.frame.height, initial.height, accuracy: 1)
    }

    @MainActor
    func testAdaptive() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-adaptive", "-test-geometry"]
        app.launch()
        defer { app.terminate() }
        func orientation(_ label: String) -> XCUIElement {
            app.staticTexts.matching(NSPredicate(format: "label BEGINSWITH %@",label)).firstMatch
        }
        XCUIDevice.shared.orientation = .portrait
        defer { XCUIDevice.shared.orientation = .portrait }
        XCTAssertTrue(orientation("세로 ·").waitForExistence(timeout: 4))
        let dark = app.staticTexts["다크 모드"].exists
        app.buttons["기록 0개"].tap()
        app.buttons["반전"].tap()
        XCTAssertTrue(app.staticTexts[dark ? "라이트 모드" : "다크 모드"].waitForExistence(timeout: 3))
        app.buttons["시스템"].tap()
        XCTAssertTrue(app.staticTexts[dark ? "다크 모드" : "라이트 모드"].waitForExistence(timeout: 3))
        let window = landscapeHost(app)
        XCTAssertTrue(orientation("가로 ·").waitForExistence(timeout: 5))
        XCTAssertGreaterThan(window.frame.width, window.frame.height)
        XCTAssertTrue(app.buttons["기록 1개"].exists)
        if window.identifier != "test-pane" { XCUIDevice.shared.orientation = .portrait }
        if window.frame.width > window.frame.height { app.swipeRight() }
        XCTAssertTrue(orientation("세로 ·").waitForExistence(timeout: 5))
        XCTAssertGreaterThan(window.frame.height, window.frame.width)
    }

    @MainActor
    func testRegions() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-regions"]
        app.launch()
        defer { app.terminate() }
        XCTAssertTrue(app.staticTexts["하루 한 줄"].waitForExistence(timeout: 4))
        app.buttons["아침 · 공감 0"].tap()
        app.buttons["편집"].tap()
        let input = app.textFields.firstMatch
        XCTAssertTrue(input.waitForExistence(timeout: 2))
        app.buttons["예시"].tap()
        app.buttons["다른 장면"].tap()
        XCTAssertTrue(app.buttons["저녁 · 공감 0"].waitForExistence(timeout: 2))
        XCTAssertEqual(input.value as? String, "봄날의 산책")
        app.buttons["완료"].tap()
        XCTAssertFalse(input.exists)
        XCTAssertTrue(app.staticTexts["봄날의 산책"].exists)
        app.buttons["다른 장면"].tap()
        XCTAssertTrue(app.buttons["아침 · 공감 0"].exists)
        app.buttons["편집"].tap()
        XCTAssertEqual(input.value as? String, "봄날의 산책")
    }

    @MainActor
    func testMotion() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-motion"]
        app.launch()
        defer { app.terminate() }
        let card = app.buttons["추억 0"]
        XCTAssertTrue(card.waitForExistence(timeout: 4))
        let left = card.frame.midX
        app.buttons["이동"].tap()
        XCTAssertTrue(app.staticTexts["오른쪽"].waitForExistence(timeout: 3))
        XCTAssertEqual(card.frame.midX - left, 68, accuracy: 1.5)
        card.tap()
        XCTAssertTrue(app.buttons["추억 1"].exists)
        app.buttons["돌아오기"].tap()
        XCTAssertEqual(app.buttons["추억 1"].frame.midX, left, accuracy: 1.5)
        app.buttons["이동"].tap()
        app.buttons["처음"].tap()
        XCTAssertEqual(app.buttons["추억 1"].frame.midX, left, accuracy: 1.5)
    }

    @MainActor
    func testDock() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-dock", "-test-interrupt"]
        app.launch()
        defer { app.terminate() }
        let handle = app.staticTexts["책갈피"]
        XCTAssertTrue(handle.waitForExistence(timeout: 5))
        let initial = handle.frame.midX
        app.buttons["자동 이동"].tap()
        let stopped = app.staticTexts.matching(NSPredicate(format: "label BEGINSWITH %@", "멈춤 ·")).firstMatch
        XCTAssertTrue(stopped.waitForExistence(timeout: 4))
        guard let position = Double(stopped.label.components(separatedBy: " · ").last ?? "") else { return XCTFail(stopped.label) }
        XCTAssertLessThan(abs(position), 65)
        XCTAssertEqual(handle.frame.midX - initial, 74 + position, accuracy: 1.1)
        app.buttons["처음"].tap()
        XCTAssertEqual(handle.frame.midX, initial, accuracy: 1)
        let origin = handle.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        origin.press(forDuration: 0.12, thenDragTo: origin.withOffset(CGVector(dx: 132, dy: 0)))
        XCTAssertTrue(app.staticTexts["오른쪽 고정"].waitForExistence(timeout: 3))
        XCTAssertEqual(handle.frame.midX - initial, 148, accuracy: 1.1)
    }

    @MainActor
    func testReveal() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-reveal"]
        app.launch()
        defer { app.terminate() }
        let bar = app.staticTexts["오늘의 도구"]
        XCTAssertTrue(bar.waitForExistence(timeout: 4))
        let start = bar.frame.midX
        app.buttons["재생"].tap()
        XCTAssertTrue(app.staticTexts["완료 1"].waitForExistence(timeout: 5))
        XCTAssertEqual(bar.frame.midX - start, 14, accuracy: 1.1)
        app.buttons["절반"].tap()
        XCTAssertTrue(app.staticTexts["절반"].exists)
        XCTAssertGreaterThan(bar.frame.midX - start, 10)
        app.buttons["되감기"].tap()
        XCTAssertTrue(app.staticTexts["완료 2"].waitForExistence(timeout: 4))
        XCTAssertEqual(bar.frame.midX, start, accuracy: 1.1)
        app.buttons["절반"].tap()
        app.buttons["계속"].tap()
        XCTAssertTrue(app.staticTexts["완료 3"].waitForExistence(timeout: 5))
        app.buttons["취소"].tap()
        XCTAssertTrue(app.staticTexts["취소됨"].exists)
    }

    @MainActor
    func testFocus() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-focus"]
        app.launch()
        defer { app.terminate() }
        let jump = app.buttons["제목"]
        XCTAssertTrue(jump.waitForExistence(timeout: 5))
        jump.tap()
        let title = app.textFields.firstMatch
        title.typeText("abc")
        XCTAssertTrue(app.staticTexts["제목 3자 · 본문 0자"].waitForExistence(timeout: 3))
        app.buttons["본문"].tap()
        let area = app.textViews["내용"]
        XCTAssertTrue(app.staticTexts["제목 3자 · 본문 7자"].waitForExistence(timeout: 3))
        area.typeText("def")
        XCTAssertTrue(app.staticTexts["제목 3자 · 본문 3자"].waitForExistence(timeout: 3))
        XCTAssertEqual(area.value as? String,"def")
        app.buttons["완료"].tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForNonExistence(timeout: 4))
    }

    @MainActor
    func testProfile() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-profile"]
        app.launch()
        defer { app.terminate() }
        let title = app.staticTexts["시원과 지은이 함께 기록하는 아주 긴 이름의 여행 다이어리"]
        let settings = app.buttons["설정"]
        XCTAssertTrue(title.waitForExistence(timeout: 5))
        let initial = title.frame
        let edge = settings.frame
        XCTAssertEqual(initial.width,144,accuracy: 1)
        XCTAssertLessThanOrEqual(initial.maxX,edge.minX-8)
        app.buttons["크게 보기"].tap()
        XCTAssertTrue(app.buttons["한 줄로"].waitForExistence(timeout: 3))
        XCTAssertGreaterThan(title.frame.height,initial.height*1.5)
        XCTAssertEqual(title.frame.width,initial.width,accuracy: 1)
        XCTAssertEqual(settings.frame.minX,edge.minX,accuracy: 1)
        settings.tap()
        XCTAssertTrue(app.staticTexts["열기 1회"].waitForExistence(timeout: 3))
        app.buttons["한 줄로"].tap()
        XCTAssertEqual(title.frame.height,initial.height,accuracy: 1)
    }

    @MainActor
    func testCovers() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-covers"]
        app.launch()
        defer { app.terminate() }
        let pad = app.buttons["표지 바꾸기"]
        XCTAssertTrue(pad.waitForExistence(timeout: 5))
        let before = pad.frame
        XCTAssertEqual(before.width,252,accuracy: 1)
        XCTAssertEqual(before.height,112,accuracy: 1)
        check(pixel(pad, 20,56),[47,82,204,255])
        check(pixel(pad, 232,56),[124,56,171,255])
        pad.tap()
        XCTAssertTrue(app.staticTexts["초록 표지"].waitForExistence(timeout: 3))
        XCTAssertEqual(pad.frame,before)
        check(pixel(pad, 20,56),[18,119,101,255])
        check(pixel(pad, 232,56),[18,119,101,255])
        pad.tap()
        XCTAssertTrue(app.staticTexts["보라 표지"].waitForExistence(timeout: 3))
        check(pixel(pad, 20,56),[47,82,204,255])
    }

    @MainActor
    func testSwatches() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-swatches"]
        app.launch()
        defer { app.terminate() }
        let sea = app.buttons["바다"]
        let forest = app.buttons["숲"]
        let sunset = app.buttons["노을"]
        let save = app.buttons["저장"]
        XCTAssertTrue(sea.waitForExistence(timeout: 5))
        let left = app.windows.firstMatch.frame.midX - 134
        XCTAssertEqual(sea.frame.minX-left,22,accuracy:1)
        XCTAssertEqual(forest.frame.minX-left,98,accuracy:1)
        XCTAssertEqual(sunset.frame.minX-left,174,accuracy:1)
        XCTAssertEqual(save.frame.minX-left,162,accuracy:1)
        XCTAssertEqual(sea.frame.maxY,forest.frame.maxY,accuracy:1)
        XCTAssertEqual(sunset.frame.maxY,forest.frame.maxY,accuracy:1)
        XCTAssertEqual(save.frame.minY-sea.frame.maxY,23,accuracy:1)
        forest.tap()
        save.tap()
        XCTAssertTrue(app.staticTexts["숲 저장됨"].waitForExistence(timeout:3))
    }

    @MainActor
    func testSpacing() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-spacing"]
        app.launch()
        defer { app.terminate() }
        let tight = app.buttons["촘촘하게"]
        let roomy = app.buttons["여유롭게"]
        let title = app.staticTexts["오늘의 문장"]
        XCTAssertTrue(tight.waitForExistence(timeout:5))
        let first = title.frame.height
        let field = app.textFields.firstMatch
        func check(_ expanded:Bool) {
            XCTAssertEqual(tight.frame.width, expanded ? 104 : 124, accuracy: 1)
            XCTAssertEqual(roomy.frame.minX-tight.frame.maxX, expanded ? 16 : 0, accuracy: 1)
            XCTAssertEqual(field.value as? String, "산책을 마치고")
        }
        check(false)
        roomy.tap()
        XCTAssertTrue(app.staticTexts["7자 · 큰 글씨"].waitForExistence(timeout:3))
        check(true)
        XCTAssertGreaterThan(title.frame.height,first)
        tight.tap()
        XCTAssertTrue(app.staticTexts["7자 · 기본 글씨"].waitForExistence(timeout:3))
        check(false)
        XCTAssertEqual(title.frame.height,first,accuracy:1)
    }

    @MainActor
    func testWork() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-work"]
        app.launch()
        defer { app.terminate() }
        let sea = app.staticTexts["바다 · #A0B1CC"]
        let sun = app.staticTexts["노을 · #D69D75"]
        XCTAssertTrue(sea.waitForExistence(timeout:5))
        app.buttons["노을"].tap()
        XCTAssertTrue(sun.waitForExistence(timeout:4))
        app.buttons["바다"].tap()
        XCTAssertTrue(sea.waitForExistence(timeout:4))
    }

    @MainActor
    func testReading() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-reading"]
        app.launch()
        defer { app.terminate() }
        let input = app.textFields["book-title"]
        let action = app.buttons["book-action"]
        XCTAssertTrue(action.waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["reading-title"].exists)
        XCTAssertEqual(input.value as? String, "여름의 책")
        XCTAssertEqual(input.label, "책 제목")
        XCTAssertEqual(action.label, "여름의 책 저장")
        let status = app.staticTexts["book-status"]
        XCTAssertEqual(status.label, "목록에 없음")
        action.tap()
        // VoiceOver receives the book title as context while the
        // visible text stays short. Clearing the override restores it.
        XCTAssertEqual(status.label, "여름의 책, 목록에 저장됨")
        XCTAssertEqual(action.label, "여름의 책 삭제")
        action.tap()
        XCTAssertEqual(status.label, "목록에 없음")
        XCTAssertEqual(action.label, "여름의 책 저장")
    }

    @MainActor
    func testInboxUpdatesAfterDrag() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-inbox"]
        app.launch()
        defer { app.terminate() }

        // Leave the viewport between two rows using a real gesture over a
        // pressable. The message under the finger must not open on release.
        let anchor = app.buttons["message-1000002"]
        XCTAssertTrue(anchor.waitForExistence(timeout: 6))
        let before = anchor.frame.minY
        let origin = anchor.coordinate(withNormalizedOffset: CGVector(dx: 0.55, dy: 0.5))
        origin.press(forDuration: 0.05, thenDragTo: origin.withOffset(CGVector(dx: 0, dy: -87)),
                     withVelocity: .slow, thenHoldForDuration: 0.3)
        let position = anchor.frame.minY
        XCTAssertLessThan(position, before - 35)
        XCTAssertTrue(anchor.isHittable)
        XCTAssertFalse(app.buttons["돌아가기"].exists)

        let count = app.staticTexts["inbox-count"]
        for label in ["100,100개", "100,200개"] {
            app.buttons["이전 대화"].tap()
            let updated = XCTNSPredicateExpectation(predicate: NSPredicate(format: "label == %@", label), object: count)
            XCTAssertEqual(XCTWaiter.wait(for: [updated], timeout: 5), .completed)
            XCTAssertEqual(anchor.frame.minY, position, accuracy: 1)
            XCTAssertTrue(anchor.isHittable)
        }
        let title = anchor.label
        anchor.tap()
        let back = app.buttons["돌아가기"]
        XCTAssertTrue(back.waitForExistence(timeout: 4))
        back.tap()
        XCTAssertTrue(anchor.waitForExistence(timeout: 4))
        XCTAssertEqual(anchor.label, title)
        XCTAssertEqual(anchor.frame.minY, position, accuracy: 1)
    }

    @MainActor
    func testInbox() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-inbox"]
        app.launch()
        defer { app.terminate() }
        let count = app.staticTexts["inbox-count"]
        let editor = app.textFields["inbox-draft"]
        let item = app.buttons["message-1000001"]
        func tap(_ id:String) {
            let button = app.buttons[id]
            XCTAssertTrue(button.waitForExistence(timeout: 4), id)
            XCTAssertTrue(button.isHittable, id)
            button.tap()
        }
        func expect(_ label:String) {
            let predicate = NSPredicate(format:"label == %@",label)
            XCTAssertEqual(XCTWaiter.wait(for:[XCTNSPredicateExpectation(predicate:predicate,object:count)], timeout:5),.completed)
        }
        expect("100,000개")
        XCTAssertTrue(editor.waitForExistence(timeout: 5))
        editor.tap()
        editor.typeText("river27")
        XCTAssertTrue(item.isHittable)
        let anchor = item.frame.minY-editor.frame.minY
        tap("이전 대화")
        expect("100,100개")
        XCTAssertEqual(item.frame.minY-editor.frame.minY,anchor,accuracy:1)
        XCTAssertEqual(editor.value as? String,"river27")
        tap("message-1000001")
        tap("돌아가기")
        XCTAssertEqual(editor.value as? String,"river27")
        tap("message-1000001")
        tap("보관하기")
        tap("보관함")
        let saved = app.staticTexts["archive-line"]
        XCTAssertTrue(saved.waitForExistence(timeout:4))
        XCTAssertEqual(saved.label,"저녁 구름이 예쁘다")
        tap("대화")
        XCTAssertEqual(editor.value as? String,"river27")
        tap("전송")
        expect("100,101개")
        let sent = app.buttons["message-1100000"]
        XCTAssertTrue(sent.waitForExistence(timeout:4))
        XCTAssertTrue(sent.isHittable)
        XCTAssertTrue(sent.label.contains("river27"))
        XCTAssertFalse(app.buttons["전송"].isEnabled)
    }

    @MainActor
    func testLookup() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-lookup"]
        app.launch()
        defer { app.terminate() }
        let result=app.staticTexts["lookup-result"]
        let saved=app.staticTexts["lookup-saved"]
        let add=app.buttons["목록에 담기"]
        func expect(_ text:String, _ node:XCUIElement) {
            let ready=XCTNSPredicateExpectation(predicate:NSPredicate(format:"label == %@",text),object:node)
            XCTAssertEqual(XCTWaiter.wait(for:[ready],timeout:5),.completed)
        }
        expect("봄을 기다리며", result)
        app.buttons["여름"].tap()
        app.buttons["가을"].tap()
        expect("가을의 문장",result)
        add.tap()
        expect("가을의 문장 · 1회",saved)
    }

    @MainActor
    func testNotes() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-notes"]
        app.launch()
        defer { app.terminate() }
        let area = app.textViews["오늘의 메모"]
        XCTAssertTrue(area.waitForExistence(timeout: 5))
        XCTAssertEqual(area.frame.height, 124, accuracy: 0.5)
        area.tap()
        area.typeText("one\ntwo")
        XCTAssertTrue(app.staticTexts["2줄 · 7자"].waitForExistence(timeout: 4))
        app.buttons["예시"].tap()
        XCTAssertTrue(app.staticTexts["2줄 · 6자"].waitForExistence(timeout: 4))
        XCTAssertEqual(area.value as? String, "오늘\n안녕🙂")
        app.buttons["비우기"].tap()
        XCTAssertTrue(app.staticTexts["1줄 · 0자"].waitForExistence(timeout: 4))
    }

    @MainActor
    func testLevels() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-levels"]
        app.launch()
        defer { app.terminate() }
        let toggle = app.switches["효과음 사용"]
        let slider = app.sliders["음량"]
        XCTAssertTrue(toggle.waitForExistence(timeout: 4))
        XCTAssertTrue(app.staticTexts["음량 35%"].exists)
        XCTAssertTrue(app.progressIndicators["현재 음량"].exists)
        slider.adjust(toNormalizedSliderPosition: 0.8)
        XCTAssertFalse(app.staticTexts["음량 35%"].exists)
        toggle.tap()
        XCTAssertTrue(app.staticTexts["음소거"].waitForExistence(timeout: 4))
        XCTAssertFalse(slider.isEnabled)
        app.buttons["초기화"].tap()
        XCTAssertTrue(app.staticTexts["음량 35%"].waitForExistence(timeout: 4))
        XCTAssertTrue(slider.isEnabled)
        XCTAssertEqual(toggle.value as? String, "1")
    }

    @MainActor
    func testGrid() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-grid"]
        app.launch()
        defer { app.terminate() }
        let a = app.buttons["기록 1"]
        XCTAssertTrue(a.waitForExistence(timeout: 4))
        let i = app.buttons["기록 9"]
        XCTAssertEqual(a.frame.width, 62, accuracy: 0.5)
        XCTAssertEqual(a.frame.height, 48, accuracy: 0.5)
        XCTAssertEqual(a.frame.minX, i.frame.minX, accuracy: 0.5)
        XCTAssertEqual(i.frame.minY - a.frame.minY, 108, accuracy: 0.5)
        i.tap()
        XCTAssertTrue(app.staticTexts["선택 9"].waitForExistence(timeout: 4))
    }

    @MainActor
    func testGallery() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-gallery"]
        app.launch()
        defer { app.terminate() }
        func pick(_ n: Int) {
            let tile = app.buttons["기록 \(n)"]
            XCTAssertTrue(tile.waitForExistence(timeout: 4))
            tile.tap()
            XCTAssertTrue(app.staticTexts["선택 \(n)"].waitForExistence(timeout: 4))
        }
        pick(1)
        app.buttons["끝"].tap()
        pick(100000)
        app.buttons["추가"].tap()
        pick(100003)
        pick(100001)
        app.buttons["처음"].tap()
        pick(2)
    }

    @MainActor
    func testPressingInRecycledRows() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-press-list"]
        app.launch()
        defer { app.terminate() }
        func pick(_ n: Int) {
            let row = app.buttons["기록 \(n)"]
            XCTAssertTrue(row.waitForExistence(timeout: 4))
            row.tap()
            XCTAssertTrue(app.staticTexts["선택 \(n)"].waitForExistence(timeout: 4))
        }
        pick(1)
        app.buttons["마지막"].tap()
        pick(1000)
        app.buttons["처음"].tap()
        pick(2)
    }

    @MainActor
    func testPressing() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-press"]
        app.launch()
        defer { app.terminate() }
        let card = app.buttons["오늘의 기록"]
        let last = app.buttons["작은 메모"]
        func status(_ count: Int) {
            XCTAssertTrue(app.staticTexts["실행 \(count)회"].waitForExistence(timeout: 4))
        }
        status(0)
        XCTAssertTrue(card.isHittable)
        XCTAssertGreaterThanOrEqual(card.frame.width,248)
        card.coordinate(withNormalizedOffset: CGVector(dx:0.12,dy:0.5)).tap()
        status(1)
        app.buttons["함께한 순간"].swipeUp()
        XCTAssertTrue(last.isHittable)
        status(1)
        last.tap()
        status(2)
        app.buttons["잠그기"].tap()
        XCTAssertFalse(last.isEnabled)
        last.swipeDown()
        XCTAssertTrue(card.isHittable)
        status(2)
        app.buttons["잠금 해제"].tap()
        card.tap()
        status(3)
    }

    @MainActor
    func testShortSwipeOverButton() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-scroll"]
        app.launch()
        defer { app.terminate() }
        let start = app.staticTexts["처음 · 0"]
        let bottom = app.staticTexts["끝 · 0"]
        XCTAssertTrue(start.waitForExistence(timeout: 5))
        // The button is 48pt high. A short, fast swipe can begin and
        // end inside its bounds before UIKit's normal touch delay ends.
        for _ in 0..<5 {
            app.buttons["화요일"].swipeUp()
            XCTAssertTrue(bottom.exists || bottom.waitForExistence(timeout: 3), app.debugDescription)
            XCTAssertTrue(app.buttons["저장"].isHittable)
            app.buttons["처음"].tap()
            XCTAssertTrue(start.exists || start.waitForExistence(timeout: 3), app.debugDescription)
        }
        app.buttons["화요일"].tap()
        XCTAssertTrue(app.staticTexts["처음 · 1"].waitForExistence(timeout: 3))
    }

    @MainActor
    func testScrolling() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-scroll"]
        app.launch()
        defer { app.terminate() }
        func status(_ expected: String) {
            XCTAssertTrue(app.staticTexts[expected].waitForExistence(timeout: 4))
        }
        status("처음 · 0")
        let row = app.buttons["월요일"]
        let stamp = app.buttons["도장"]
        let save = app.buttons["저장"]
        let start = row.frame
        let strip = app.scrollViews.allElementsBoundByIndex.first { abs($0.frame.height - 48) < 1 }
        XCTAssertNotNil(strip)
        strip!.swipeLeft()
        XCTAssertTrue(stamp.isHittable)
        XCTAssertEqual(row.frame.minY, start.minY, accuracy: 1)
        stamp.tap()
        status("처음 · 1")
        app.buttons["화요일"].swipeUp()
        status("끝 · 1")
        XCTAssertTrue(save.isHittable)
        save.tap()
        status("끝 · 11")
        app.buttons["처음"].tap()
        status("처음 · 11")
        XCTAssertTrue(stamp.isHittable)
        XCTAssertEqual(row.frame.minY, start.minY, accuracy: 1)
        app.buttons["끝"].tap()
        status("끝 · 11")
        XCTAssertTrue(save.isHittable)
    }

    @MainActor
    func testLayers() {
        let app = XCUIApplication()
        app.launchArguments = ["-layers"]
        app.launch()
        defer { app.terminate() }
        let base = app.buttons["처음으로"]
        let prev = app.buttons["이전 쪽"]
        let next = app.buttons["다음 쪽"]
        XCTAssertTrue(app.staticTexts["1 / 12쪽"].waitForExistence(timeout: 5))
        XCTAssertFalse(prev.isEnabled)
        XCTAssertEqual(base.frame.width, 240, accuracy: 1)
        XCTAssertEqual(base.frame.height, 144, accuracy: 1)
        XCTAssertEqual(base.frame.maxX - 12, next.frame.maxX, accuracy: 1)
        XCTAssertEqual(base.frame.minY + 6, next.frame.minY, accuracy: 1)
        XCTAssertEqual(base.frame.minX, prev.frame.minX, accuracy: 1)
        XCTAssertEqual(base.frame.maxY, prev.frame.maxY, accuracy: 1)
        for (button, page) in [(next, 2), (prev, 1), (next, 2), (base, 1)] {
            button.tap()
            XCTAssertTrue(app.staticTexts["\(page) / 12쪽"].waitForExistence(timeout: 3))
            XCTAssertEqual(prev.isEnabled, page != 1)
        }
        let move = app.buttons["옮기기"]
        let first = move.frame
        XCTAssertEqual(first.minX, base.frame.minX - 12 + 8.5, accuracy: 1)
        move.tap()
        XCTAssertEqual(move.frame.minX - first.minX, 159, accuracy: 1)
        XCTAssertEqual(move.frame.minY - first.minY, 4, accuracy: 1)
        move.tap()
        XCTAssertEqual(move.frame.minX, first.minX, accuracy: 1)
    }

    @MainActor
    func testLaunchFromScheme() throws {
        guard #available(iOS 16.4, *) else { throw XCTSkip("URL launch needs iOS 16.4") }
        let app = XCUIApplication()
        let springboard = XCUIApplication(bundleIdentifier: "com.apple.springboard")
        let prompt = springboard.alerts.containing(NSPredicate(format: "label CONTAINS %@", "RNKit Counter")).firstMatch
        // A previous manual open may have left the system confirmation up.
        if prompt.exists { prompt.buttons.element(boundBy: 1).tap() }
        app.terminate()
        app.open(try XCTUnwrap(URL(string: "rnkit-counter://open")))
        XCTAssertTrue(app.buttons.matching(identifier: "+").firstMatch.waitForExistence(timeout: 8))
        app.terminate()
    }

    @MainActor
    func testFields() {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
        let app = XCUIApplication()
        app.launchArguments = ["-fields"]
        app.launch()
        let draft = app.textFields.element(boundBy: 0)
        let code = app.textFields.element(boundBy: 1)
        XCTAssertTrue(draft.waitForExistence(timeout: 8))
        XCTAssertEqual(draft.placeholderValue, "메시지")
        XCTAssertEqual(code.placeholderValue, "숫자만")
        XCTAssertEqual(draft.frame.width, 220, accuracy: 1)
        XCTAssertEqual(draft.frame.height, 48, accuracy: 1)
        XCTAssertEqual(draft.frame.midX, code.frame.midX, accuracy: 1)
        XCTAssertEqual(code.frame.minY - draft.frame.minY, 94, accuracy: 2)
        XCTAssertEqual(code.frame.width, 220, accuracy: 1)
        XCTAssertEqual(code.frame.height, 48, accuracy: 1)
        print("RNKit fields", draft.frame, code.frame)
        draft.tap()
        draft.typeText("hello")
        XCTAssertTrue(app.staticTexts["hello"].waitForExistence(timeout: 3))
        code.tap()
        code.typeText("1x2")
        XCTAssertTrue(app.staticTexts["12"].waitForExistence(timeout: 3))
        XCTAssertEqual(code.value as? String, "12")
        let clear = app.buttons["Clear"]
        if app.keyboards.firstMatch.exists {
            XCTAssertLessThanOrEqual(clear.frame.maxY, app.keyboards.firstMatch.frame.minY + 1)
            let image = XCTAttachment(screenshot: app.screenshot())
            image.name = "RNKit-Fields-Keyboard"
            image.lifetime = .keepAlways
            add(image)
        }
        clear.tap()
        XCTAssertFalse(app.staticTexts["hello"].exists)
        XCTAssertFalse(app.staticTexts["12"].exists)
        app.terminate()
    }

    @MainActor
    func testButtonsRotationAndRelaunch() {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
        let app = XCUIApplication()
        app.launchArguments = ["-test-geometry"]
        app.launch()
        let plus = app.buttons.matching(identifier: "+").element(boundBy: 1)
        let minus = app.buttons.matching(identifier: "−").element(boundBy: 1)
        func expect(_ values: [String]) {
            XCTAssertEqual(app.staticTexts.allElementsBoundByIndex.map(\.label).filter { Int($0) != nil }, values)
        }
        func checkLayout() {
            let buttons = app.buttons.allElementsBoundByIndex.map(\.frame)
            guard buttons.count == 6 else { return XCTFail("Expected six buttons") }
            for row in 0..<3 {
                let left = buttons[2 * row]
                let right = buttons[2 * row + 1]
                for button in [left, right] {
                    XCTAssertEqual(button.width, 48, accuracy: 0.5)
                    XCTAssertEqual(button.height, 48, accuracy: 0.5)
                }
                // Two gaps and the label's declared alignment width.
                XCTAssertEqual(right.minX - left.maxX, 12 + 36 + 12, accuracy: 0.5)
                if row > 0 {
                    XCTAssertEqual(left.minY - buttons[2 * row - 2].maxY, 12, accuracy: 0.5)
                }
            }
        }
        XCTAssertTrue(plus.waitForExistence(timeout: 6))
        checkLayout()
        XCTAssertGreaterThan(app.windows.firstMatch.frame.height, app.windows.firstMatch.frame.width)
        expect(["0","0","0"])
        for _ in 0..<9 { plus.tap() }
        expect(["0","9","0"])
        let before = plus.frame
        plus.tap()
        expect(["0","10","0"])
        XCTAssertEqual(before, plus.frame)
        XCTAssertGreaterThanOrEqual(plus.frame.width, 44)
        XCTAssertGreaterThanOrEqual(plus.frame.height, 44)
        let surface = landscapeHost(app)
        defer { XCUIDevice.shared.orientation = .portrait }
        let landscape = XCTNSPredicateExpectation(predicate: NSPredicate { _, _ in
            let frame = surface.frame
            return frame.width > frame.height && minus.isHittable &&
                abs(plus.frame.midX + minus.frame.midX - 2 * frame.midX) < 4
        }, object: app)
        wait(for: [landscape], timeout: 8)
        expect(["0","10","0"])
        checkLayout()
        add(XCTAttachment(screenshot: app.screenshot()))
        minus.tap()
        expect(["0","9","0"])
        app.terminate()
        app.launch()
        XCTAssertTrue(plus.waitForExistence(timeout: 6))
        expect(["0","0","0"])
        app.buttons.matching(identifier: "+").element(boundBy: 2).tap()
        expect(["0","0","1"])
    }

    /// A UISwitch of UIKit itself in a screen of the kit, and the UILabel
    /// behind a label of the kit.
    @MainActor
    func testPlatformSwitch() {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
        let app = XCUIApplication()
        app.launchArguments = ["-switches", "-test-geometry"]
        app.launch()
        // with_native gave the label of the kit its identifier.
        let label = app.staticTexts["state"]
        let toggle = app.switches.firstMatch
        let reset = app.buttons["Reset"]
        XCTAssertTrue(label.waitForExistence(timeout: 6))
        func expect(_ text: String, _ on: Bool) {
            XCTAssertEqual(label.label, text)
            XCTAssertEqual(toggle.value as? String, on ? "1" : "0")
        }
        expect("Off", false)
        // The switch keeps the size UIKit gives it and sits in the row like a kit control.
        XCTAssertEqual(toggle.frame.minX - label.frame.maxX, 12, accuracy: 0.5)
        XCTAssertEqual(label.frame.width, 36, accuracy: 0.5)
        XCTAssertGreaterThan(toggle.frame.width, 44)
        // UIKit to state to the label.
        toggle.tap()
        expect("On", true)
        // State to UIKit.
        reset.tap()
        expect("Off", false)
        toggle.tap()
        expect("On", true)
        let surface = landscapeHost(app)
        defer { XCUIDevice.shared.orientation = .portrait }
        let landscape = XCTNSPredicateExpectation(predicate: NSPredicate { _, _ in
            let frame = surface.frame
            return frame.width > frame.height && toggle.isHittable
        }, object: app)
        wait(for: [landscape], timeout: 8)
        expect("On", true)
        toggle.tap()
        expect("Off", false)
        add(XCTAttachment(screenshot: app.screenshot()))
    }
}
