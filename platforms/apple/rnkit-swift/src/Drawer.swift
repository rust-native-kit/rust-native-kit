import UIKit

// Full-screen drawers move their surfaces underneath the system bars.
// The children retain their safe-area constraints and their hit targets.
private final class DrawerBackdrop: UIView {
    weak var source: UIView?
    let surface = UIView()
    var moving = false
    var radius: CGFloat = 0 { didSet { updateCorners() } }
    private var corners: CACornerMask = []

    func install(in root: UIView, below view: UIView, moving: Bool) {
        self.moving = moving
        source = view
        isUserInteractionEnabled = false
        translatesAutoresizingMaskIntoConstraints = false
        addSubview(surface)
        surface.layer.maskedCorners = [.layerMinXMinYCorner, .layerMinXMaxYCorner]
        surface.layer.cornerCurve = .continuous
        root.insertSubview(self, belowSubview: view)
        NSLayoutConstraint.activate([
            leadingAnchor.constraint(equalTo: root.leadingAnchor),
            trailingAnchor.constraint(equalTo: root.trailingAnchor),
            topAnchor.constraint(equalTo: root.topAnchor),
            bottomAnchor.constraint(equalTo: root.bottomAnchor)
        ])
    }

    // Only inherit a solid fill spanning the pane. Buttons and other
    // descendants of a transparent menu must not tint the window.
    private func fill(_ view: UIView) -> UIColor? {
        if let color = view.backgroundColor, color.cgColor.alpha == 1 { return color }
        if let color = view.layer.backgroundColor, color.alpha == 1 { return UIColor(cgColor: color) }
        for child in view.subviews where !child.isHidden && child.frame.contains(view.bounds) {
            if let color = fill(child) { return color }
        }
        return nil
    }

    private func updateCorners() {
        surface.layer.cornerRadius = radius
        if moving {
            source?.layer.maskedCorners = corners
            source?.layer.cornerRadius = radius
        }
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        guard let root = superview, let window, let source else { return }
        let rect = root.convert(root.bounds, to: window)
        let safe = window.safeAreaInsets
        // A partial-height, inset or keyboard-constrained drawer must
        // never extend over a neighboring view.
        let full = abs(rect.width - window.bounds.width) < 1 && abs(rect.minX) < 1
        let top = full && abs(rect.minY - safe.top) < 1 ? safe.top : 0
        let bottom = full && abs(window.bounds.maxY - rect.maxY - safe.bottom) < 1 ? safe.bottom : 0
        root.clipsToBounds = top == 0 && bottom == 0
        let frame = CGRect(x: 0, y: -top, width: bounds.width, height: bounds.height + top + bottom)
        surface.frame = frame
        surface.backgroundColor = source.bounds.isEmpty ? nil : fill(source)
        corners = []
        if top == 0 { corners.insert(.layerMinXMinYCorner) }
        if bottom == 0 { corners.insert(.layerMinXMaxYCorner) }
        updateCorners()
        if moving { layer.shadowPath = UIBezierPath(rect: frame).cgPath }
    }
}

// Transforms leave the overlay's Auto Layout constraints and the scroll
// view's content offset intact. Only a completed toggle goes back to Rust.
private final class DrawerBinding: NSObject, UIGestureRecognizerDelegate {
    weak var root: UIView?
    weak var menu: UIView?
    weak var page: UIView?
    let backdrop = DrawerBackdrop()
    let shadow = DrawerBackdrop()
    let pan = UIPanGestureRecognizer()
    let tap = UITapGestureRecognizer()
    let toggle: () -> Void
    var width: CGFloat = 0
    var radius: CGFloat = 0
    var edge: CGFloat = 0
    var duration: Double = 0
    var overlay = false
    var haptics = false
    var open = false
    var progress: CGFloat = 0
    var origin: CGFloat = 0
    var animator: UIViewPropertyAnimator?

