public typealias PressReport = @convention(c) (UInt64, UInt8) -> Void

#if os(macOS)
import AppKit
typealias ContentView = NSView

// NSButton keeps keyboard activation, accessibility and native mouse tracking.
// Its title, bezel and cell drawing are replaced by the declared content.
private final class ActionSurface: NSButton {
    var token: UInt64 = 0
    var report: PressReport?
    var observe = false
    var styled = false
    private var area: NSTrackingArea?
    /// Space around the title, inside the press area.
    var pad = NSEdgeInsetsZero { didSet { invalidateIntrinsicContentSize(); needsDisplay = true } }
    private var label: NSAttributedString {
        let style = NSMutableParagraphStyle()
        style.alignment = .center
        style.lineBreakMode = .byTruncatingTail
        return NSAttributedString(string: title, attributes: [
            .font: font ?? NSFont.systemFont(ofSize: 17),
            .foregroundColor: ink ?? .textColor, .paragraphStyle: style,
        ])
    }
    override var intrinsicContentSize: NSSize {
        guard styled else { return NSSize(width: NSView.noIntrinsicMetric, height: NSView.noIntrinsicMetric) }
        let size = label.size()
        return NSSize(width: ceil(size.width) + pad.left + pad.right, height: ceil(size.height) + pad.top + pad.bottom)
    }
    var ink: NSColor?
    var customFill = false
    override func draw(_ dirtyRect: NSRect) {
        guard styled else { return }
        let text = label
        let height = ceil(text.size().height)
        let box = NSRect(x: pad.left, y: 0, width: max(0, bounds.width - pad.left - pad.right), height: bounds.height)
        let middle = isFlipped ? pad.top + (bounds.height - pad.top - pad.bottom) / 2
            : pad.bottom + (bounds.height - pad.top - pad.bottom) / 2
        text.draw(in: NSRect(x: box.minX, y: round(middle - height / 2), width: box.width, height: height))
    }
    override func hitTest(_ point: NSPoint) -> NSView? {
        super.hitTest(point) == nil ? nil : self
    }
    func setup() {
        title = ""
        isBordered = false
        if styled { font = NSFont.systemFont(ofSize: 17) }
        setButtonType(.momentaryChange)
        target = self
        action = #selector(activate)
        // Custom cell drawing and the absent bezel can make AppKit skip an
        // otherwise visible button when it flattens the accessibility tree.
        setAccessibilityElement(true)
        setAccessibilityRole(.button)
        setAccessibilityChildren([])
        if observe { updateTrackingAreas() }
    }
    @objc private func activate() {
        Pressed.view = self
        if isEnabled { report?(token, 0) }
    }
    override func mouseDown(with event: NSEvent) {
        if isEnabled && observe { report?(token, 1) }
        defer { if observe { report?(token, 2) } }
        super.mouseDown(with: event)
    }
    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        guard observe else { return }
        if let old = area { removeTrackingArea(old) }
        let tracking = NSTrackingArea(rect: .zero, options: [.mouseEnteredAndExited, .activeInKeyWindow, .inVisibleRect],
                                      owner: self, userInfo: nil)
        addTrackingArea(tracking)
        area = tracking
    }
    override func mouseEntered(with event: NSEvent) {
        super.mouseEntered(with: event)
        if observe { report?(token, 3) }
    }
    override func mouseExited(with event: NSEvent) {
        super.mouseExited(with: event)
        if observe { report?(token, 4) }
    }
    override func becomeFirstResponder() -> Bool {
        let accepted = super.becomeFirstResponder()
        if accepted && observe { report?(token, 5) }
        return accepted
    }
    override func resignFirstResponder() -> Bool {
        let accepted = super.resignFirstResponder()
        if accepted && observe { report?(token, 6) }
        return accepted
    }
    override func keyDown(with event: NSEvent) {
        guard isEnabled && [36,49,76].contains(event.keyCode) &&
              event.modifierFlags.intersection([.control,.option,.command]).isEmpty else {
            super.keyDown(with: event)
            return
        }
        guard !event.isARepeat else { return }
        if observe { report?(token, 1) }
        performClick(nil)
        if observe { report?(token, 2) }
    }
}
#else
import UIKit
typealias ContentView = UIView

