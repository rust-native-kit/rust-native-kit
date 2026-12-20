import AppKit
import ApplicationServices
import Foundation
import ScreenCaptureKit

private struct Plan: Decodable {
    struct Step: Decodable {
        let action: String
        let value: String
        let id: String?
        let measure: Measure?
        var field: Bool { action == "submit" || action == "fill" || action == "value" || action == "focused" || action == "unfocused" }
    }
    let steps: [Step]
}

private struct Reply: Encodable {
    let code: String
    let completed: Int
    let matches: Int?
    var measured: [Double] = []
    let version = ProcessInfo.processInfo.operatingSystemVersionString
    init(_ code: String, _ completed: Int, _ count: Int? = nil) {
        self.code = code
        self.completed = completed
        self.matches = count
    }
}

private func value(_ view: AXUIElement, _ name: String) -> CFTypeRef? {
    var result: CFTypeRef?
    guard AXUIElementCopyAttributeValue(view, name as CFString, &result) == .success else { return nil }
    return result
}

private func query(_ view: AXUIElement, for step: Plan.Step, depth: Int = 0) -> [AXUIElement] {
    guard depth < 64 else { return [] }
    let role = value(view, kAXRoleAttribute) as? String
    let named: Bool
    if step.measure != nil || step.action == "snapshot" || step.action == "scroll" {
        named = true
    } else if step.field {
        named = (role == kAXTextFieldRole || role == kAXTextAreaRole)
            && value(view, kAXSubroleAttribute) as? String != kAXSecureTextFieldSubrole
    } else if step.action == "text" {
        named = (role == kAXStaticTextRole || role == "AXHeading")
            && value(view, kAXValueAttribute) as? String == step.value
    } else {
        let label = (value(view, kAXDescriptionAttribute) as? String).flatMap { $0.isEmpty ? nil : $0 }
        let title = label ?? value(view, kAXTitleAttribute) as? String
        named = role == kAXButtonRole && title == step.value
    }
    let match = named && (step.id == nil || value(view, kAXIdentifierAttribute) as? String == step.id)
    // An identifier can also occur on a descendant. Refuse an ambiguous crop.
    if match && step.id == nil { return [view] }
    // A list can have hundreds of thousands of virtual children. Query
    // its visible rows before asking for the whole accessibility tree.
    let visible = role == kAXListRole
        ? value(view, kAXVisibleChildrenAttribute) as? [AXUIElement] : nil
    let children = visible ?? value(view, kAXChildrenAttribute) as? [AXUIElement] ?? []
    let nested = children.flatMap { query($0, for: step, depth: depth + 1) }
    // The OS exposes the window title as a static text child. Exclude
    // exactly that element from content queries. Repeated app labels must
    // still be reported as ambiguous, even when equal to the window title.
    if step.action == "text", role == kAXWindowRole, !nested.isEmpty,
       let title = value(view, kAXTitleUIElementAttribute) {
        return nested.filter { !CFEqual($0, title) }
    }
    return match ? [view] + nested : nested
}

// Change the native editor's selection so the delegate receives a real
// replacement, including when a bound field rejects or transforms the edit.
private func replace(_ hit: AXUIElement, with text: String) -> Bool {
    func set(_ name: String, _ newValue: CFTypeRef) -> Bool {
        AXUIElementSetAttributeValue(hit, name as CFString, newValue) == .success
    }
    guard set(kAXFocusedAttribute, kCFBooleanTrue),
          value(hit, kAXFocusedAttribute) as? Bool == true,
          let previous = value(hit, kAXValueAttribute) as? String else { return false }
    var range = CFRange(location: 0, length: previous.utf16.count)
    guard let selected = AXValueCreate(.cfRange, &range),
          set(kAXSelectedTextRangeAttribute, selected) else { return false }
    return set(kAXSelectedTextAttribute, text as CFString)
}

private func frame(_ view: AXUIElement) -> CGRect? {
    guard let position = value(view, kAXPositionAttribute), CFGetTypeID(position) == AXValueGetTypeID(),
          let bounds = value(view, kAXSizeAttribute), CFGetTypeID(bounds) == AXValueGetTypeID() else { return nil }
    var origin = CGPoint.zero
    var size = CGSize.zero
    guard AXValueGetValue(position as! AXValue, .cgPoint, &origin),
          AXValueGetValue(bounds as! AXValue, .cgSize, &size) else { return nil }
    return CGRect(origin: origin, size: size)
}

