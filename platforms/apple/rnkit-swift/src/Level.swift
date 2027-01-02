#if os(macOS)
import AppKit
private typealias LevelView = NSView
private typealias LevelColor = NSColor
#else
import UIKit
private typealias LevelView = UIView
private typealias LevelColor = UIColor
#endif

// Every platform shows the same switch, track and knob. Only size and color
// are set here. The system control still owns touch, keyboard and voice access.
private enum Look {
    static let on: UInt32 = 0xff636366
    static let knob: CGFloat = 20
    static let track: CGFloat = 4
    static func rgb(_ argb: UInt32, _ alpha: CGFloat = 1) -> LevelColor {
        LevelColor(red: CGFloat((argb >> 16) & 255) / 255, green: CGFloat((argb >> 8) & 255) / 255,
                   blue: CGFloat(argb & 255) / 255, alpha: alpha)
    }
    static let off = rgb(0x8e8e93, 0.36)
}

#if os(macOS)
private final class Toggle: NSButton {
    var tint = Look.rgb(Look.on) { didSet { needsDisplay = true } }
    override var intrinsicContentSize: NSSize { NSSize(width: 44, height: 24) }
    override func draw(_ dirtyRect: NSRect) {
        let box = NSRect(x: 0, y: (bounds.height - 24) / 2, width: 44, height: 24)
        let alpha: CGFloat = isEnabled ? 1 : 0.4
        (state == .on ? tint : Look.off).withAlphaComponent((state == .on ? 1 : 0.36) * alpha).setFill()
        NSBezierPath(roundedRect: box, xRadius: 12, yRadius: 12).fill()
        NSColor.white.withAlphaComponent(isEnabled ? 1 : 0.7).setFill()
        let x = (state == .on) != (userInterfaceLayoutDirection == .rightToLeft) ? box.maxX - 22 : box.minX + 2
        NSBezierPath(ovalIn: NSRect(x: x, y: box.minY + 2, width: 20, height: 20)).fill()
    }
}
/// AppKit has no color for its activity indicator. With one, the same eight
/// spokes are drawn here. Without, the one of the system stays.
private final class Ring: NSView {
    private var system: NSProgressIndicator?
    private let large: Bool
    private var turn = 0
    private var timer: Timer?
    var tint: NSColor? {
        didSet {
            system?.stopAnimation(nil)
            system?.removeFromSuperview()
            system = nil
            needsDisplay = true
            run()
        }
    }
    init(large: Bool) {
        self.large = large
        super.init(frame: .zero)
        let ring = NSProgressIndicator(frame: .zero)
        ring.style = .spinning
        ring.isIndeterminate = true
        ring.controlSize = large ? .regular : .small
        ring.startAnimation(nil)
        ring.autoresizingMask = [.width, .height]
        addSubview(ring)
        system = ring
        // The box speaks for what is in it.
        ring.setAccessibilityElement(false)
        setAccessibilityElement(true)
        setAccessibilityRole(.busyIndicator)
    }
    required init?(coder: NSCoder) { fatalError("Use programmatic initialization") }
    override var intrinsicContentSize: NSSize { NSSize(width: large ? 32 : 16, height: large ? 32 : 16) }
    override func viewDidMoveToWindow() { run() }
    /// Turns only on the screen, and slower for people who asked for less motion.
    private func run() {
        timer?.invalidate()
        timer = nil
        guard tint != nil, window != nil else { return }
        let step = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion ? 0.3 : 0.1
        let next = Timer(timeInterval: step, repeats: true) { [weak self] timer in
            guard let self else { return timer.invalidate() }
            self.turn = (self.turn + 1) % 8
            self.needsDisplay = true
        }
        RunLoop.main.add(next, forMode: .common)
        timer = next
    }
    override func draw(_ dirtyRect: NSRect) {
        guard let tint else { return }
        let side = min(bounds.width, bounds.height)
        let middle = NSPoint(x: bounds.midX, y: bounds.midY)
        for spoke in 0..<8 {
            let angle = CGFloat.pi / 2 - CGFloat(spoke) * .pi / 4
            let line = NSBezierPath()
            line.move(to: NSPoint(x: middle.x + cos(angle) * side * 0.22, y: middle.y + sin(angle) * side * 0.22))
            line.line(to: NSPoint(x: middle.x + cos(angle) * side * 0.43, y: middle.y + sin(angle) * side * 0.43))
            line.lineWidth = side * 0.1
            line.lineCapStyle = .round
            let age = (turn - spoke + 8) % 8
            tint.withAlphaComponent(1 - CGFloat(age) * 0.11).setStroke()
            line.stroke()
        }
    }
}
private final class TrackCell: NSSliderCell {
    var tint = Look.rgb(Look.on)
    override var knobThickness: CGFloat { Look.knob }
    override func barRect(flipped: Bool) -> NSRect {
        let box = controlView?.bounds ?? .zero
        return NSRect(x: box.minX, y: box.midY - Look.track / 2, width: box.width, height: Look.track)
    }
    override func knobRect(flipped: Bool) -> NSRect {
        let box = controlView?.bounds ?? .zero
        var part = maxValue > minValue ? (doubleValue - minValue) / (maxValue - minValue) : 0
        if controlView?.userInterfaceLayoutDirection == .rightToLeft { part = 1 - part }
        return NSRect(x: box.minX + (box.width - Look.knob) * part, y: box.midY - Look.knob / 2,
                      width: Look.knob, height: Look.knob)
    }
    override func drawBar(inside rect: NSRect, flipped: Bool) {
        let bar = barRect(flipped: flipped)
        Look.off.setFill()
        NSBezierPath(roundedRect: bar, xRadius: 2, yRadius: 2).fill()
        let knob = knobRect(flipped: flipped).midX
        var done = bar
        if controlView?.userInterfaceLayoutDirection == .rightToLeft {
            done.origin.x = knob
            done.size.width = bar.maxX - knob
        } else {
            done.size.width = knob - bar.minX
        }
        tint.withAlphaComponent(isEnabled ? 1 : 0.4).setFill()
        NSBezierPath(roundedRect: done, xRadius: 2, yRadius: 2).fill()
    }
    override func drawKnob(_ rect: NSRect) {
        NSGraphicsContext.saveGraphicsState()
        let shadow = NSShadow()
        shadow.shadowColor = NSColor.black.withAlphaComponent(0.25)
        shadow.shadowBlurRadius = 2
        shadow.shadowOffset = NSSize(width: 0, height: -0.5)
        shadow.set()
        NSColor.white.setFill()
        NSBezierPath(ovalIn: knobRect(flipped: false).insetBy(dx: 1, dy: 1)).fill()
        NSGraphicsContext.restoreGraphicsState()
    }
}
private final class Bar: NSProgressIndicator {
    var tint = Look.rgb(Look.on) { didSet { needsDisplay = true } }
    override var intrinsicContentSize: NSSize { NSSize(width: NSView.noIntrinsicMetric, height: Look.track) }
    override func draw(_ dirtyRect: NSRect) {
        Look.off.setFill()
        NSBezierPath(roundedRect: bounds, xRadius: 2, yRadius: 2).fill()
        var done = bounds
        done.size.width *= maxValue > 0 ? max(0, min(1, doubleValue / maxValue)) : 0
        if userInterfaceLayoutDirection == .rightToLeft { done.origin.x = bounds.maxX - done.width }
        tint.setFill()
        NSBezierPath(roundedRect: done, xRadius: 2, yRadius: 2).fill()
    }
}
#else
/// UIKit fixes the size of a switch. Scale it into the shared one.
private final class ToggleBox: UIView {
    let toggle = UISwitch(frame: .zero)
    override init(frame: CGRect) {
        super.init(frame: frame)
        addSubview(toggle)
    }
    required init?(coder: NSCoder) { fatalError("Use programmatic initialization") }
    override var intrinsicContentSize: CGSize { CGSize(width: 44, height: 24) }
    override func layoutSubviews() {
        super.layoutSubviews()
        let size = toggle.intrinsicContentSize
        guard size.width > 0, size.height > 0 else { return }
        toggle.transform = .identity
        toggle.bounds = CGRect(origin: .zero, size: size)
        let scale = min(bounds.width / size.width, bounds.height / size.height)
        toggle.center = CGPoint(x: bounds.midX, y: bounds.midY)
        toggle.transform = CGAffineTransform(scaleX: scale, y: scale)
    }
}
private func knobImage() -> UIImage {
    let size = CGSize(width: Look.knob + 4, height: Look.knob + 4)
    return UIGraphicsImageRenderer(size: size).image { context in
        context.cgContext.setShadow(offset: CGSize(width: 0, height: 0.5), blur: 2,
                                    color: UIColor.black.withAlphaComponent(0.25).cgColor)
        UIColor.white.setFill()
        context.cgContext.fillEllipse(in: CGRect(x: 3, y: 3, width: Look.knob - 2, height: Look.knob - 2))
    }
}
#endif

