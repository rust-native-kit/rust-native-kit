// A retained page keeps its native controls. A hidden page leaves the
// layout and accessibility trees until the renderer restores its constraints.
#if os(macOS)
import AppKit
private typealias PageView = NSView
#else
import UIKit
private typealias PageView = UIView
#endif

/// An app's own transition. Offsets are fractions of the page.
struct PageMotion {
    struct Pose {
        let x, y, opacity, scale: CGFloat
        static let rest = Pose(x: 0, y: 0, opacity: 1, scale: 1)
    }
    let enter, exit: Pose
    let curve: Int
    let points: [Float]
    let duration, delay: TimeInterval

    init(_ p: UnsafePointer<Float>) {
        func pose(_ i: Int) -> Pose {
            Pose(x: CGFloat(p[i]), y: CGFloat(p[i + 1]), opacity: CGFloat(p[i + 2]), scale: CGFloat(p[i + 3]))
        }
        enter = pose(0)
        exit = pose(4)
        curve = Int(p[8])
        points = curve == 5 ? [p[11],p[12],p[13],p[14]] : []
        duration = TimeInterval(p[9]) / 1000
        delay = TimeInterval(p[10]) / 1000
    }

    /// Where the arriving page starts and where the leaving page ends.
    func poses(back: Bool) -> (arrive: Pose, leave: Pose) {
        back ? (exit, enter) : (enter, exit)
    }

    #if !os(macOS)
    func place(_ view: UIView, at pose: Pose) {
        let rtl = view.effectiveUserInterfaceLayoutDirection == .rightToLeft
        view.transform = CGAffineTransform(translationX: pose.x * view.bounds.width * (rtl ? -1 : 1),
                                           y: pose.y * view.bounds.height)
            .scaledBy(x: max(pose.scale, 0.001), y: max(pose.scale, 0.001))
        view.alpha = pose.opacity
    }

    /// A finger sets the pace itself, so nothing may delay or bend it.
    @discardableResult
    func run(interactive: Bool = false, _ changes: @escaping () -> Void,
             completion: @escaping () -> Void) -> UIViewPropertyAnimator? {
        if interactive {
            UIView.animate(withDuration: max(duration, 0.1), delay: 0, options: [.curveLinear],
                           animations: changes) { _ in completion() }
            return nil
        }
        let animator: UIViewPropertyAnimator
        if curve == 5 {
            animator = UIViewPropertyAnimator(duration: duration,
                controlPoint1: CGPoint(x: CGFloat(points[0]), y: CGFloat(points[1])),
                controlPoint2: CGPoint(x: CGFloat(points[2]), y: CGFloat(points[3])), animations: changes)
        } else if curve == 4 {
            animator = UIViewPropertyAnimator(duration: duration, dampingRatio: 0.78, animations: changes)
        } else {
            let curves: [UIView.AnimationCurve] = [.linear, .easeIn, .easeOut, .easeInOut]
            animator = UIViewPropertyAnimator(duration: duration, curve: curves[min(max(curve, 0), 3)],
                                              animations: changes)
        }
        animator.addCompletion { _ in completion() }
        animator.startAnimation(afterDelay: delay)
        return animator
    }
    #else
    func animation(_ view: NSView, from: Pose, to: Pose, flipped: Bool) -> CAAnimation {
        let size = view.bounds.size
        let anchor = view.layer?.anchorPoint ?? .zero
        let center = CGPoint(x: (0.5 - anchor.x) * size.width, y: (0.5 - anchor.y) * size.height)
        let rtl = view.userInterfaceLayoutDirection == .rightToLeft
        func matrix(_ pose: Pose) -> CATransform3D {
            let scale = max(pose.scale, 0.001)
            var t = CATransform3DMakeTranslation(-center.x, -center.y, 0)
            t = CATransform3DConcat(t, CATransform3DMakeScale(scale, scale, 1))
            return CATransform3DConcat(t, CATransform3DMakeTranslation(
                center.x + pose.x * size.width * (rtl ? -1 : 1),
                center.y + pose.y * size.height * (flipped ? 1 : -1), 0))
        }
        let move = CABasicAnimation(keyPath: "transform")
        move.fromValue = matrix(from)
        move.toValue = matrix(to)
        let fade = CABasicAnimation(keyPath: "opacity")
        fade.fromValue = from.opacity
        fade.toValue = to.opacity
        let group = CAAnimationGroup()
        group.animations = [move, fade]
        group.duration = duration
        group.beginTime = delay > 0 ? CACurrentMediaTime() + delay : 0
        group.fillMode = .both
        group.isRemovedOnCompletion = false
        let curves: [CAMediaTimingFunctionName] = [.linear, .easeIn, .easeOut, .easeInEaseOut]
        group.timingFunction = curve == 5 ? CAMediaTimingFunction(controlPoints: points[0],points[1],points[2],points[3]) : curve == 4 ? CAMediaTimingFunction(controlPoints: 0.16, 1.26, 0.33, 1)
            : CAMediaTimingFunction(name: curves[min(max(curve, 0), 3)])
        return group
    }
    #endif
}

