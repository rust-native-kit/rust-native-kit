#if os(macOS)
import AppKit
private typealias LevelView = NSView
#else
import UIKit
private typealias LevelView = UIView
#endif

public typealias LevelReport = @convention(c) (UInt64, UInt16) -> Void

@MainActor
private final class LevelOwner: NSObject {
    let view: LevelView
    let token: UInt64
    let report: LevelReport
    private var last: UInt16?
    private var sending = false

    init(_ kind: UInt8, _ low: UInt16, _ high: UInt16, _ token: UInt64, _ report: @escaping LevelReport) {
        self.token = token
        self.report = report
        #if os(macOS)
        switch kind {
        case 0: view = NSSwitch(frame: .zero)
        case 1:
            let slider = NSSlider(frame: .zero)
            slider.maxValue = Double(high)
            slider.minValue = Double(low)
            slider.isContinuous = true
            view = slider
        default:
            let bar = NSProgressIndicator(frame: .zero)
            bar.style = .bar
            bar.isIndeterminate = false
            bar.maxValue = Double(high)
            view = bar
        }
        #else
        switch kind {
        case 0: view = UISwitch(frame: .zero)
        case 1:
            let slider = UISlider(frame: .zero)
            slider.maximumValue = Float(high)
            slider.minimumValue = Float(low)
            view = slider
        default: view = UIProgressView(progressViewStyle: .default)
        }
        #endif
        super.init()
        #if os(macOS)
        if let control = view as? NSControl {
            control.target = self
            control.action = #selector(changed)
        }
        #else
        (view as? UIControl)?.addTarget(self, action: #selector(changed), for: .valueChanged)
        #endif
    }

    @objc func changed() {
        if sending { return }
        let n: UInt16
        #if os(macOS)
        if let toggle = view as? NSSwitch {
            n = toggle.state == .on ? 1 : 0
        } else if let slider = view as? NSSlider {
            n = UInt16(slider.doubleValue.rounded())
            slider.doubleValue = Double(n)
        } else { return }
        #else
        if let toggle = view as? UISwitch {
            n = toggle.isOn ? 1 : 0
        } else if let slider = view as? UISlider {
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
        #if os(macOS)
        (view as? NSSwitch)?.state = n == 0 ? .off : .on
        (view as? NSSlider)?.doubleValue = Double(n)
        (view as? NSProgressIndicator)?.doubleValue = Double(n)
        #else
        (view as? UISwitch)?.isOn = n != 0
        (view as? UISlider)?.value = Float(n)
        (view as? UIProgressView)?.progress = Float(n) / Float(max)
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
    let view = Unmanaged<LevelOwner>.fromOpaque(owner).takeUnretainedValue().view
    #if os(macOS)
    (view as? NSControl)?.isEnabled = enabled
    #else
    (view as? UIControl)?.isEnabled = enabled
    #endif
}
@MainActor @_cdecl("rnkit_level_label")
public func labelLevel(_ owner: UnsafeMutableRawPointer, _ bytes: UnsafePointer<UInt8>, _ len: Int) {
    let view = Unmanaged<LevelOwner>.fromOpaque(owner).takeUnretainedValue().view
    let label = String(decoding: UnsafeBufferPointer(start: bytes, count: len), as: UTF8.self)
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
    if let control = binding.view as? NSControl, control.target === binding {
        control.action = nil
        control.target = nil
    }
    #else
    (binding.view as? UIControl)?.removeTarget(binding, action: nil, for: .valueChanged)
    #endif
}