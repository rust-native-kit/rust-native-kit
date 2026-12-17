// Run in a signed-in macOS session with Accessibility permission.
import AppKit
import ApplicationServices
import Foundation

struct Failure: Error, CustomStringConvertible {
    let description: String
    init(_ text: String) { description = text }
}

func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success else { return nil }
    return value
}

func find(_ item: AXUIElement, _ text: String) -> AXUIElement? {
    if attribute(item, kAXTitleAttribute) as? String == text ||
        attribute(item, kAXValueAttribute) as? String == text { return item }
    for child in (attribute(item, kAXChildrenAttribute) as? [AXUIElement]) ?? [] {
        if let result = find(child, text) { return result }
    }
    return nil
}

func check(bundle: URL) throws {
    guard AXIsProcessTrusted() else { throw Failure("Accessibility permission required") }
    guard let executable = Bundle(url: bundle.resolvingSymlinksInPath())?.executableURL else { throw Failure("Missing executable") }
    let process = Process()
    process.executableURL = executable
    try process.run()
    defer { if process.isRunning { process.terminate() } }
    let app = AXUIElementCreateApplication(process.processIdentifier)
    func windows() -> [AXUIElement] {
        (attribute(app, kAXWindowsAttribute) as? [AXUIElement]) ?? []
    }
    func title(_ window: AXUIElement) -> String {
        attribute(window, kAXTitleAttribute) as? String ?? ""
    }
    func window(_ name: String) -> AXUIElement? {
        windows().first { title($0) == name }
    }
    func wait(_ what: String, for ready: () -> Bool) throws {
        let until = Date().addingTimeInterval(6)
        repeat {
            if ready() { return }
            Thread.sleep(forTimeInterval: 0.04)
        } while Date() < until && process.isRunning
        if !ready() { throw Failure("Expected \(what). Open windows \(windows().map(title))") }
    }
    func expect(_ name: String, _ label: String) throws {
        try wait("\(name) to display \(label)") { window(name).flatMap { find($0, label) } != nil }
    }
    func press(_ name: String, _ label: String) throws {
        try expect(name, label)
        guard let item = window(name).flatMap({ find($0, label) }),
              AXUIElementPerformAction(item, kAXPressAction as CFString) == .success else {
            throw Failure("Cannot press \(name) \(label)")
        }
    }
    func close(_ name: String) throws {
        guard let target = window(name), let button = attribute(target, kAXCloseButtonAttribute),
              CFGetTypeID(button) == AXUIElementGetTypeID(),
              AXUIElementPerformAction(button as! AXUIElement, kAXPressAction as CFString) == .success else {
            throw Failure("Cannot close \(name)")
        }
        try wait("\(name) to close") { window(name) == nil }
    }
    let home = "books"
    if CommandLine.arguments.last == "--sizing" {
        func resize(_ name: String, _ width: CGFloat, _ height: CGFloat) throws {
            guard let item = window(name) else { throw Failure("Missing window \(name)") }
            var size = CGSize(width: width, height: height)
            guard let value = AXValueCreate(.cgSize, &size),
                  AXUIElementSetAttributeValue(item, kAXSizeAttribute as CFString, value) == .success else {
                throw Failure("Could not resize \(name)")
            }
        }
        try expect(home, "680 x 460")
        try resize(home, 300, 200)
        try expect(home, "520 x 320")
        try resize(home, 840, 720)
        try expect(home, "760 x 560")
        try press(home, "Constrained")
        try expect("Flexible", "480 x 360")
        try resize("Flexible", 280, 140)
        try expect("Flexible", "360 x 240")
        try resize("Flexible", 740, 520)
        try expect("Flexible", "600 x 400")
        try expect(home, "760 x 560")
        try close("Flexible")
        try press(home, "Fixed")
        try expect("Locked", "396 x 296")
        var canResize = DarwinBoolean(false)
        guard let fixed = window("Locked"),
              AXUIElementIsAttributeSettable(fixed, kAXSizeAttribute as CFString, &canResize) == .success,
              !canResize.boolValue else { throw Failure("Locked window allows resizing") }
        try close("Locked")
        try close(home)
        try wait("clean exit after sizing") { !process.isRunning }
        guard process.terminationStatus == 0 else { throw Failure("Application failed to exit") }
        print("AppKit initial, minimum, maximum and fixed content sizes passed on three windows")
        return
    }
    try press(home, "Add page")
    try expect(home, "Pages 1")
    try press(home, "New window")
    try expect("Book 1", "Pages 0")
    try press("Book 1", "Read entry")
    try expect("Book 1", "Entry details")
    try expect(home, "Pages 1")
    try press(home, "Show latest")
    try expect(home, "Activated")
    try press(home, "Close latest")
    try wait("only the original") { windows().count == 1 }
    try press(home, "Show latest")
    try expect(home, "Already closed")

    try press(home, "New window")
    try expect("Book 2", "Pages 0")
    try press(home, "Read entry")
    try expect(home, "Entry details")
    try press("Book 2", "Add page")
    try expect("Book 2", "Pages 1")
    try close(home)
    try press("Book 2", "New window")
    try expect("Book 3", "Pages 0")
    try press("Book 3", "Read entry")
    try press("Book 3", "Back to book")
    try expect("Book 2", "Pages 1")
    try expect("Book 3", "Pages 0")
    try close("Book 3")
    try press("Book 2", "Close latest")
    try expect("Book 2", "Already closed")
    try close("Book 2")
    try wait("clean exit after closing the last window") { !process.isRunning }
    guard process.terminationStatus == 0 else { throw Failure("Process exit \(process.terminationStatus)") }
    print("AppKit independent windows, focus, navigation, stale actions, reopening and last close passed")
}

do {
    guard CommandLine.arguments.count == 2 || (CommandLine.arguments.count == 3 && CommandLine.arguments.last == "--sizing") else { throw Failure("Pass the books App.app path") }
    try check(bundle: URL(fileURLWithPath: CommandLine.arguments[1]))
} catch {
    FileHandle.standardError.write(Data("\(error)\n".utf8))
    exit(1)
}
