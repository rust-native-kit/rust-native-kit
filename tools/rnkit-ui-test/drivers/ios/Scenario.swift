import XCTest
import UIKit

private struct Plan: Decodable {
    let app: String
    let output: String
    let steps: [Step]
    struct Step: Decodable {
        let action: String
        let value: String
        let id: String?
        let measure: Measure?
        var field: Bool { action == "submit" || action == "fill" || action == "value" || action == "focused" || action == "unfocused" }
    }
}

private struct Reply: Encodable {
    let code: String
    let completed: Int
    let matches: Int?
    let version: String
    let measured: [Double]
}

// UIKit can expose an iPad tab as both a button and a child button.
// Coalesce only that nested pair. Two siblings with the same label, even
// at identical coordinates, must still fail the test as ambiguous.
@MainActor
private func nestedButton(_ hits: XCUIElementQuery) -> XCUIElement? {
    let pair = hits.allElementsBoundByIndex
    guard pair.count == 2 else { return nil }
    let outer = pair[0], inner = pair[1]
    guard outer.elementType == .button, inner.elementType == .button,
          !outer.frame.isEmpty, outer.frame == inner.frame,
          outer.identifier == inner.identifier, outer.label == inner.label,
          outer.isEnabled == inner.isEnabled, outer.isSelected == inner.isSelected else {
        return nil
    }
    let children = outer.children(matching: .button)
    guard children.count == 1 else { return nil }
    let child = children.element
    guard child.label == inner.label, child.identifier == inner.identifier,
          child.frame == inner.frame else { return nil }
    return child
}