#if os(macOS)
private final class PageCover: NSImageView {
    override func hitTest(_ point: NSPoint) -> NSView? { nil }
    override func isAccessibilityElement() -> Bool { false }
}
#endif

/// Plays a transition in a container that no system controller owns. A picture
/// stands in for the old page, whose views are hidden or gone by then.
private final class PageSwap: NSObject {
    private static let live = NSHashTable<PageSwap>.weakObjects()
    private let deck: PageView
    private let cover: PageView
    private let motion: PageMotion
    private let back: Bool
    private weak var page: PageView?
    private var clips: Bool?
    #if !os(macOS)
    private weak var animator: UIViewPropertyAnimator?
    private var transform = CGAffineTransform.identity
    private var opacity: CGFloat = 1
    #endif
    private var finished = false

    init?(_ deck: PageView, _ old: PageView, _ motion: PageMotion, _ back: Bool) {
        // A faster change ends the one before it.
        for other in Self.live.allObjects where other.deck === deck { other.finish() }
        guard deck.window != nil, !old.bounds.isEmpty else { return nil }
        #if os(macOS)
        guard let image = old.bitmapImageRepForCachingDisplay(in: old.bounds) else { return nil }
        old.cacheDisplay(in: old.bounds, to: image)
        let picture = NSImage(size: old.bounds.size)
        picture.addRepresentation(image)
        let view = PageCover(frame: deck.convert(old.bounds, from: old))
        view.image = picture
        view.imageScaling = .scaleNone
        view.wantsLayer = true
        cover = view
        #else
        guard let view = old.snapshotView(afterScreenUpdates: false) else { return nil }
        view.frame = deck.convert(old.bounds, from: old)
        view.isUserInteractionEnabled = false
        view.accessibilityElementsHidden = true
        cover = view
        #endif
        self.deck = deck
        self.motion = motion
        self.back = back
        super.init()
        Self.live.add(self)
        deck.addSubview(cover)
    }

    func play(_ page: PageView) {
        guard !finished else { return }
        self.page = page
        let (arrive, leave) = motion.poses(back: back)
        #if os(macOS)
        deck.wantsLayer = true
        page.wantsLayer = true
        deck.addSubview(cover, positioned: back ? .above : .below, relativeTo: page)
        deck.layoutSubtreeIfNeeded()
        clips = deck.layer?.masksToBounds ?? false
        deck.layer?.masksToBounds = true
        CATransaction.begin()
        CATransaction.setCompletionBlock { self.finish() }
        page.layer?.add(motion.animation(page, from: arrive, to: .rest, flipped: deck.isFlipped), forKey: "rnkit.page")
        cover.layer?.add(motion.animation(cover, from: .rest, to: leave, flipped: deck.isFlipped), forKey: "rnkit.page")
        CATransaction.commit()
        #else
        if back { deck.bringSubviewToFront(cover) } else { deck.insertSubview(cover, belowSubview: page) }
        clips = deck.clipsToBounds
        deck.clipsToBounds = true
        UIView.performWithoutAnimation {
            deck.layoutIfNeeded()
            transform = page.transform
            opacity = page.alpha
            motion.place(page, at: arrive)
            page.transform = transform.concatenating(page.transform)
            page.alpha *= opacity
        }
        animator = motion.run({
            page.transform = self.transform
            page.alpha = self.opacity
            self.motion.place(self.cover, at: leave)
        }, completion: { self.finish() })
        #endif
    }

