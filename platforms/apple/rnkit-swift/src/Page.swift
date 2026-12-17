// A retained page keeps its native controls. A hidden page leaves the
// layout and accessibility trees until the renderer restores its constraints.
#if os(macOS)
import AppKit
private typealias PageView = NSView
#else
import UIKit
private typealias PageView = UIView
#endif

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