// Use a single desktop-independent window from the process we launched.
// Never fall back to capturing a display or requesting permissions.
@available(macOS 14.0, *)
@MainActor
private func capture(_ pid: pid_t, _ destination: URL, _ crop: CGRect?) async throws -> String? {
    guard CGPreflightScreenCaptureAccess() else { return "PERMISSION" }
    let shareable = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true)
    let windows = shareable.windows.filter {
        $0.owningApplication?.processID == pid && $0.windowLayer == 0 && !$0.frame.isEmpty
    }
    guard windows.count == 1 else { return "UNSUPPORTED" }
    let filter = SCContentFilter(desktopIndependentWindow: windows[0])
    let scale = CGFloat(filter.pointPixelScale)
    let config = SCStreamConfiguration()
    config.width = Int((filter.contentRect.width * scale).rounded())
    config.height = Int((filter.contentRect.height * scale).rounded())
    guard config.width > 0, config.height > 0, config.width <= 8192, config.height <= 8192,
          config.width * config.height <= 16 * 1024 * 1024 else { return "UNSUPPORTED" }
    config.ignoreShadowsSingleWindow = true
    config.showsCursor = false
    config.colorSpaceName = CGColorSpace.sRGB
    var image = try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: config)
    if let crop {
        let window = windows[0].frame
        guard !crop.isEmpty, window.contains(crop) else { return "UNSUPPORTED" }
        let pixels = crop.offsetBy(dx: -window.minX, dy: -window.minY)
            .applying(CGAffineTransform(scaleX: scale, y: scale)).integral
        guard let detail = image.cropping(to: pixels) else { return "UNSUPPORTED" }
        image = detail
    }
    guard let output = CGImageDestinationCreateWithURL(destination as CFURL, "public.png" as CFString, 1, nil) else {
        return "ENVIRONMENT"
    }
    CGImageDestinationAddImage(output, image, nil)
    return CGImageDestinationFinalize(output) ? nil : "ENVIRONMENT"
}

private func stop(_ process: Process) {
    if process.isRunning { process.terminate() }
    let limit = Date().addingTimeInterval(3)
    while process.isRunning && Date() < limit { Thread.sleep(forTimeInterval: 0.03) }
    if process.isRunning { kill(process.processIdentifier, SIGKILL) }
    process.waitUntilExit()
}