    func finish() {
        guard !finished else { return }
        finished = true
        Self.live.remove(self)
        cover.removeFromSuperview()
        guard let clips else { return }
        #if os(macOS)
        page?.layer?.removeAnimation(forKey: "rnkit.page")
        deck.layer?.masksToBounds = clips
        #else
        // The page can have its own timeline and a system rotation in flight.
        // Interrupt only this swap, even when a delayed animation hasn't begun.
        if let animator, animator.state == .active {
            animator.stopAnimation(true)
            UIView.performWithoutAnimation {
                page?.transform = transform
                page?.alpha = opacity
            }
        }
        deck.clipsToBounds = clips
        #endif
    }

    static func resized(_ root: PageView) {
        // An outgoing snapshot is valid only at its original window size.
        for swap in live.allObjects where swap.deck === root || swap.deck.isDescendant(of: root) {
            swap.finish()
        }
    }
}

#if os(macOS)
func finishPageSwaps(in root: NSView) { PageSwap.resized(root) }
#else
func finishPageSwaps(in root: UIView) { PageSwap.resized(root) }
#endif

@_cdecl("rnkit_page_capture")
public func pageCapture(_ ptr: UnsafeMutableRawPointer, _ page: UnsafeMutableRawPointer,
                        _ parts: UnsafePointer<Float>,
                        _ back: Bool) -> UnsafeMutableRawPointer? {
    let deck = Unmanaged<PageView>.fromOpaque(ptr).takeUnretainedValue()
    let old = Unmanaged<PageView>.fromOpaque(page).takeUnretainedValue()
    return PageSwap(deck, old, PageMotion(parts), back).map { Unmanaged.passRetained($0).toOpaque() }
}

@_cdecl("rnkit_page_play")
public func pagePlay(_ ptr: UnsafeMutableRawPointer, _ page: UnsafeMutableRawPointer?) {
    let swap = Unmanaged<PageSwap>.fromOpaque(ptr).takeRetainedValue()
    if let page {
        swap.play(Unmanaged<PageView>.fromOpaque(page).takeUnretainedValue())
    } else {
        swap.finish()
    }
}

private final class PageBack: NSObject {
    private static let live = NSHashTable<PageBack>.weakObjects()
    let page: PageView
    let before: PageView
    let deck: PageView
    var action: (() -> Void)?
    #if os(macOS)
    var monitor: Any?
    #else
    // The VM can deliver the committed back on a later turn. Keep the
    // acknowledgement on this gesture until its page leaves the stack.
    private var revealed = false
    static func consumeReveal(_ view: UIView) -> Bool {
        guard let owner = live.allObjects.first(where: { $0.deck === view && $0.revealed }) else {
            return false
        }
        owner.revealed = false
        return true
    }
    var edge: UIScreenEdgePanGestureRecognizer?
    var finish: UIViewPropertyAnimator?
    var preview: UIView?
    var lastMove: CFTimeInterval = 0
    var direction: CGFloat = 1
    #endif

    init(_ root: PageView, _ page: PageView, _ before: PageView,
         _ deck: PageView, _ action: @escaping () -> Void) {
        self.page = page
        self.before = before
        self.deck = deck
        self.action = action
        super.init()
        Self.live.add(self)
        #if os(macOS)
        monitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] key in
            guard let self, key.keyCode == 53, !key.isARepeat,
                  key.window === page.window, !(key.window?.firstResponder is NSTextView),
                  key.modifierFlags.intersection([.command, .option, .control, .shift]).isEmpty,
                  self.isFront(), let fire = self.action else { return key }
            fire()
            return nil
        }
        #else
        let gesture = UIScreenEdgePanGestureRecognizer(target: self, action: #selector(pan(_:)))
        direction = root.effectiveUserInterfaceLayoutDirection == .rightToLeft ? -1 : 1
        gesture.edges = direction < 0 ? .right : .left
        gesture.delegate = self
        root.addGestureRecognizer(gesture)
        edge = gesture
        #endif
    }

    func isFront() -> Bool {
        guard page.superview === deck, page.window != nil, action != nil else { return false }
        return !Self.live.allObjects.contains { other in
            other !== self && other.action != nil && other.page.isDescendant(of: page)
        }
    }

    func invalidate() {
        Self.live.remove(self)
        action = nil
        #if os(macOS)
        if let monitor { NSEvent.removeMonitor(monitor) }
        monitor = nil
        #else
        if let edge {
            edge.delegate = nil
            edge.view?.removeGestureRecognizer(edge)
        }
        edge = nil
        restore()
        #endif
    }
}

