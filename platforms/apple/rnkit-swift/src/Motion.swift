import QuartzCore
#if os(macOS)
import AppKit
private typealias MotionView = NSView
#else
import UIKit
private typealias MotionView = UIView
#endif

#if os(macOS)
// AppKit owns the geometry of a backing layer. A presentation container
// preserves the arranged size and transforms the native coordinate space
// of its child, including hit testing and accessibility frames.
private final class MotionSurface: NSView {
    var ignoresHits = false
    private weak var content: NSView?
    private var scheduled: [UInt8: DispatchWorkItem] = [:]
    private var tween: CABasicAnimation?
    private var animated: Set<UInt8> = []
    private var geometryDirty = false
    private var applying = false
    private var detached = false

    @objc dynamic var rnkitOpacity: CGFloat = 1 {
        didSet { content?.alphaValue = min(1, max(0, rnkitOpacity)) }
    }
    @objc dynamic var rnkitZoom: CGFloat = 1 { didSet { dirty() } }
    @objc dynamic var rnkitAngle: CGFloat = 0 { didSet { dirty() } }
    @objc dynamic var rnkitX: CGFloat = 0 { didSet { dirty() } }
    @objc dynamic var rnkitY: CGFloat = 0 { didSet { dirty() } }

    init(_ view: NSView) {
        super.init(frame: .zero)
        content = view
        wantsLayer = true
        view.wantsLayer = true
        translatesAutoresizingMaskIntoConstraints = false
        view.translatesAutoresizingMaskIntoConstraints = false
        if #available(macOS 14, *) { clipsToBounds = false }
        layer?.masksToBounds = false
        addSubview(view)
        NSLayoutConstraint.activate([
            view.widthAnchor.constraint(equalTo: widthAnchor),
            view.heightAnchor.constraint(equalTo: heightAnchor),
            view.centerXAnchor.constraint(equalTo: centerXAnchor),
            view.centerYAnchor.constraint(equalTo: centerYAnchor),
        ])
    }
    required init?(coder: NSCoder) { nil }

    override func hitTest(_ point: NSPoint) -> NSView? {
        guard !ignoresHits && !isHiddenOrHasHiddenAncestor && rnkitZoom > 0 && rnkitOpacity > 0.01 else { return nil }
        return content?.hitTest(convert(point, from: superview))
    }

    private func dirty() {
        guard !detached && !applying else { return }
        geometryDirty = true
        needsLayout = true
    }
    override func setFrameSize(_ newSize: NSSize) {
        let oldSize = frame.size
        super.setFrameSize(newSize)
        if oldSize != newSize { dirty() }
    }
    override func layout() {
        super.layout()
        guard geometryDirty && !applying else { return }
        geometryDirty = false
        let w = frame.width, h = frame.height
        guard w > 0 && h > 0 else { return }
        applying = true
        defer { applying = false }
        let zoom = max(0.0001, rnkitZoom)
        let angle = -rnkitAngle * .pi / 180
        let cx = w / 2, cy = h / 2
        let x = cos(angle) * cx - sin(angle) * cy - (cx + rnkitX) / zoom
        let y = sin(angle) * cx + cos(angle) * cy - (cy - rnkitY) / zoom
        // The parent still measures the untransformed control. Animating
        // three properties in one frame requires one geometry pass.
        if boundsRotation != 0 { boundsRotation = 0 }
        bounds = NSRect(x: x, y: y, width: w / zoom, height: h / zoom)
        if rnkitAngle != 0 { boundsRotation = -rnkitAngle }
        // Auto Layout rounds the child's frame in the previous transformed
        // coordinate space. Restore the exact logical bounds after each pass.
        let logical = NSRect(origin: .zero, size: frame.size)
        if let content, content.frame != logical { content.frame = logical }
        // Views inserted into an already displayed layer tree can retain an
        // identity backing transform even after boundsRotation changed.
        // Preserve the scale as well as the rotation. Replacing AppKit's
        // scale with a bare rotation displaced the larger bounds on press.
        if let layer, rnkitAngle != 0 || layer.affineTransform().b != 0 {
            CATransaction.begin()
            CATransaction.setDisableActions(true)
            layer.setAffineTransform(CGAffineTransform(rotationAngle: angle).scaledBy(x: zoom, y: zoom))
            CATransaction.commit()
        }
    }

