// Run with swift scripts/links/macos.swift /absolute/path/to/App.app
import AppKit
import ApplicationServices
import Foundation

struct Failure: Error, CustomStringConvertible {
    let description: String
    init(_ text: String) { description = text }
}

func value(_ item: AXUIElement, _ key: String) -> CFTypeRef? {
    var result: CFTypeRef?
    guard AXUIElementCopyAttributeValue(item, key as CFString, &result) == .success else { return nil }
    return result
}

func find(_ item: AXUIElement, _ label: String, depth: Int = 0) -> AXUIElement? {
    guard depth < 16 else { return nil }
    if value(item, kAXTitleAttribute) as? String == label || value(item, kAXValueAttribute) as? String == label {
        return item
    }
    for child in (value(item, kAXChildrenAttribute) as? [AXUIElement]) ?? [] {
        if let result = find(child, label, depth: depth + 1) { return result }
    }
    return nil
}

func check(_ path: String) throws {
    guard AXIsProcessTrusted() else { throw Failure("Accessibility permission required") }
    let bundle = URL(fileURLWithPath: path).resolvingSymlinksInPath()
    func current() -> NSRunningApplication? {
        NSRunningApplication.runningApplications(withBundleIdentifier: "dev.rnkit.routebook").first {
            $0.bundleURL?.resolvingSymlinksInPath() == bundle && !$0.isTerminated
        }
    }
    guard current() == nil else { throw Failure("This fixture is already running") }
    func open(_ link: String) throws {
        let command = Process()
        command.executableURL = URL(fileURLWithPath: "/usr/bin/open")
        command.arguments = ["-g", "-a", bundle.path, "rnkit-routebook://" + link]
        try command.run()
        command.waitUntilExit()
        guard command.terminationStatus == 0 else { throw Failure("Launch failed") }
    }
    let photo = "open/diary/42/%EB%B4%84"
    try open(photo)
    let until = Date().addingTimeInterval(8)
    while current() == nil && Date() < until { Thread.sleep(forTimeInterval: 0.1) }
    guard let running = current() else { throw Failure("Missing window") }
    defer { running.terminate() }
    let app = AXUIElementCreateApplication(running.processIdentifier)
    @discardableResult
    func expect(_ label: String) throws -> AXUIElement {
        let until = Date().addingTimeInterval(5)
        repeat {
            if let element = find(app, label) { return element }
            Thread.sleep(forTimeInterval: 0.05)
        } while Date() < until && !running.isTerminated
        throw Failure("Expected \(label) in the original process")
    }
    func press(_ label: String) throws {
        guard AXUIElementPerformAction(try expect(label), kAXPressAction as CFString) == .success else {
            throw Failure("Could not press \(label)")
        }
    }
    try expect("봄 산책")
    try open("open/chat")
    try expect("Chat list")
    try press("Diary")
    try expect("봄 산책")
    for link in [photo, "invalid/chat", "open/diary%2F42", "open/denied"] {
        try open(link)
        Thread.sleep(forTimeInterval: 0.18)
        try expect("봄 산책")
    }
    try press("Close photo")
    try expect("Entry 42")
    try press("Close entry")
    try expect("Diary list")
    try open("open/diary/42")
    try expect("Entry 42")
    print("macOS cold link, warm links, preserved tab, refusals and two Back actions passed")
}

do {
    guard CommandLine.arguments.count == 2 else { throw Failure("Pass a Route Book App.app path") }
    try check(CommandLine.arguments[1])
} catch {
    FileHandle.standardError.write(Data("\(error)\n".utf8))
    exit(1)
}