@MainActor
private func run(path: String, plan: Plan, directory: URL) async throws -> Reply {
    if plan.steps.contains(where: { $0.action == "snapshot" }) {
        // Swift command-line hosts have no NSApplication event loop by default.
        // Initialize the window session before using ScreenCaptureKit.
        NSApplication.shared.setActivationPolicy(.prohibited)
    }
    var measured: [Double] = []
    func reply(_ code: String, _ index: Int, _ count: Int? = nil) -> Reply {
        var result = Reply(code, index, count)
        result.measured = measured
        return result
    }
    guard AXIsProcessTrusted() else { return reply("PERMISSION", 0) }
    guard let url = Bundle(path: path)?.executableURL else { return reply("ENVIRONMENT", 0) }
    let process = Process()
    process.executableURL = url
    process.standardOutput = FileHandle.nullDevice
    process.standardError = FileHandle.nullDevice
    try process.run()
    defer { stop(process) }
    let app = AXUIElementCreateApplication(process.processIdentifier)
    AXUIElementSetMessagingTimeout(app, 3)
    for (index, step) in plan.steps.enumerated() {
        if step.action == "snapshot" {
            guard #available(macOS 14.0, *) else { return reply("UNSUPPORTED", index) }
            guard process.isRunning else { return reply("APP_EXITED", index) }
            let destination = directory.appendingPathComponent("capture-\(index).png")
            let limit = Date().addingTimeInterval(10)
            var crop: CGRect?
            while true {
                guard process.isRunning else { return reply("APP_EXITED", index) }
                let windows = value(app, kAXWindowsAttribute) as? [AXUIElement] ?? []
                let hits = step.id == nil ? windows : windows.flatMap { query($0, for: step) }
                if hits.count > 1 { return reply("AMBIGUOUS", index, hits.count) }
                if let hit = hits.first, let box = frame(hit), !box.isEmpty {
                    if step.id != nil { crop = box }
                    break
                }
                if Date() >= limit { return reply("MISSING", index, 0) }
                try await Task.sleep(nanoseconds: 50_000_000)
            }
            if let error = try await capture(process.processIdentifier, destination, crop) { return reply(error, index) }
            continue
        }
        let until = Date().addingTimeInterval(12)
        while true {
            if !process.isRunning { return reply("APP_EXITED", index) }
            let windows = value(app, kAXWindowsAttribute) as? [AXUIElement] ?? []
            let hits = windows.flatMap { query($0, for: step) }
            if hits.count > 1 { return reply("AMBIGUOUS", index, hits.count) }
            if let rule = step.measure {
                let other = Plan.Step(action: step.action, value: step.value, id: step.value, measure: rule)
                let anchors = step.value == step.id ? hits : windows.flatMap { query($0, for: other) }
                if anchors.count > 1 { return reply("AMBIGUOUS", index, anchors.count) }
                if let hit = hits.first, let anchor = anchors.first {
                    if let target = frame(hit),
                       let reference = step.value == step.id ? target : frame(anchor),
                       let actual = rule.distance(target, reference) {
                        if rule.accepts(actual) {
                            measured.append(actual)
                            break
                        }
                        if Date() >= until {
                            measured.append(actual)
                            return reply("LAYOUT", index, 1)
                        }
                    } else if Date() >= until { return reply("UNSUPPORTED", index, 1) }
                } else if Date() >= until { return reply("MISSING", index, 0) }
            } else if let hit = hits.first {
                if step.action == "text" { break }
                if step.action == "scroll" {
                    guard value(hit, kAXRoleAttribute) as? String == kAXScrollAreaRole else {
                        return reply("UNSUPPORTED", index, 1)
                    }
                    // The scroll area advertises page actions even on systems
                    // where invoking them fails. Its native scroller exposes
                    // the same controls as the regions beside the thumb.
                    let vertical = step.value == "up" || step.value == "down"
                    let axis = vertical ? kAXVerticalScrollBarAttribute : kAXHorizontalScrollBarAttribute
                    let forward = step.value == "down" || step.value == "right"
                    let role = forward ? kAXIncrementPageSubrole : kAXDecrementPageSubrole
                    guard let bar = value(hit, axis), CFGetTypeID(bar) == AXUIElementGetTypeID(),
                          let children = value(bar as! AXUIElement, kAXChildrenAttribute) as? [AXUIElement],
                          let page = children.first(where: { value($0, kAXSubroleAttribute) as? String == role })
                    else { return reply("UNSUPPORTED", index, 1) }
                    if AXUIElementPerformAction(page, kAXPressAction as CFString) != .success {
                        return reply("ACTION", index, 1)
                    }
                    break
                }
                let enabled = value(hit, kAXEnabledAttribute) as? Bool
                if step.action == "value" {
                    if value(hit, kAXValueAttribute) as? String == step.value { break }
                } else if step.action == "focused" || step.action == "unfocused" {
                    if value(hit, kAXFocusedAttribute) as? Bool == (step.action == "focused") { break }
                } else if step.action == "submit" {
                    // Only address the test process. Do not send a global
                    // keystroke if the field disappeared or lost focus.
                    if enabled != false && value(hit, kAXFocusedAttribute) as? Bool == true {
                        let pid = process.processIdentifier
                        var owner: pid_t = 0
                        guard AXUIElementGetPid(hit, &owner) == .success, owner == pid,
                              let down = CGEvent(keyboardEventSource: nil, virtualKey: 0x24, keyDown: true),
                              let up = CGEvent(keyboardEventSource: nil, virtualKey: 0x24, keyDown: false)
                        else { return reply("ACTION", index, 1) }
                        down.flags = []
                        up.flags = []
                        down.postToPid(pid)
                        up.postToPid(pid)
                        break
                    }
                } else if step.action == "fill" {
                    // An NSTextField may not have a field editor until it gains
                    // focus. Check that its value is writable first, then wait
                    // for the editor to expose the selection replacement action.
                    func writable(_ attribute: String) -> Bool {
                        var result = DarwinBoolean(false)
                        return AXUIElementIsAttributeSettable(hit, attribute as CFString, &result) == .success
                            && result.boolValue
                    }
                    if enabled != false, value(hit, kAXRoleAttribute) as? String == kAXTextFieldRole,
                       value(hit, kAXFocusedAttribute) as? Bool != true,
                       !writable(kAXSelectedTextAttribute), writable(kAXValueAttribute) {
                        _ = AXUIElementSetAttributeValue(hit, kAXFocusedAttribute as CFString, kCFBooleanTrue)
                    }
                    if enabled != false, writable(kAXSelectedTextAttribute) {
                        if step.value.contains("\n"), value(hit, kAXRoleAttribute) as? String != kAXTextAreaRole {
                            return reply("UNSUPPORTED", index, 1)
                        }
                        if !replace(hit, with: step.value) { return reply("ACTION", index, 1) }
                        break
                    }
                } else if enabled == (step.action != "disabled") {
                    if step.action == "press", AXUIElementPerformAction(hit, kAXPressAction as CFString) != .success {
                        return reply("ACTION", index, 1)
                    }
                    break
                }
            }
            if step.measure == nil && Date() >= until { return reply(hits.isEmpty ? "MISSING" : "STATE", index, hits.count) }
            try await Task.sleep(nanoseconds: 50_000_000)
        }
    }
    return reply("OK", plan.steps.count)
}

private let args = CommandLine.arguments
private let steps = try JSONDecoder().decode(Plan.self, from: Data(contentsOf: URL(fileURLWithPath: args[2])))
private let result = try await run(path: args[1], plan: steps, directory: URL(fileURLWithPath: args[3]).deletingLastPathComponent())
try JSONEncoder().encode(result).write(to: URL(fileURLWithPath: args[3]), options: .atomic)