@MainActor private enum Feedback {
    static let selection = UISelectionFeedbackGenerator()
    static let light = UIImpactFeedbackGenerator(style: .light)
}

@MainActor @_cdecl("rnkit_press_feedback")
public func pressFeedback(_ selection: Bool) {
    if selection { Feedback.selection.selectionChanged() }
    else { Feedback.light.impactOccurred() }
}

private final class ActionSurface: UIButton {
    var token: UInt64 = 0
    var report: PressReport?
    var observe = false
    var styled = false
    override var intrinsicContentSize: CGSize {
        styled ? super.intrinsicContentSize : CGSize(width: UIView.noIntrinsicMetric, height: UIView.noIntrinsicMetric)
    }
    func setup() {
        if styled, let label = titleLabel {
            label.font = UIFontMetrics.default.scaledFont(for: .systemFont(ofSize: 17))
            label.adjustsFontForContentSizeCategory = true
            setTitleColor(.label, for: .normal)
            // UIKit replaces insets of exactly zero with its own.
            contentEdgeInsets = UIEdgeInsets(top: 0.01, left: 0.01, bottom: 0.01, right: 0.01)
        }
        isAccessibilityElement = true
        addTarget(self, action: #selector(activate), for: .primaryActionTriggered)
        if observe { addGestureRecognizer(UIHoverGestureRecognizer(target: self, action: #selector(hover))) }
    }
    @objc private func activate() {
        Pressed.view = self
        if isEnabled { report?(token, 0) }
    }
    override var isHighlighted: Bool {
        didSet { if observe && oldValue != isHighlighted { report?(token, isHighlighted ? 1 : 2) } }
    }
    @objc private func hover(_ gesture: UIHoverGestureRecognizer) {
        switch gesture.state {
        case .began: report?(token, 3)
        case .ended, .cancelled, .failed: report?(token, 4)
        default: break
        }
    }
    override func didUpdateFocus(in context: UIFocusUpdateContext, with coordinator: UIFocusAnimationCoordinator) {
        super.didUpdateFocus(in: context, with: coordinator)
        if observe { report?(token, isFocused ? 5 : 6) }
    }
}
#endif

@_cdecl("rnkit_press_create")
public func createPress(_ token: UInt64, _ observe: Bool, _ styled: Bool, _ report: PressReport?) -> UnsafeMutableRawPointer {
    let control = ActionSurface(frame: .zero)
    control.token = token
    control.observe = observe
    control.styled = styled
    control.report = report
    control.setup()
    return Unmanaged.passRetained(control).toOpaque()
}

/// The control that the user pressed last. Menus open next to it.
@MainActor enum Pressed {
    static weak var view: ContentView?
}

#if os(iOS)
@MainActor private final class PressWatcher: NSObject {
    static let shared = PressWatcher()
    @objc func pressed(_ control: UIControl) { Pressed.view = control }
}
/// A plain button reports to Rust directly. Remember it as well.
@MainActor @_cdecl("rnkit_press_watch")
public func watchPress(_ raw: UnsafeMutableRawPointer) {
    let control = Unmanaged<UIControl>.fromOpaque(raw).takeUnretainedValue()
    control.addTarget(PressWatcher.shared, action: #selector(PressWatcher.pressed), for: [.touchDown, .primaryActionTriggered])
}
@_cdecl("rnkit_press_rebind")
public func rebindPress(_ raw: UnsafeMutableRawPointer, _ token: UInt64) {
    let control = Unmanaged<ActionSurface>.fromOpaque(raw).takeUnretainedValue()
    control.token = token
}
#endif

@_cdecl("rnkit_press_attach")
public func attachPress(_ raw: UnsafeMutableRawPointer, _ content: UnsafeMutableRawPointer, _ width: Bool, _ height: Bool) {
    let control = Unmanaged<ActionSurface>.fromOpaque(raw).takeUnretainedValue()
    let child = Unmanaged<ContentView>.fromOpaque(content).takeUnretainedValue()
    #if !os(macOS)
    child.isUserInteractionEnabled = false
    child.accessibilityElementsHidden = true
    #endif
    control.addSubview(child)
    NSLayoutConstraint.activate([
        child.centerXAnchor.constraint(equalTo: control.centerXAnchor),
        child.centerYAnchor.constraint(equalTo: control.centerYAnchor),
        control.widthAnchor.constraint(greaterThanOrEqualTo: child.widthAnchor),
        control.heightAnchor.constraint(greaterThanOrEqualTo: child.heightAnchor),
    ])
    for constraint in [control.widthAnchor.constraint(equalTo: child.widthAnchor),
                       control.heightAnchor.constraint(equalTo: child.heightAnchor)] {
        constraint.priority = .defaultLow
        constraint.isActive = true
    }
    // Content that asks to fill takes the size that the press area got.
    for (fill, constraint) in [(width, child.widthAnchor.constraint(equalTo: control.widthAnchor)),
                               (height, child.heightAnchor.constraint(equalTo: control.heightAnchor))] where fill {
        constraint.priority = .defaultHigh
        constraint.isActive = true
    }
}

@_cdecl("rnkit_press_label")
public func labelPress(_ raw: UnsafeMutableRawPointer, _ bytes: UnsafePointer<UInt8>, _ len: Int) {
    let control = Unmanaged<ActionSurface>.fromOpaque(raw).takeUnretainedValue()
    let value = String(decoding: UnsafeBufferPointer(start: bytes, count: len), as: UTF8.self)
    #if os(macOS)
    if control.styled { control.title = value; control.invalidateIntrinsicContentSize() }
    control.setAccessibilityLabel(value)
    #else
    if control.styled { control.setTitle(value, for: .normal) }
    control.accessibilityLabel = value
    #endif
}

@_cdecl("rnkit_press_paint")
public func paintPress(_ raw: UnsafeMutableRawPointer, _ background: UInt32, _ foreground: UInt32, _ radius: UInt16) {
    let button = Unmanaged<ActionSurface>.fromOpaque(raw).takeUnretainedValue()
    func rgb(_ bits: UInt32) -> (CGFloat, CGFloat, CGFloat) {
        (CGFloat((bits >> 16) & 255) / 255, CGFloat((bits >> 8) & 255) / 255, CGFloat(bits & 255) / 255)
    }
    #if os(macOS)
    func color(_ bits: UInt32) -> NSColor? {
        guard bits != 0 else { return nil }
        let (r,g,b) = rgb(bits)
        return NSColor(srgbRed: r, green: g, blue: b, alpha: 1)
    }
    button.customFill = background != 0
    if button.customFill || button.wantsLayer {
        button.wantsLayer = true
        button.layer?.backgroundColor = color(background)?.cgColor
        button.layer?.cornerRadius = CGFloat(radius)
    }
    button.ink = color(foreground)
    button.needsDisplay = true
    #else
    func color(_ bits: UInt32) -> UIColor? {
        guard bits != 0 else { return nil }
        let (r,g,b) = rgb(bits)
        return UIColor(red:r,green:g,blue:b,alpha:1)
    }
    button.backgroundColor = color(background)
    button.layer.cornerRadius = CGFloat(radius)
    let ink = color(foreground)
    for state in [UIControl.State.normal, .disabled, .highlighted] {
        button.setTitleColor(ink ?? .label, for: state)
    }
    #endif
}

@_cdecl("rnkit_press_padding")
public func padPress(_ raw: UnsafeMutableRawPointer, _ start: UInt16, _ top: UInt16, _ end: UInt16, _ bottom: UInt16) {
    let button = Unmanaged<ActionSurface>.fromOpaque(raw).takeUnretainedValue()
    #if os(macOS)
    let rtl = button.userInterfaceLayoutDirection == .rightToLeft
    button.pad = NSEdgeInsets(top: CGFloat(top), left: CGFloat(rtl ? end : start),
                              bottom: CGFloat(bottom), right: CGFloat(rtl ? start : end))
    #else
    let rtl = button.effectiveUserInterfaceLayoutDirection == .rightToLeft
    // UIKit replaces insets of exactly zero with its own.
    button.contentEdgeInsets = UIEdgeInsets(top: max(0.01, CGFloat(top)), left: max(0.01, CGFloat(rtl ? end : start)),
                                            bottom: max(0.01, CGFloat(bottom)), right: max(0.01, CGFloat(rtl ? start : end)))
    #endif
}