final class Scenario: XCTestCase {
    @MainActor
    func testScenario() throws {
        continueAfterFailure = false
        let url = try XCTUnwrap(Bundle(for: Scenario.self).url(forResource: "request", withExtension: "json"))
        let plan = try JSONDecoder().decode(Plan.self, from: Data(contentsOf: url))
        let folder = try XCTUnwrap(FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask).first)
        let destination = folder.appendingPathComponent(plan.output)
        let app = XCUIApplication(bundleIdentifier: plan.app)
        var measured: [Double] = []
        func save(_ code: String, _ index: Int, _ matches: Int? = nil) throws {
            let data = Reply(code: code, completed: index, matches: matches, version: UIDevice.current.systemVersion, measured: measured)
            try JSONEncoder().encode(data).write(to: destination, options: .atomic)
        }
        app.launch()
        let original = XCUIDevice.shared.orientation
        defer {
            app.terminate()
            if plan.steps.contains(where: { $0.action == "rotate" }) && original != .unknown {
                XCUIDevice.shared.orientation = original
            }
        }
        for (index, step) in plan.steps.enumerated() {
            if step.action == "rotate" {
                let target: UIDeviceOrientation = step.value == "portrait" ? .portrait :
                    (step.value == "left" ? .landscapeLeft : .landscapeRight)
                XCUIDevice.shared.orientation = target
                let until = Date().addingTimeInterval(8)
                while XCUIDevice.shared.orientation != target || (app.frame.width > app.frame.height) != target.isLandscape {
                    if Date() >= until { return try save("STATE", index) }
                    RunLoop.current.run(until: Date().addingTimeInterval(0.05))
                }
                continue
            }
            if step.action == "snapshot" {
                guard app.state == .runningForeground, app.windows.count == 1,
                      app.keyboards.count == 0, app.alerts.count == 0 else {
                    return try save("UNSUPPORTED", index)
                }
                let file = folder.appendingPathComponent("\(plan.output)-\(index).png")
                var subject = app.windows.element
                if let id = step.id {
                    let hits = app.descendants(matching: .any).matching(NSPredicate(format: "identifier == %@", id))
                    guard hits.firstMatch.waitForExistence(timeout: 10) else { return try save("MISSING", index, 0) }
                    let matches = hits.count
                    guard matches == 1 else { return try save(matches > 1 ? "AMBIGUOUS" : "MISSING", index, matches) }
                    subject = hits.element
                    guard !subject.frame.isEmpty && app.windows.element.frame.contains(subject.frame) else {
                        return try save("UNSUPPORTED", index)
                    }
                }
                try subject.screenshot().pngRepresentation.write(to: file, options: .atomic)
                continue
            }
            let until = Date().addingTimeInterval(12)
            while true {
                if app.state == .notRunning { return try save("APP_EXITED", index) }
                var hits: XCUIElementQuery
                if step.measure != nil || step.action == "scroll" || step.action == "abovekeyboard" {
                    hits = app.descendants(matching: .any)
                } else if step.field {
                    hits = app.descendants(matching: .any).matching(NSPredicate(
                        format: "elementType IN %@", [XCUIElement.ElementType.textField.rawValue,
                                                       XCUIElement.ElementType.textView.rawValue]))
                } else {
                    let controls = step.action == "text" ? app.staticTexts : app.buttons
                    hits = controls.matching(NSPredicate(format: "label == %@", step.value))
                }
                if let id = step.id {
                    hits = hits.matching(NSPredicate(format: "identifier == %@", id))
                }
                let matches = hits.count
                let button = matches == 2 && ["press", "tap", "enabled", "disabled"].contains(step.action)
                    ? nestedButton(hits) : nil
                let count = button == nil ? matches : 1
                if count > 1 { return try save("AMBIGUOUS", index, count) }
                if let rule = step.measure {
                    let anchors = step.id == step.value ? hits : app.descendants(matching: .any)
                        .matching(NSPredicate(format: "identifier == %@", step.value))
                    let anchorCount = step.id == step.value ? count : anchors.count
                    if anchorCount > 1 { return try save("AMBIGUOUS", index, anchorCount) }
                    if count == 1 && anchorCount == 1 {
                        let target = hits.element.frame
                        let anchor = step.id == step.value ? target : anchors.element.frame
                        guard let actual = rule.distance(target, anchor) else {
                            return try save("UNSUPPORTED", index, 1)
                        }
                        if rule.accepts(actual) {
                            measured.append(actual)
                            break
                        }
                        if Date() >= until {
                            measured.append(actual)
                            return try save("LAYOUT", index, 1)
                        }
                    } else if Date() >= until { return try save("MISSING", index, 0) }
                } else if count == 1 {
                    let view = button ?? hits.element
                    if step.action == "text" { break }
                    if step.action == "abovekeyboard" {
                        let keyboard = app.keyboards.firstMatch
                        if keyboard.exists && !keyboard.frame.isEmpty && !view.frame.isEmpty &&
                            app.frame.contains(view.frame) && view.frame.maxY <= keyboard.frame.minY + 1 {
                            break
                        }
                    } else if step.action == "tap" {
                        if view.isEnabled && view.isHittable {
                            view.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
                            break
                        }
                    } else if step.action == "scroll" {
                        guard [.collectionView, .table, .scrollView, .textView].contains(view.elementType) else {
                            return try save("UNSUPPORTED", index, count)
                        }
                        if view.isHittable && view.isEnabled {
                            // Move the finger opposite the requested change in content.
                            switch step.value {
                            case "down": view.swipeUp(velocity: .slow)
                            case "up": view.swipeDown(velocity: .slow)
                            case "right": view.swipeLeft(velocity: .slow)
                            case "left": view.swipeRight(velocity: .slow)
                            default: return try save("UNSUPPORTED", index, count)
                            }
                            break
                        }
                    } else if step.action == "value" {
                        let value = view.value as? String ?? ""
                        // UIKit can report an empty UITextField and one
                        // containing its literal hint identically. Never turn
                        // that ambiguity into a successful value assertion.
                        if !value.isEmpty, value == view.placeholderValue,
                           step.value.isEmpty || step.value == value {
                            return try save("UNSUPPORTED", index, count)
                        }
                        if value == step.value { break }
                    } else if step.action == "focused" || step.action == "unfocused" || step.action == "submit" {
                        // UI focus and keyboard focus differ on iOS. This
                        // XCTest predicate is optional and runner-only.
                        guard view.responds(to: NSSelectorFromString("hasKeyboardFocus")) else {
                            return try save("UNSUPPORTED", index, count)
                        }
                        if view.value(forKey: "hasKeyboardFocus") as? Bool == (step.action != "unfocused") {
                            if step.action == "submit" { view.typeText("\n") }
                            break
                        }
                    } else if step.action == "fill" {
                        if view.isEnabled && view.isHittable {
                            if step.value.contains("\n"), view.elementType != .textView {
                                return try save("UNSUPPORTED", index, count)
                            }
                            view.tap()
                            view.typeKey("a", modifierFlags: .command)
                            view.typeText(step.value.isEmpty ? XCUIKeyboardKey.delete.rawValue : step.value)
                            break
                        }
                    } else if view.isEnabled == (step.action != "disabled") {
                        if step.action != "press" { break }
                        if view.isHittable { view.tap(); break }
                    }
                }
                if step.measure == nil && Date() >= until { return try save(count == 0 ? "MISSING" : "STATE", index, count) }
                RunLoop.current.run(until: Date().addingTimeInterval(0.05))
            }
        }
        try save("OK", plan.steps.count)
    }
}