    override func animation(forKey key: NSAnimatablePropertyKey) -> Any? {
        if let tween, key == tween.keyPath { return tween }
        return super.animation(forKey: key)
    }
    func sample(_ property: UInt8) -> CGFloat {
        self[keyPath: field(property)]
    }
    private func field(_ index: UInt8) -> ReferenceWritableKeyPath<MotionSurface, CGFloat> {
        switch index {
        case 0: return \.rnkitOpacity
        case 1: return \.rnkitZoom
        case 2: return \.rnkitAngle
        case 3: return \.rnkitX
        default: return \.rnkitY
        }
    }
    func apply(_ property: UInt8, value: CGFloat, curve: UInt8,
               duration: UInt32, delay: UInt32, velocity: CGFloat, timing: CAMediaTimingFunction? = nil) {
        guard !detached else { return }
        scheduled.removeValue(forKey: property)?.cancel()
        let field = field(property)
        if duration == 0 && !animated.contains(property) {
            self[keyPath:field] = value
            return
        }
        if duration > 0 && delay > 0 {
            apply(property, value: self[keyPath:field], curve: 0, duration: 0, delay: 0, velocity: 0)
            let work = DispatchWorkItem { [weak self] in
                self?.apply(property, value: value, curve: curve, duration: duration, delay: 0, velocity: velocity, timing: timing)
            }
            scheduled[property] = work
            DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(Int(delay)), execute: work)
            return
        }
        let key = ["rnkitOpacity", "rnkitZoom", "rnkitAngle", "rnkitX", "rnkitY"][Int(property)]
        let start = self[keyPath:field]
        if curve == 4 && abs(value - start) > 0.000001 {
            let spring = CASpringAnimation(keyPath: key)
            spring.mass = 1
            spring.stiffness = 300
            spring.damping = 26
            spring.initialVelocity = max(-40, min(40, velocity / (value - start)))
            tween = spring
        } else {
            tween = CABasicAnimation(keyPath: key)
        }
        NSAnimationContext.runAnimationGroup { context in
            context.duration = Double(duration) / 1000
            if let timing { context.timingFunction = timing } else if curve < 4 {
                let names: [CAMediaTimingFunctionName] = [.linear, .easeIn, .easeOut, .easeInEaseOut]
                context.timingFunction = CAMediaTimingFunction(name: names[Int(curve)])
            }
            animator()[keyPath:field] = value
        }
        tween = nil
        if duration == 0 {
            // AppKit applies even a zero-duration animator on the next
            // run-loop turn. Commit synchronously as well to avoid a flash.
            animated.remove(property)
            self[keyPath:field] = value
        } else {
            animated.insert(property)
        }
    }
    func detach() {
        for work in scheduled.values { work.cancel() }
        scheduled.removeAll()
        detached = true
        content?.removeFromSuperview()
        content = nil
        removeFromSuperview()
    }
}

#else
// One Core Animation key per property. Never queue one Rust callback per frame.
private final class MotionSurface {
    private weak var view: MotionView?
    private let layer: CALayer
    private var origin: CGPoint = .zero
    private var offset: CGPoint = .zero
    private var scale: CGFloat = 1
    private var angle: CGFloat = 0
    private var transformed = false
    private var changedOpacity = false
    private let originalOpacity: CGFloat
    private let originalTransform: CATransform3D

    init(_ view: MotionView) {
        self.view = view
        layer = view.layer
        origin = CGPoint(x: view.transform.tx, y: view.transform.ty)
        originalOpacity = view.alpha
        originalTransform = layer.transform
    }

    private func compose() {
        var t = CGAffineTransform(rotationAngle: angle).scaledBy(x: scale, y: scale)
        t.tx = origin.x + offset.x
        t.ty = origin.y + offset.y
        view?.transform = t
    }

    func sample(_ property: UInt8) -> CGFloat {
        let surface = layer.presentation() ?? layer
        switch property {
        case 0: return CGFloat(surface.opacity)
        case 1:
            return (surface.value(forKeyPath: "transform.scale.x") as? NSNumber)?.doubleValue ?? scale
        case 2:
            let shown = (surface.value(forKeyPath: "transform.rotation.z") as? NSNumber)?.doubleValue ?? angle
            return shown * 180 / .pi
        case 3: return surface.transform.m41 - origin.x
        default: return surface.transform.m42 - origin.y
        }
    }

    func place(_ point: CGPoint) {
        origin = point
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        compose()
        CATransaction.commit()
    }