#if !os(macOS)
extension PageBack: UIGestureRecognizerDelegate {
    func gestureRecognizerShouldBegin(_ gestureRecognizer: UIGestureRecognizer) -> Bool {
        guard isFront(), finish == nil, preview == nil, let edge, let root = edge.view,
              page.window === root.window, before.superview == nil else { return false }
        let v = edge.velocity(in: root)
        return v.x * direction > abs(v.y)
    }

    // Reveal the retained previous view only for the lifetime of the gesture.
    // Neither its state nor its navigation history is changed by a cancellation.
    func beginPreview() {
        guard preview == nil, before.superview == nil else { return }
        let clip = UIView()
        clip.clipsToBounds = true
        clip.isUserInteractionEnabled = false
        clip.accessibilityElementsHidden = true
        preview = clip
        before.translatesAutoresizingMaskIntoConstraints = true
        if before.bounds.isEmpty {
            before.bounds.size = before.systemLayoutSizeFitting(UIView.layoutFittingCompressedSize)
        }
        deck.insertSubview(clip, belowSubview: page)
        clip.addSubview(before)
        before.layoutIfNeeded()
    }

    func move(_ part: CGFloat) {
        guard let clip = preview else { return }
        let size = before.bounds.size
        let middle = CGPoint(x: deck.bounds.midX, y: deck.bounds.midY)
        let reduced = UIAccessibility.isReduceMotionEnabled
        let distance = (edge?.view?.bounds.width ?? page.bounds.width) * part
        // The default background is transparent. Reveal the previous content
        // only in the space vacated by this page, including in a narrow pane.
        let available = max(0, distance + (size.width - page.bounds.width) / 2)
        let reveal = reduced ? size.width : min(size.width * part, available)
        let offset = direction < 0 ? size.width - reveal : 0
        clip.frame = CGRect(x: middle.x - size.width / 2 + offset, y: middle.y - size.height / 2,
                            width: reveal, height: size.height)
        let parallax = reduced ? 0 : (part - 1) * size.width * direction * 0.22
        before.center = CGPoint(x: size.width / 2 - offset + parallax, y: size.height / 2)
        page.transform = reduced ? .identity : CGAffineTransform(translationX: distance * direction, y: 0)
        page.alpha = reduced ? max(0, 1 - 2 * part) : 1
        clip.alpha = reduced ? max(0, 2 * part - 1) : 1
    }

    func restore() {
        finish?.stopAnimation(true)
        finish = nil
        guard let clip = preview else { return }
        preview = nil
        before.removeFromSuperview()
        clip.removeFromSuperview()
        before.translatesAutoresizingMaskIntoConstraints = false
        page.transform = .identity
        page.alpha = 1
    }

