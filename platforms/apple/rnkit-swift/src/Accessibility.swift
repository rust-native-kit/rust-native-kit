#if os(macOS)
import AppKit
typealias AccessibleView = NSView
#else
import UIKit
typealias AccessibleView = UIView
#endif

// Some hosts wrap the native control to supply layout or intrinsic size.
// Labels and identifiers belong on the control that owns the actions.
@MainActor protocol AccessibleContainer: AnyObject {
    var accessibleControl: AccessibleView { get }
}

private func decode(_ bytes: UnsafePointer<UInt8>?, _ length: Int) -> String? {
    guard let bytes else { return nil }
    return String(decoding: UnsafeBufferPointer(start: bytes, count: length), as: UTF8.self)
}

@MainActor @_cdecl("rnkit_accessibility")
public func describeControl(
    _ raw: UnsafeMutableRawPointer, _ level: UInt8,
    _ label: UnsafePointer<UInt8>?, _ labelLength: Int,
    _ hint: UnsafePointer<UInt8>?, _ hintLength: Int,
    _ identifier: UnsafePointer<UInt8>?, _ identifierLength: Int
) {
    let native = Unmanaged<AccessibleView>.fromOpaque(raw).takeUnretainedValue()
    #if os(macOS)
    // The accessible text editor lives inside its native scroll container.
    let view: NSView = (native as? AccessibleContainer)?.accessibleControl
        ?? ((native as? NSScrollView)?.documentView as? NSTextView)
        ?? native
    if let value = decode(label, labelLength) { view.setAccessibilityLabel(value.isEmpty ? nil : value) }
    if let value = decode(hint, hintLength) { view.setAccessibilityHelp(value.isEmpty ? nil : value) }
    if let value = decode(identifier, identifierLength) { view.setAccessibilityIdentifier(value) }
    if #available(macOS 26.0, *), level > 0 {
        #if compiler(>=6.2)
        view.setAccessibilityRole(.headingRole)
        #else
        view.setAccessibilityRole(NSAccessibility.Role(rawValue: "AXHeading"))
        #endif
    }
    #else
    let view = (native as? AccessibleContainer)?.accessibleControl ?? native
    if let value = decode(label, labelLength) { view.accessibilityLabel = value.isEmpty ? nil : value }
    if let value = decode(hint, hintLength) { view.accessibilityHint = value.isEmpty ? nil : value }
    if let value = decode(identifier, identifierLength) { view.accessibilityIdentifier = value }
    if level > 0 { view.accessibilityTraits.insert(.header) }
    #endif
}
