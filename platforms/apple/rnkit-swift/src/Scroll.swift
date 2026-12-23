// The OS owns measurement, deceleration, gesture arbitration and hit testing.
public typealias ScrollReport = @convention(c) (UInt64, Double, Double) -> Void

#if os(macOS)
import AppKit
private typealias ScrollChild = NSView

// A top-left document keeps the initial viewport at the beginning even
// when more content is measured after mounting.
private final class Document: NSView {
    override var isFlipped: Bool { true }
}
private final class Clip: NSClipView {
    override var isFlipped: Bool { true }
}
private final class Viewport: NSScrollView {
    var horizontal = false
    var token: UInt64 = 0
    var report: ScrollReport?
    func setup(_ indicators: Bool) {
        contentView = Clip()
        drawsBackground = false
        borderType = .noBorder
        hasHorizontalScroller = indicators && horizontal
        hasVerticalScroller = indicators && !horizontal
        autohidesScrollers = true
        horizontalScrollElasticity = horizontal ? .automatic : .none
        verticalScrollElasticity = horizontal ? .none : .automatic
        let doc = Document()
        doc.translatesAutoresizingMaskIntoConstraints = false
        documentView = doc
        doc.leadingAnchor.constraint(equalTo: contentView.leadingAnchor).isActive = true
        doc.topAnchor.constraint(equalTo: contentView.topAnchor).isActive = true
        let cross = horizontal ? doc.heightAnchor : doc.widthAnchor
        cross.constraint(equalTo: horizontal ? contentView.heightAnchor : contentView.widthAnchor).isActive = true
        if report != nil {
            contentView.postsBoundsChangedNotifications = true
            NotificationCenter.default.addObserver(self, selector: #selector(moved),
                name: NSView.boundsDidChangeNotification, object: contentView)
        }
    }
    func attach(_ child: NSView, fill: Bool) {
        guard let doc = documentView else { return }
        doc.addSubview(child)
        if fill {
            let axis = horizontal ? child.widthAnchor : child.heightAnchor
            let viewport = horizontal ? contentView.widthAnchor : contentView.heightAnchor
            axis.constraint(greaterThanOrEqualTo: viewport).isActive = true
        }
        NSLayoutConstraint.activate([
            child.topAnchor.constraint(equalTo: doc.topAnchor),
            child.bottomAnchor.constraint(equalTo: doc.bottomAnchor),
            child.leadingAnchor.constraint(equalTo: doc.leadingAnchor),
            child.trailingAnchor.constraint(equalTo: doc.trailingAnchor)
        ])
    }
    private var maximum: CGFloat {
        guard let doc = documentView else { return 0 }
        return max(0, horizontal ? doc.frame.width - contentSize.width : doc.frame.height - contentSize.height)
    }
    @objc private func moved() {
        let pt = contentView.bounds.origin
        report?(token, horizontal ? pt.x : pt.y, maximum)
    }
    func jump(_ target: Int64) {
        window?.contentView?.layoutSubtreeIfNeeded()
        layoutSubtreeIfNeeded()
        let value = target < 0 ? maximum : min(maximum, CGFloat(target))
        contentView.scroll(to: horizontal ? CGPoint(x: value, y: 0) : CGPoint(x: 0, y: value))
        reflectScrolledClipView(contentView)
    }
}
#else
import UIKit
private typealias ScrollChild = UIView
@MainActor func verticalViewport(_ view: UIView) -> UIScrollView? {
    guard let scroll = view as? Viewport, !scroll.horizontal else { return nil }
    return scroll
}