public typealias LevelReport = @convention(c) (UInt64, UInt16) -> Void

@MainActor
private final class LevelOwner: NSObject {
    /// What the layout places. A switch on iOS has a box around it.
    let view: LevelView
    let control: LevelView
    let token: UInt64
    let report: LevelReport
    private var last: UInt16?
    private var sending = false

    init(_ kind: UInt8, _ low: UInt16, _ high: UInt16, _ token: UInt64, _ report: @escaping LevelReport) {
        self.token = token
        self.report = report
        #if os(macOS)
        switch kind {
        case 0:
            let toggle = Toggle(frame: .zero)
            toggle.setButtonType(.toggle)
            toggle.isBordered = false
            toggle.title = ""
            toggle.setAccessibilitySubrole(.switch)
            view = toggle
        case 1:
            let slider = NSSlider(frame: .zero)
            slider.cell = TrackCell()
            slider.maxValue = Double(high)
            slider.minValue = Double(low)
            slider.isContinuous = true
            view = slider
        case 3...7: view = makeChoice(kind)
        case 8:
            let ring = Ring(large: high != 0)
            view = ring
        default:
            let bar = Bar(frame: .zero)
            bar.style = .bar
            bar.isIndeterminate = false
            bar.maxValue = Double(high)
            view = bar
        }
        control = view
        #else
        switch kind {
        case 0:
            let box = ToggleBox(frame: .zero)
            view = box
            control = box.toggle
        case 1:
            let slider = UISlider(frame: .zero)
            slider.maximumValue = Float(high)
            slider.minimumValue = Float(low)
            slider.maximumTrackTintColor = Look.off
            for state in [UIControl.State.normal, .highlighted] { slider.setThumbImage(knobImage(), for: state) }
            view = slider
            control = slider
        case 3...7:
            view = makeChoice(kind)
            control = view
        case 8:
            let ring = UIActivityIndicatorView(style: high == 0 ? .medium : .large)
            ring.hidesWhenStopped = false
            ring.startAnimating()
            view = ring
            control = ring
        default:
            let bar = UIProgressView(progressViewStyle: .default)
            bar.trackTintColor = Look.off
            view = bar
            control = bar
        }
        #endif
        super.init()
        // A date keeps the colors of the system until the app sets one, and an
        // activity indicator is gray already.
        if kind < 5 { tint(Look.on) }
        #if os(macOS)
        if let control = control as? NSControl {
            control.target = self
            control.action = #selector(changed)
        }
        #else
        (control as? UIControl)?.addTarget(self, action: #selector(changed), for: .valueChanged)
        #endif
    }

    func tint(_ argb: UInt32) {
        let color = Look.rgb(argb)
        (control as? Choice)?.tint(color)
        #if os(macOS)
        (control as? Toggle)?.tint = color
        (control as? Bar)?.tint = color
        (control as? Ring)?.tint = color
        if let slider = control as? NSSlider {
            (slider.cell as? TrackCell)?.tint = color
            slider.needsDisplay = true
        }
        #else
        (control as? UISwitch)?.onTintColor = color
        (control as? UISlider)?.minimumTrackTintColor = color
        (control as? UIProgressView)?.progressTintColor = color
        (control as? UIActivityIndicatorView)?.color = color
        #endif
    }

    @objc func changed() {
        if sending { return }
        let n: UInt16
        #if os(macOS)
        if let picker = control as? Choice {
            n = picker.choice
        } else if let toggle = control as? Toggle {
            n = toggle.state == .on ? 1 : 0
        } else if let slider = control as? NSSlider {
            n = UInt16(slider.doubleValue.rounded())
            slider.doubleValue = Double(n)
        } else { return }
        #else
        if let picker = control as? Choice {
            n = picker.choice
        } else if let toggle = control as? UISwitch {
            n = toggle.isOn ? 1 : 0
        } else if let slider = control as? UISlider {
            n = UInt16(slider.value.rounded())
            slider.value = Float(n)
        } else { return }
        #endif
        guard last != n else { return }
        last = n
        report(token, n)
    }
    func set(_ n: UInt16, _ max: UInt16) {
        sending = true
        defer { sending = false }
        last = n
        (control as? Choice)?.choice = n
        #if os(macOS)
        (control as? Toggle)?.state = n == 0 ? .off : .on
        (control as? NSSlider)?.doubleValue = Double(n)
        (control as? Bar)?.doubleValue = Double(n)
        #else
        (control as? UISwitch)?.isOn = n != 0
        (control as? UISlider)?.value = Float(n)
        (control as? UIProgressView)?.progress = Float(n) / Float(max)
        #endif
    }
}

@MainActor @_cdecl("rnkit_level_create")
public func createLevel(_ kind: UInt8, _ low: UInt16, _ high: UInt16, _ token: UInt64,
                        _ report: @escaping LevelReport, _ owner: UnsafeMutablePointer<UnsafeMutableRawPointer?>) -> UnsafeMutableRawPointer {
    let binding = LevelOwner(kind, low, high, token, report)
    owner.pointee = Unmanaged.passRetained(binding).toOpaque()
    return Unmanaged.passRetained(binding.view).toOpaque()
}
@MainActor @_cdecl("rnkit_level_set")
public func setLevel(_ owner: UnsafeMutableRawPointer, _ n: UInt16, _ max: UInt16) {
    Unmanaged<LevelOwner>.fromOpaque(owner).takeUnretainedValue().set(n,max)
}
@MainActor @_cdecl("rnkit_level_enable")
public func enableLevel(_ owner: UnsafeMutableRawPointer, _ enabled: Bool) {
    let view = Unmanaged<LevelOwner>.fromOpaque(owner).takeUnretainedValue().control
    #if os(macOS)
    (view as? NSControl)?.isEnabled = enabled
    #else
    (view as? UIControl)?.isEnabled = enabled
    #endif
}
@MainActor @_cdecl("rnkit_level_label")
public func labelLevel(_ owner: UnsafeMutableRawPointer, _ bytes: UnsafePointer<UInt8>, _ len: Int) {
    let view = Unmanaged<LevelOwner>.fromOpaque(owner).takeUnretainedValue().control
    let label = String(decoding: UnsafeBufferPointer(start: bytes, count: len), as: UTF8.self)
    if let picker = view as? Choice { return picker.name(label) }
    #if os(macOS)
    view.setAccessibilityLabel(label)
    #else
    view.accessibilityLabel = label
    #endif
}
@MainActor @_cdecl("rnkit_level_release")
public func releaseLevel(_ owner: UnsafeMutableRawPointer) {
    let binding = Unmanaged<LevelOwner>.fromOpaque(owner).takeRetainedValue()
    #if os(macOS)
    if let control = binding.control as? NSControl, control.target === binding {
        control.action = nil
        control.target = nil
    }
    #else
    (binding.control as? UIControl)?.removeTarget(binding, action: nil, for: .valueChanged)
    #endif
}
@MainActor @_cdecl("rnkit_level_tint")
public func tintLevel(_ owner: UnsafeMutableRawPointer, _ argb: UInt32) {
    Unmanaged<LevelOwner>.fromOpaque(owner).takeUnretainedValue().tint(argb)
}