    init(root: UIView, toggle: @escaping () -> Void) {
        self.root = root
        self.toggle = toggle
        super.init()
        pan.delegate = self
        pan.maximumNumberOfTouches = 1
        pan.addTarget(self, action: #selector(move(_:)))
        root.addGestureRecognizer(pan)
        tap.delegate = self
        tap.addTarget(self, action: #selector(dismiss))
        root.addGestureRecognizer(tap)
        shadow.isUserInteractionEnabled = false
        shadow.layer.shadowRadius = 13
        shadow.layer.shadowOffset = CGSize(width: -10, height: 0)
    }

    func mount(_ child: UIView) {
        if menu == nil && page == nil {
            if overlay { page = child } else { menu = child }
            return
        }
        guard let root, menu == nil || page == nil else { return }
        if overlay { menu = child } else { page = child }
        child.clipsToBounds = true
        child.layer.maskedCorners = overlay ? [.layerMaxXMinYCorner, .layerMaxXMaxYCorner] : [.layerMinXMinYCorner, .layerMinXMaxYCorner]
        child.layer.cornerCurve = .continuous
        if overlay {
            shadow.isUserInteractionEnabled = false
            shadow.frame = root.bounds
            shadow.autoresizingMask = [.flexibleWidth, .flexibleHeight]
            root.insertSubview(shadow, belowSubview: child)
        } else {
            if let menu { backdrop.install(in: root, below: menu, moving: false) }
            shadow.install(in: root, below: child, moving: true)
        }
        apply(open ? 1 : 0)
    }

    func apply(_ value: CGFloat) {
        progress = value
        menu?.accessibilityElementsHidden = !open
        if overlay {
            menu?.transform = CGAffineTransform(translationX: width * (value - 1), y: 0)
            menu?.layer.cornerRadius = radius
            shadow.alpha = value
            return
        }
        let transform = CGAffineTransform(translationX: width * value, y: 0)
        page?.transform = transform
        shadow.transform = transform
        shadow.radius = radius * value
    }

    var shown: CGFloat {
        if overlay { return menu?.layer.presentation().map { $0.affineTransform().tx + width } ?? progress * width }
        return page?.layer.presentation()?.affineTransform().tx ?? progress * width
    }

    func interrupt() {
        guard let running = animator else { return }
        let x = shown
        running.stopAnimation(true)
        animator = nil
        apply(min(1, max(0, x / max(1, width))))
    }

    func settle(_ next: Bool, speed: CGFloat, notify: Bool) {
        interrupt()
        if !overlay {
            backdrop.setNeedsLayout()
            shadow.setNeedsLayout()
            root?.layoutIfNeeded()
        }
        let changed = next != open
        open = next
        let end: CGFloat = open ? 1 : 0
        let distance = abs(end - progress) * width
        if duration == 0 || UIAccessibility.isReduceMotionEnabled || distance == 0 || page?.window == nil {
            apply(end)
        } else {
            let initial = CGVector(dx: distance > 1 ? abs(speed) / distance : 0, dy: 0)
            let spring = UISpringTimingParameters(dampingRatio: 1, initialVelocity: initial)
            let run = UIViewPropertyAnimator(duration: duration, timingParameters: spring)
            run.addAnimations { [weak self] in self?.apply(end) }
            run.addCompletion { [weak self] _ in self?.animator = nil }
            animator = run
            run.startAnimation()
        }
        if changed && open && haptics { UIImpactFeedbackGenerator(style: .medium).impactOccurred() }
        if changed && notify { toggle() }
    }

    func gestureRecognizer(_ gestureRecognizer: UIGestureRecognizer, shouldReceive touch: UITouch) -> Bool {
        let x = touch.location(in: root).x
        if gestureRecognizer === tap { return open && x >= shown }
        return open ? overlay || x >= shown : edge == 0 || x <= edge
    }

    @objc func dismiss() {
        if open { settle(false, speed: 0, notify: true) }
    }

    func gestureRecognizerShouldBegin(_ gestureRecognizer: UIGestureRecognizer) -> Bool {
        if gestureRecognizer === tap { return open }
        let speed = pan.velocity(in: root)
        return (open ? -speed.x : speed.x) > abs(speed.y) * 1.2
    }

    // A vertical scroll must still win when the drawer declines the touch.
    func gestureRecognizer(_ gestureRecognizer: UIGestureRecognizer, shouldBeRequiredToFailBy other: UIGestureRecognizer) -> Bool {
        guard gestureRecognizer === pan, let scroll = other.view as? UIScrollView, let root else { return false }
        return scroll.isDescendant(of: root) && other === scroll.panGestureRecognizer
    }

    @objc func move(_ sender: UIPanGestureRecognizer) {
        switch sender.state {
        case .began:
            interrupt()
            origin = progress
        case .changed:
            apply(min(1, max(0, origin + sender.translation(in: root).x / max(1, width))))
        case .ended, .failed, .cancelled:
            let speed = sender.velocity(in: root).x
            settle(abs(speed) > 500 ? speed > 0 : progress > 0.5, speed: speed, notify: true)
        default: break
        }
    }
}

private func drawer(_ handle: UnsafeMutableRawPointer) -> DrawerBinding {
    Unmanaged<DrawerBinding>.fromOpaque(handle).takeUnretainedValue()
}
@_cdecl("rnkit_drawer_new")
public func newDrawer(_ view: UnsafeMutableRawPointer, _ token: UInt64, _ toggle: @escaping @convention(c) (UInt64) -> Void) -> UnsafeMutableRawPointer {
    let root = Unmanaged<UIView>.fromOpaque(view).takeUnretainedValue()
    return Unmanaged.passRetained(DrawerBinding(root: root) { toggle(token) }).toOpaque()
}
@_cdecl("rnkit_drawer_mount")
public func mountDrawer(_ raw: UnsafeMutableRawPointer, _ view: UnsafeMutableRawPointer) {
    drawer(raw).mount(Unmanaged<UIView>.fromOpaque(view).takeUnretainedValue())
}
@_cdecl("rnkit_drawer_configure")
public func configureDrawer(_ raw: UnsafeMutableRawPointer, _ width: UInt16, _ radius: UInt16, _ edge: UInt16,
                           _ duration: UInt32, _ open: UInt8, _ swipe: UInt8, _ haptics: UInt8, _ overlay: UInt8, _ scrim: UInt32, _ argb: UInt32) {
    let d = drawer(raw)
    d.width = CGFloat(width)
    d.radius = CGFloat(radius)
    d.edge = CGFloat(edge)
    d.duration = Double(duration) / 1000
    d.haptics = haptics != 0
    d.pan.isEnabled = swipe != 0
    d.shadow.layer.shadowColor = UIColor(red: CGFloat((argb >> 16) & 255)/255, green: CGFloat((argb >> 8) & 255)/255,
                                         blue: CGFloat(argb & 255)/255, alpha: 1).cgColor
    d.overlay = overlay != 0
    d.shadow.layer.shadowOpacity = d.overlay ? 0 : Float(argb >> 24) / 255
    if d.overlay {
        d.shadow.backgroundColor = UIColor(red: CGFloat((scrim >> 16) & 255)/255, green: CGFloat((scrim >> 8) & 255)/255,
                                           blue: CGFloat(scrim & 255)/255, alpha: CGFloat(scrim >> 24)/255)
    }
    let next = open != 0
    if d.page == nil { d.open = next }
    else if d.open != next || duration == 0 { d.settle(next, speed: 0, notify: false) }
}
@_cdecl("rnkit_drawer_drop")
public func dropDrawer(_ raw: UnsafeMutableRawPointer) {
    let d = Unmanaged<DrawerBinding>.fromOpaque(raw).takeRetainedValue()
    d.animator?.stopAnimation(true)
    d.root?.removeGestureRecognizer(d.pan)
    d.root?.removeGestureRecognizer(d.tap)
    d.backdrop.removeFromSuperview()
    d.shadow.removeFromSuperview()
}
