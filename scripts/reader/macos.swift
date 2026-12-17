// Run with swift scripts/reader/macos.swift <path/to/App.app>.
import AppKit
import ApplicationServices
import Foundation

struct Failure: Error, CustomStringConvertible {
    var description: String
    init(_ text: String) { description = text }
}

func value(_ element: AXUIElement, _ attribute: String) -> CFTypeRef? {
    var result: CFTypeRef?
    guard AXUIElementCopyAttributeValue(element, attribute as CFString, &result) == .success
        else { return nil }
    return result
}

func views(in container: AXUIElement, depth: Int = 0) -> [AXUIElement] {
    guard depth < 12 else { return [] }
    let children = value(container, kAXChildrenAttribute) as? [AXUIElement] ?? []
    return [container] + children.flatMap { views(in: $0, depth: depth + 1) }
}

func waitForPage(in app: AXUIElement, process: Process, page: Int, forward: Bool) throws -> AXUIElement {
    let end = Date().addingTimeInterval(10)
    var seen = [String]()
    repeat {
        guard process.isRunning else { throw Failure("Reader exited on page \(page)") }
        let windows = value(app, kAXWindowsAttribute) as? [AXUIElement] ?? []
        let controls = windows.flatMap { views(in: $0) }
        let buttons = controls.filter { value($0, kAXRoleAttribute) as? String == kAXButtonRole }
        func button(_ name: String) -> AXUIElement? {
            buttons.first { value($0, kAXTitleAttribute) as? String == name }
        }
        if let previous = button("Previous page"), let next = button("Next page"),
           controls.contains(where: { value($0, kAXValueAttribute) as? String == "\(page) / 12" }),
           value(previous, kAXEnabledAttribute) as? Bool == (page > 1),
           value(next, kAXEnabledAttribute) as? Bool == (page < 12) {
            return forward ? next : previous
        }
        seen = controls.map { element in
            [kAXRoleAttribute, kAXTitleAttribute, kAXValueAttribute].compactMap {
                value(element, $0) as? String
            }.joined(separator: " ")
        }
        Thread.sleep(forTimeInterval: 0.05)
    } while Date() < end
    throw Failure("Expected page \(page), last view \(seen)")
}

func check(_ directory: String) throws {
    guard AXIsProcessTrusted() else { throw Failure("Accessibility permission required for this test") }
    let reader = Process()
    guard let executable = Bundle(path: directory)?.executableURL else {
        throw Failure("No reader executable in \(directory)")
    }
    reader.executableURL = executable
    try reader.run()
    defer {
        if reader.isRunning { reader.terminate() }
        reader.waitUntilExit()
    }
    let app = AXUIElementCreateApplication(reader.processIdentifier)
    for step in 0..<22 {
        let forward = step < 11
        let page = forward ? step + 1 : 23 - step
        let button = try waitForPage(in: app, process: reader, page: page, forward: forward)
        guard AXUIElementPerformAction(button, kAXPressAction as CFString) == .success else {
            throw Failure("Could not press a button on page \(page)")
        }
    }
    _ = try waitForPage(in: app, process: reader, page: 1, forward: true)
    print("Reader passed, all 22 AX presses and both disabled states")
}

do {
    guard CommandLine.arguments.count == 2 else { throw Failure("Pass the generated App.app path") }
    try check(CommandLine.arguments[1])
} catch {
    FileHandle.standardError.write(Data("\(error)\n".utf8))
    exit(1)
}
