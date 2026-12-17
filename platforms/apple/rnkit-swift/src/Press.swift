public typealias PressReport = @convention(c) (UInt64, UInt8) -> Void

#if os(macOS)
import AppKit
private typealias ContentView = NSView

// NSButton keeps keyboard activation, accessibility and native mouse tracking.
// Its title, bezel and cell drawing are replaced by the declared content.
private final class ActionSurface: NSButton {
    var token: UInt64 = 0
    var report: PressReport?
    var observe = false
    var styled = false
    private var area: NSTrackingArea?
    override var intrinsicContentSize: NSSize {
        styled ? super.intrinsicContentSize : NSSize(width: NSView.noIntrinsicMetric, height: NSView.noIntrinsicMetric)
    }
    var ink: NSColor?
    var customFill = false
    override func draw(_ dirtyRect: NSRect) {
        guard styled else { return }
        guard customFill || ink != nil else { super.draw(dirtyRect); return }
        if !customFill { (cell as? NSButtonCell)?.drawBezel(withFrame: bounds, in: self) }
        let color = ink ?? (isEnabled ? .controlTextColor : .disabledControlTextColor)
        let style = NSMutableParagraphStyle()
        style.alignment = .center
        style.lineBreakMode = .byTruncatingTail
        let label = NSAttributedString(string: title, attributes: [
            .font: font ?? NSFont.systemFont(ofSize: NSFont.systemFontSize),
            .foregroundColor: color, .paragraphStyle: style,
        ])
        let height = ceil(label.size().height)
        label.draw(in: NSRect(x: 0, y: round(bounds.midY-height/2), width: bounds.width, height: height))
    }
    override func hitTest(_ point: NSPoint) -> NSView? {
        super.hitTest(point) == nil ? nil : self
    }
    func setup() {
        title = ""
        isBordered = styled
        if styled { bezelStyle = .rounded }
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
private typealias ContentView = UIView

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
            label.font = UIFontMetrics.default.scaledFont(for: label.font)
            label.adjustsFontForContentSizeCategory = true
        }
        isAccessibilityElement = true
        addTarget(self, action: #selector(activate), for: .primaryActionTriggered)
        if observe { addGestureRecognizer(UIHoverGestureRecognizer(target: self, action: #selector(hover))) }
    }
    @objc private func activate() {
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

#if os(iOS)
@_cdecl("rnkit_press_rebind")
public func rebindPress(_ raw: UnsafeMutableRawPointer, _ token: UInt64) {
    let control = Unmanaged<ActionSurface>.fromOpaque(raw).takeUnretainedValue()
    control.token = token
}
#endif

@_cdecl("rnkit_press_attach")
public func attachPress(_ raw: UnsafeMutableRawPointer, _ content: UnsafeMutableRawPointer) {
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
}

@_cdecl("rnkit_press_label")
public func labelPress(_ raw: UnsafeMutableRawPointer, _ bytes: UnsafePointer<UInt8>, _ len: Int) {
    let control = Unmanaged<ActionSurface>.fromOpaque(raw).takeUnretainedValue()
    let value = String(decoding: UnsafeBufferPointer(start: bytes, count: len), as: UTF8.self)
    #if os(macOS)
    if control.styled { control.title = value }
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
    button.setTitleColor(ink ?? button.tintColor, for: .normal)
    button.setTitleColor(ink ?? .tertiaryLabel, for: .disabled)
    button.setTitleColor(ink ?? button.tintColor, for: .highlighted)
    #endif
}
