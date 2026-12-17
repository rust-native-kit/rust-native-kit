#if os(macOS)
import AppKit
private typealias HostView = NSView
#else
import UIKit
private typealias HostView = UIView
#endif

public typealias WindowReportC = @convention(c)
    (UInt64, Float, Float, Float, Float, Float, Float, Float, Float, UInt8) -> Void

private struct Sample: Equatable {
    let size: CGSize
    let top: CGFloat, left: CGFloat, bottom: CGFloat, right: CGFloat
    let scale: CGFloat, text: CGFloat
    let dark: Bool, contrast: Bool, rtl: Bool, reduce: Bool

    func publish(_ token: UInt64, _ send: WindowReportC) {
        var flags: UInt8 = 0
        if dark { flags |= 1 }
        if contrast { flags |= 2 }
        if rtl { flags |= 4 }
        if reduce { flags |= 8 }
        send(token, Float(size.width), Float(size.height), Float(top), Float(left),
             Float(bottom), Float(right), Float(scale), Float(text), flags)
    }
}

#if os(macOS)
private final class MetricProbe: NSObject {
    weak var root: NSView?
    private var last: Sample?
    private var action: ((Sample) -> Void)?
    private var appearance: NSKeyValueObservation?
    private var posts = false

    func install(_ root: NSView, action: @escaping (Sample) -> Void) {
        self.root = root
        self.action = action
        posts = root.postsFrameChangedNotifications
        root.postsFrameChangedNotifications = true
        let center = NotificationCenter.default
        center.addObserver(self, selector: #selector(refresh), name: NSView.frameDidChangeNotification, object: root)
        for name in [NSWindow.didChangeBackingPropertiesNotification,
                     NSWindow.didChangeScreenNotification, NSWindow.didResizeNotification] {
            center.addObserver(self, selector: #selector(refresh), name: name, object: root.window)
        }
        appearance = root.observe(\.effectiveAppearance, options: [.new]) { [weak self] _,_ in self?.refresh() }
        NSWorkspace.shared.notificationCenter.addObserver(self, selector: #selector(refresh),
            name: NSWorkspace.accessibilityDisplayOptionsDidChangeNotification, object: nil)
        refresh()
    }

    @objc func refresh() {
        if !Thread.isMainThread { DispatchQueue.main.async { [weak self] in self?.refresh() }; return }
        guard let root, let action else { return }
        let workspace = NSWorkspace.shared
        let safe: NSEdgeInsets
        if #available(macOS 11.0, *) { safe = root.safeAreaInsets } else { safe = NSEdgeInsets() }
        let sample = Sample(size: root.bounds.size, top: safe.top, left: safe.left,
            bottom: safe.bottom, right: safe.right, scale: root.window?.backingScaleFactor ?? 1,
            text: NSFont.systemFontSize / 13,
            dark: root.effectiveAppearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua,
            contrast: workspace.accessibilityDisplayShouldIncreaseContrast,
            rtl: root.userInterfaceLayoutDirection == .rightToLeft,
            reduce: workspace.accessibilityDisplayShouldReduceMotion)
        if sample != last { last = sample; action(sample) }
    }

    func invalidate() {
        action = nil
        appearance?.invalidate()
        appearance = nil
        NotificationCenter.default.removeObserver(self)
        NSWorkspace.shared.notificationCenter.removeObserver(self)
        if !posts { root?.postsFrameChangedNotifications = false }
    }
}
#else
// With no window at application launch, layout and trait values can first
// become available on attachment. This observer has no intrinsic size,
// hit region, constraints or drawing and never intercepts the app's delegate.
private final class MetricProbe: UIView {
    private var last: Sample?
    private var action: ((Sample) -> Void)?

    func install(_ root: UIView, action: @escaping (Sample) -> Void) {
        self.action = action
        frame = root.bounds
        autoresizingMask = [.flexibleWidth, .flexibleHeight]
        isUserInteractionEnabled = false
        accessibilityElementsHidden = true
        backgroundColor = .clear
        if #available(iOS 17.0, *) {
            registerForTraitChanges([UITraitUserInterfaceStyle.self, UITraitAccessibilityContrast.self,
                UITraitPreferredContentSizeCategory.self, UITraitDisplayScale.self, UITraitLayoutDirection.self],
                action: #selector(refresh))
        }
        for name in [UIAccessibility.reduceMotionStatusDidChangeNotification,
                     UIAccessibility.darkerSystemColorsStatusDidChangeNotification,
                     UIContentSizeCategory.didChangeNotification] {
            NotificationCenter.default.addObserver(self, selector: #selector(refresh), name: name, object: nil)
        }
        root.insertSubview(self, at: 0)
        refresh()
    }
    override func layoutSubviews() { super.layoutSubviews(); refresh() }
    override func didMoveToWindow() { super.didMoveToWindow(); refresh() }
    override func safeAreaInsetsDidChange() { super.safeAreaInsetsDidChange(); refresh() }
    override func traitCollectionDidChange(_ previousTraitCollection: UITraitCollection?) {
        super.traitCollectionDidChange(previousTraitCollection)
        if #unavailable(iOS 17.0) { refresh() }
    }
    @objc func refresh() {
        guard let action, let root = superview else { return }
        let traits = root.traitCollection
        let safe = root.safeAreaInsets
        let sample = Sample(size: root.bounds.size, top: safe.top, left: safe.left,
            bottom: safe.bottom, right: safe.right, scale: traits.displayScale,
            text: UIFont.preferredFont(forTextStyle: .body, compatibleWith: traits).pointSize / 17,
            dark: traits.userInterfaceStyle == .dark,
            contrast: traits.accessibilityContrast == .high || UIAccessibility.isDarkerSystemColorsEnabled,
            rtl: root.effectiveUserInterfaceLayoutDirection == .rightToLeft,
            reduce: UIAccessibility.isReduceMotionEnabled)
        if sample != last { last = sample; action(sample) }
    }
    func invalidate() {
        action = nil
        NotificationCenter.default.removeObserver(self)
        removeFromSuperview()
    }
}
#endif

@_cdecl("rnkit_window_watch")
public func watchWindow(_ raw: UnsafeMutableRawPointer, _ token: UInt64, _ send: @escaping WindowReportC) -> UnsafeMutableRawPointer {
    let view = Unmanaged<HostView>.fromOpaque(raw).takeUnretainedValue()
    let monitor = MetricProbe()
    monitor.install(view) { value in value.publish(token, send) }
    return Unmanaged.passRetained(monitor).toOpaque()
}
@_cdecl("rnkit_window_unwatch")
public func unwatchWindow(_ raw: UnsafeMutableRawPointer) {
    Unmanaged<MetricProbe>.fromOpaque(raw).takeRetainedValue().invalidate()
}