private final class Viewport: UIScrollView, UIScrollViewDelegate {
    var horizontal = false
    var token: UInt64 = 0
    var report: ScrollReport?
    func setup(_ indicators: Bool) {
        contentInsetAdjustmentBehavior = .never
        showsHorizontalScrollIndicator = indicators && horizontal
        showsVerticalScrollIndicator = indicators && !horizontal
        canCancelContentTouches = true
        // During a one-frame flick UIKit can deliver the touch-up before
        // it cancels the button. Let the native pan resolve first. A tap
        // still ends as soon as the recognizer fails on finger-up.
        panGestureRecognizer.delaysTouchesEnded = true
        if report != nil { delegate = self }
    }
    // A pan that starts over a control must still be able to scroll.
    override func touchesShouldCancel(in view: UIView) -> Bool {
        // A slider keeps its drag.
        (view is UIControl && !(view is UISlider)) || super.touchesShouldCancel(in: view)
    }
    func attach(_ child: UIView, fill: Bool) {
        addSubview(child)
        let doc = contentLayoutGuide
        let frame = frameLayoutGuide
        if fill {
            let axis = horizontal ? child.widthAnchor : child.heightAnchor
            let viewport = horizontal ? frame.widthAnchor : frame.heightAnchor
            axis.constraint(greaterThanOrEqualTo: viewport).isActive = true
        }
        let cross = horizontal ? child.heightAnchor : child.widthAnchor
        NSLayoutConstraint.activate([
            child.topAnchor.constraint(equalTo: doc.topAnchor),
            child.bottomAnchor.constraint(equalTo: doc.bottomAnchor),
            child.leadingAnchor.constraint(equalTo: doc.leadingAnchor),
            child.trailingAnchor.constraint(equalTo: doc.trailingAnchor),
            cross.constraint(equalTo: horizontal ? frame.heightAnchor : frame.widthAnchor)
        ])
    }
    private var origin: CGFloat {
        horizontal ? -adjustedContentInset.left : -adjustedContentInset.top
    }
    private var maximum: CGFloat {
        let end = horizontal ? contentSize.width - bounds.width + adjustedContentInset.right
                             : contentSize.height - bounds.height + adjustedContentInset.bottom
        return max(0, end - origin)
    }
    func scrollViewDidScroll(_ scrollView: UIScrollView) {
        let position = (horizontal ? contentOffset.x : contentOffset.y) - origin
        report?(token, position, maximum)
    }
    /// The person can pull the content down to load it again. The control
    /// of the system shows work for as long as the app says so.
    func refreshing(_ on: Bool) {
        if refreshControl == nil {
            let control = UIRefreshControl()
            control.addTarget(self, action: #selector(pulled), for: .valueChanged)
            refreshControl = control
            // Content shorter than the view can be pulled too.
            alwaysBounceVertical = true
        }
        guard let control = refreshControl, control.isRefreshing != on else { return }
        if on { control.beginRefreshing() } else { control.endRefreshing() }
    }
    // No position is infinite: this says that the person pulled.
    @objc private func pulled() { report?(token, .infinity, .infinity) }
    // A send can request the end just before the keyboard changes the
    // viewport. Follow that resize only while the explicit end still holds.
    private var endHeight: CGFloat?
    override func layoutSubviews() {
        super.layoutSubviews()
        guard let height = endHeight else { return }
        if isDragging || isDecelerating {
            endHeight = nil
        } else if bounds.height != height {
            endHeight = bounds.height
            setContentOffset(CGPoint(x: contentOffset.x, y: origin + maximum), animated: false)
        } else if abs(contentOffset.y - origin - maximum) > 0.5 {
            endHeight = nil
        }
    }
    func jump(_ target: Int64) {
        endHeight = nil
        superview?.layoutIfNeeded()
        layoutIfNeeded()
        let value = origin + (target < 0 ? maximum : min(maximum, CGFloat(target)))
        if target < 0 && !horizontal { endHeight = bounds.height }
        setContentOffset(horizontal ? CGPoint(x: value, y: 0) : CGPoint(x: 0, y: value), animated: false)
    }
}
#endif

@_cdecl("rnkit_scroll_create")
public func makeViewport(_ horizontal: Bool, _ indicators: Bool, _ bounce: Bool, _ lock: Bool, _ token: UInt64,
                         _ report: ScrollReport?) -> UnsafeMutableRawPointer {
    let view = Viewport(frame: .zero)
    view.horizontal = horizontal
    view.report = report
    view.token = token
    view.setup(indicators)
    #if os(macOS)
    if !bounce {
        view.horizontalScrollElasticity = .none
        view.verticalScrollElasticity = .none
    }
    #else
    view.bounces = bounce
    view.isDirectionalLockEnabled = lock
    #endif
    return Unmanaged.passRetained(view).toOpaque()
}

@_cdecl("rnkit_scroll_attach")
public func attachViewport(_ raw: UnsafeMutableRawPointer, _ child: UnsafeMutableRawPointer, _ fillWidth: Bool, _ fillHeight: Bool) {
    let view = Unmanaged<Viewport>.fromOpaque(raw).takeUnretainedValue()
    view.attach(Unmanaged<ScrollChild>.fromOpaque(child).takeUnretainedValue(), fill: view.horizontal ? fillWidth : fillHeight)
}

@_cdecl("rnkit_scroll_refreshing")
public func refreshViewport(_ raw: UnsafeMutableRawPointer, _ on: Bool) {
    #if os(iOS)
    Unmanaged<Viewport>.fromOpaque(raw).takeUnretainedValue().refreshing(on)
    #endif
}

/// What a view asks of the scroll view around it: 1 to be shown, 2 to keep
/// still, 3 to go to the start, and 0 for nothing any more.
@MainActor @_cdecl("rnkit_scroll_around")
public func scrollAround(_ raw: UnsafeMutableRawPointer, _ ask: UInt8) {
    #if os(macOS)
    let view = Unmanaged<NSView>.fromOpaque(raw).takeUnretainedValue()
    guard ask & 1 == 1 else { return }
    // The view has its place after the changes of this turn.
    DispatchQueue.main.async { [weak view] in
        guard let view, let scroll = view.enclosingScrollView else { return }
        view.window?.layoutIfNeeded()
        if ask == 1 { view.scrollToVisible(view.bounds) }
        else if let content = scroll.documentView {
            content.scroll(NSPoint(x: 0, y: content.isFlipped ? 0 : content.bounds.maxY))
        }
    }
    #else
    let view = Unmanaged<UIView>.fromOpaque(raw).takeUnretainedValue()
    func around(_ view: UIView) -> UIScrollView? {
        var above = view.superview
        while let now = above, !(now is UIScrollView) { above = now.superview }
        return above as? UIScrollView
    }
    switch ask {
    case 1:
        // The view has its place after the changes of this turn.
        DispatchQueue.main.async { [weak view] in
            guard let view, view.window != nil, let scroll = around(view) else { return }
            scroll.layoutIfNeeded()
            scroll.scrollRectToVisible(view.convert(view.bounds, to: scroll), animated: true)
        }
    case 3:
        guard let scroll = around(view) else { return }
        let inset = scroll.adjustedContentInset
        scroll.setContentOffset(CGPoint(x: -inset.left, y: -inset.top), animated: false)
    default:
        around(view)?.isScrollEnabled = ask != 2
    }
    #endif
}

@_cdecl("rnkit_scroll_to")
public func jumpViewport(_ raw: UnsafeMutableRawPointer, _ target: Int64) {
    let view = Unmanaged<Viewport>.fromOpaque(raw).takeUnretainedValue()
    view.jump(target)
}