    @objc func pan(_ pan: UIScreenEdgePanGestureRecognizer) {
        guard let root = pan.view, action != nil, finish == nil else { return }
        let width = max(root.bounds.width, 1)
        let fraction = max(0, min(1, pan.translation(in: root).x * direction / width))
        switch pan.state {
        case .began, .changed:
            lastMove = CACurrentMediaTime()
            beginPreview()
            move(fraction)
        case .ended, .failed, .cancelled:
            guard preview != nil else { return }
            // An edge recognizer can still report its last movement velocity
            // after a long stationary hold. Only project a fresh flick.
            let idle = CACurrentMediaTime() - lastMove
            let weight = CGFloat(max(0, min(1, (0.12 - idle) / 0.08)))
            let speed = pan.velocity(in: root).x * direction * weight
            let accept = pan.state == .ended && (fraction + speed * 0.18 / width > 0.43)
            let target: CGFloat = accept ? 1 : 0
            let duration = UIAccessibility.isReduceMotionEnabled ? 0.08 :
                TimeInterval(max(0.10, min(0.26, 0.35 * abs(target - fraction))))
            let animation = UIViewPropertyAnimator(duration: duration, curve: .easeOut) { [weak self] in
                self?.move(target)
            }
            finish = animation
            animation.addCompletion { [weak self] position in
                guard let self else { return }
                self.finish = nil
                let send = accept && position == .end && self.isFront()
                self.restore()
                if send {
                    self.revealed = true
                    self.action?()
                }
            }
            animation.startAnimation()
        default: break
        }
    }
}
// Embedded stacks may occupy only part of a view controller. Animate the
// existing layer transaction rather than replacing the parent controller.
@_cdecl("rnkit_page_transition")
public func pageTransition(_ ptr: UnsafeMutableRawPointer, _ direction: Int32) {
    let deck = Unmanaged<UIView>.fromOpaque(ptr).takeUnretainedValue()
    guard deck.window != nil, !deck.bounds.isEmpty, (direction >= 0 || !PageBack.consumeReveal(deck)),
          UIView.areAnimationsEnabled, !UIAccessibility.isReduceMotionEnabled else { return }
    let animation = CATransition()
    if direction != 0 {
        animation.type = .push
        let rtl = deck.effectiveUserInterfaceLayoutDirection == .rightToLeft
        animation.subtype = (direction > 0) != rtl ? .fromRight : .fromLeft
    } else {
        animation.type = .fade
    }
    animation.duration = CATransaction.animationDuration()
    deck.layer.add(animation, forKey: "rnkit.page")
}

@_cdecl("rnkit_page_resign")
public func pageResign(_ ptr: UnsafeMutableRawPointer) {
    let editor = Unmanaged<UIView>.fromOpaque(ptr).takeUnretainedValue()
    // Commit pending constraints outside the keyboard animation. Leave the
    // keyboard itself under UIKit's normal timing.
    UIView.performWithoutAnimation { editor.window?.layoutIfNeeded() }
    editor.resignFirstResponder()
}

// A restored detail page hides the tab bar while its stack is still new. UIKit
// animates that and takes every unfinished frame along, so finish them first.
@_cdecl("rnkit_page_settle")
public func pageSettle(_ ptr: UnsafeMutableRawPointer) {
    let root = Unmanaged<UIView>.fromOpaque(ptr).takeUnretainedValue()
    guard root.window != nil else { return }
    UIView.performWithoutAnimation { root.layoutIfNeeded() }
}
#endif

@_cdecl("rnkit_page_set")
public func pageSet(_ host: UnsafeMutableRawPointer, _ stack: UnsafeMutableRawPointer,
                    _ current: UnsafeMutableRawPointer, _ previous: UnsafeMutableRawPointer?,
                    _ visible: Bool, _ text: UnsafePointer<UInt8>, _ length: Int,
                    _ token: UInt64, _ report: @escaping PresentationReport) -> UnsafeMutableRawPointer? {
    let deck = Unmanaged<PageView>.fromOpaque(stack).takeUnretainedValue()
    let page = Unmanaged<PageView>.fromOpaque(current).takeUnretainedValue()
    if !visible {
        if page.superview === deck {
            #if !os(macOS)
            // Resigning the first responder can synchronously start a keyboard
            // animation. Size the incoming sibling before UIKit collects frames.
            UIView.performWithoutAnimation { deck.layoutIfNeeded() }
            page.endEditing(true)
            #endif
            page.removeFromSuperview()
        }
        return nil
    }
    guard page.superview === deck else { return nil }
    if length > 0 {
        let title = String(decoding: UnsafeBufferPointer(start: text, count: length), as: UTF8.self)
        #if os(macOS)
        page.setAccessibilityLabel(title)
        #else
        page.accessibilityLabel = title
        #endif
    }
    guard let previous else { return nil }
    let root = Unmanaged<PageView>.fromOpaque(host).takeUnretainedValue()
    let before = Unmanaged<PageView>.fromOpaque(previous).takeUnretainedValue()
    let binding = PageBack(root, page, before, deck) { report(token) }
    return Unmanaged.passRetained(binding).toOpaque()
}

@_cdecl("rnkit_page_release")
public func pageRelease(_ owner: UnsafeMutableRawPointer) {
    Unmanaged<PageBack>.fromOpaque(owner).takeRetainedValue().invalidate()
}