    func apply(_ property: UInt8, value: CGFloat, curve: UInt8,
               duration: UInt32, delay: UInt32, velocity: CGFloat, timing: CAMediaTimingFunction? = nil) {
        guard let view else { return }
        let path: String
        let target: CGFloat
        let multiplier: CGFloat
        switch property {
        case 0: path = "opacity"; multiplier = 1; target = value
        case 1: path = "transform.scale"; multiplier = 1; target = value
        case 2: path = "transform.rotation.z"; multiplier = CGFloat.pi / 180; target = value * multiplier
        case 3: path = "transform.translation.x"; multiplier = 1; target = origin.x + value
        case 4: path = "transform.translation.y"; multiplier = 1; target = origin.y + value * multiplier
        default: return
        }
        let key = "rnkit." + path
        let start = ((layer.presentation() ?? layer).value(forKeyPath: path) as? NSNumber)?.doubleValue
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        defer { CATransaction.commit() }
        layer.removeAnimation(forKey: key)
        if property == 0 {
            changedOpacity = true
            view.alpha = target
        } else {
            transformed = true
            switch property {
            case 1: scale = value
            case 2: angle = target
            case 3: offset.x = value
            default: offset.y = value * multiplier
            }
            compose()
        }
        guard duration > 0, let start, start.isFinite, abs(start - target) > 0.000001 else { return }
        let seconds = Double(duration) / 1000
        let tween: CABasicAnimation
        if curve == 4 {
            let spring = CASpringAnimation(keyPath: path)
            spring.mass = 1
            spring.stiffness = 300
            spring.damping = 26
            spring.initialVelocity = max(-40, min(40, velocity * multiplier / (target - start)))
            spring.duration = spring.settlingDuration
            spring.speed = Float(spring.duration / seconds)
            tween = spring
        } else {
            tween = CABasicAnimation(keyPath: path)
            tween.duration = seconds
            let names: [CAMediaTimingFunctionName] = [.linear, .easeIn, .easeOut, .easeInEaseOut]
            tween.timingFunction = timing ?? CAMediaTimingFunction(name: names[min(3,Int(curve))])
        }
        tween.fromValue = start
        tween.toValue = target
        if delay > 0 {
            tween.beginTime = layer.convertTime(CACurrentMediaTime(), from: nil) + Double(delay) / 1000
            tween.fillMode = .backwards
        }
        layer.add(tween, forKey: key)
    }
    func detach() {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        defer { CATransaction.commit() }
        for path in ["opacity", "transform.scale", "transform.rotation.z", "transform.translation.x", "transform.translation.y"] {
            layer.removeAnimation(forKey: "rnkit." + path)
        }
        if transformed {
            layer.transform = originalTransform
        }
        guard changedOpacity else { return }
        view?.alpha = originalOpacity
    }
}


#endif
@_cdecl("rnkit_motion_attach")
public func attachMotion(_ raw: UnsafeMutableRawPointer) -> UnsafeMutableRawPointer {
    let view = Unmanaged<MotionView>.fromOpaque(raw).takeUnretainedValue()
    return Unmanaged.passRetained(MotionSurface(view)).toOpaque()
}
#if os(macOS)
@_cdecl("rnkit_motion_passive")
public func passiveMotion(_ raw: UnsafeMutableRawPointer) {
    Unmanaged<MotionSurface>.fromOpaque(raw).takeUnretainedValue().ignoresHits = true
}
#endif
@_cdecl("rnkit_motion_apply")
public func applyMotion(_ raw: UnsafeMutableRawPointer, _ property: UInt8, _ value: Float,
                        _ curve: UInt8, _ duration: UInt32, _ delay: UInt32, _ velocity: Float, _ p: UnsafePointer<Float>) {
    Unmanaged<MotionSurface>.fromOpaque(raw).takeUnretainedValue().apply(
        property, value: CGFloat(value), curve: curve, duration: duration, delay: delay, velocity: CGFloat(velocity), timing: curve == 5 ? CAMediaTimingFunction(controlPoints:p[0],p[1],p[2],p[3]) : nil)
}
#if !os(macOS)
@_cdecl("rnkit_motion_place")
public func placeMotion(_ raw: UnsafeMutableRawPointer, _ x: Float, _ y: Float) {
    Unmanaged<MotionSurface>.fromOpaque(raw).takeUnretainedValue().place(CGPoint(x: CGFloat(x), y: CGFloat(y)))
}
#endif
@_cdecl("rnkit_motion_sample")
public func sampleMotion(_ raw: UnsafeMutableRawPointer, _ property: UInt8) -> Float {
    let motion = Unmanaged<MotionSurface>.fromOpaque(raw).takeUnretainedValue()
    return Float(motion.sample(property))
}
@_cdecl("rnkit_motion_detach")
public func detachMotion(_ raw: UnsafeMutableRawPointer) {
    Unmanaged<MotionSurface>.fromOpaque(raw).takeRetainedValue().detach()
}