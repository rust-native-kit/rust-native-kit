import UIKit

// Each RNKit page keeps its original native subtree. UIKit owns the stack,
// including interactive cancellation, the navigation bar and the tab bar.
public typealias TabReport = @convention(c) (UInt64, Int, Int) -> Void

@MainActor
private final class TabPage: UIViewController {
    var pageID: UInt64 = 0
    var fixedHeader = false
    /// The app's own transition. It plays again when this page closes.
    var motion: PageMotion?
    private weak var content: UIView?
    private var primary: UIScrollView?
    private var alignFirstRow = false
    private var edges: [NSLayoutConstraint] = []

    func mount(_ page: UIView, id: UInt64) {
        guard pageID != id else { return }
        content?.removeFromSuperview()
        pageID = id
        content = page
        page.removeFromSuperview()
        view.addSubview(page)
        NSLayoutConstraint.activate([
            page.leadingAnchor.constraint(equalTo: view.safeAreaLayoutGuide.leadingAnchor),
            page.trailingAnchor.constraint(equalTo: view.safeAreaLayoutGuide.trailingAnchor)
        ])
        updateEdges(page, force: true)
    }

    // A keyed branch can replace the viewport without replacing this controller.
    override func viewWillLayoutSubviews() {
        super.viewWillLayoutSubviews()
        if let content { updateEdges(content, force: false) }
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        // In a newly mounted tab the first inset can arrive after the
        // scroll view was laid out at zero. Never reset a retained offset.
        guard alignFirstRow, let scroll = primary, scroll.adjustedContentInset.top > 0 else { return }
        alignFirstRow = false
        if scroll.contentOffset.y == 0 && !scroll.isTracking && !scroll.isDecelerating {
            scroll.contentOffset.y = -scroll.adjustedContentInset.top
        }
    }

    private func viewport(in page: UIView) -> UIScrollView? {
        #if RNKIT_SCROLL
        var node = page
        while !(node is UIScrollView), node.subviews.count == 1 {
            node = node.subviews[0]
        }
        return verticalViewport(node)
        #else
        return nil
        #endif
    }

    private func updateEdges(_ page: UIView, force: Bool) {
        let scroll = viewport(in: page)
        guard force || primary !== scroll else { return }
        NSLayoutConstraint.deactivate(edges)
        primary = scroll
        alignFirstRow = scroll?.contentOffset.y == 0
        let safe = view.safeAreaLayoutGuide
        let top = scroll == nil ? safe.topAnchor : view.topAnchor
        var bottom = scroll == nil ? safe.bottomAnchor : view.bottomAnchor
        if #available(iOS 17, *) {
            view.keyboardLayoutGuide.usesBottomSafeArea = scroll == nil
            bottom = view.keyboardLayoutGuide.topAnchor
        } else if #available(iOS 15, *), scroll == nil {
            bottom = view.keyboardLayoutGuide.topAnchor
        }
        edges = [page.topAnchor.constraint(equalTo: top), page.bottomAnchor.constraint(equalTo: bottom)]
        NSLayoutConstraint.activate(edges)
        scroll?.contentInsetAdjustmentBehavior = .always
        if #available(iOS 26, *), fixedHeader {
            scroll?.topEdgeEffect.style = .soft
        }
        if #available(iOS 15, *) {
            setContentScrollView(scroll, for: .top)
            setContentScrollView(scroll, for: .bottom)
        }
    }
}

@MainActor
private final class PageAnimator: NSObject, UIViewControllerAnimatedTransitioning {
    let motion: PageMotion
    let back: Bool
    init(_ motion: PageMotion, back: Bool) {
        self.motion = motion
        self.back = back
    }

    func transitionDuration(using context: UIViewControllerContextTransitioning?) -> TimeInterval {
        motion.duration + motion.delay
    }

    func animateTransition(using context: UIViewControllerContextTransitioning) {
        guard let controller = context.viewController(forKey: .to), let to = context.view(forKey: .to),
              let from = context.view(forKey: .from) else {
            context.completeTransition(!context.transitionWasCancelled)
            return
        }
        let (arrive, leave) = motion.poses(back: back)
        let box = context.containerView
        UIView.performWithoutAnimation {
            to.frame = context.finalFrame(for: controller)
            if back { box.insertSubview(to, belowSubview: from) } else { box.addSubview(to) }
            to.layoutIfNeeded()
            motion.place(to, at: arrive)
        }
        motion.run(interactive: context.isInteractive, {
            self.motion.place(to, at: .rest)
            self.motion.place(from, at: leave)
        }, completion: {
            self.motion.place(to, at: .rest)
            self.motion.place(from, at: .rest)
            context.completeTransition(!context.transitionWasCancelled)
        })
    }
}

/// UIKit turns its edge swipe off as soon as a delegate has this method, even
/// when it returns nil. Keep it out of the delegate of every other page.
@MainActor
private final class CustomTransitions: NSObject, UINavigationControllerDelegate, UIGestureRecognizerDelegate {
    weak var container: TabContainer?
    private var interaction: UIPercentDrivenInteractiveTransition?

    /// The system's swipe is off on these pages. This one plays their own
    /// transition backwards under the finger.
    func attach(_ nav: UINavigationController) {
        let swipe = UIScreenEdgePanGestureRecognizer(target: self, action: #selector(pan(_:)))
        swipe.edges = nav.view.effectiveUserInterfaceLayoutDirection == .rightToLeft ? .right : .left
        swipe.delegate = self
        nav.view.addGestureRecognizer(swipe)
    }

    private func stack(_ gesture: UIGestureRecognizer) -> UINavigationController? {
        container?.pages.first { $0.viewIfLoaded === gesture.view }
    }

    func gestureRecognizerShouldBegin(_ gestureRecognizer: UIGestureRecognizer) -> Bool {
        guard let nav = stack(gestureRecognizer), nav.delegate === self, interaction == nil,
              nav.transitionCoordinator == nil, nav.viewControllers.count > 1,
              let page = nav.topViewController as? TabPage else { return false }
        return page.motion != nil && !page.navigationItem.hidesBackButton
    }

    @objc private func pan(_ swipe: UIScreenEdgePanGestureRecognizer) {
        guard let nav = stack(swipe), let view = swipe.view else { return }
        let direction: CGFloat = swipe.edges == .right ? -1 : 1
        let width = max(view.bounds.width, 1)
        let part = max(0, min(1, swipe.translation(in: view).x * direction / width))
        switch swipe.state {
        case .began:
            interaction = UIPercentDrivenInteractiveTransition()
            nav.popViewController(animated: true)
        case .changed:
            interaction?.update(part)
        case .ended, .cancelled, .failed:
            let speed = swipe.velocity(in: view).x * direction / width
            if swipe.state == .ended && part + speed * 0.2 > 0.45 {
                interaction?.finish()
            } else {
                interaction?.cancel()
            }
            interaction = nil
        default: break
        }
    }

    func navigationController(_ navigationController: UINavigationController,
                              interactionControllerFor animationController: UIViewControllerAnimatedTransitioning)
        -> UIViewControllerInteractiveTransitioning? { interaction }

    func navigationController(_ navigationController: UINavigationController,
                              animationControllerFor operation: UINavigationController.Operation,
                              from: UIViewController,
                              to: UIViewController) -> UIViewControllerAnimatedTransitioning? {
        let page = (operation == .pop ? from : to) as? TabPage
        return page?.motion.map { PageAnimator($0, back: operation == .pop) }
    }

    func navigationController(_ navigationController: UINavigationController,
                              didShow viewController: UIViewController, animated: Bool) {
        container?.navigationController(navigationController, didShow: viewController, animated: animated)
    }
}

@MainActor
private final class TabContainer: UIView, UITabBarControllerDelegate, UINavigationControllerDelegate {
    let controller = UITabBarController()
    let deck: UIView
    let token: UInt64
    var report: TabReport?
    var pages: [UINavigationController] = []
    private var fixedHeader = false
    var actions: [(String, String)] = []
    private var expected: [UInt64] = []
    private let custom = CustomTransitions()

    init(deck: UIView, token: UInt64, report: TabReport?) {
        self.deck = deck
        self.token = token
        self.report = report
        super.init(frame: .zero)
        controller.delegate = self
        custom.container = self
    }

    required init?(coder: NSCoder) { fatalError("Use programmatic initialization") }

    func install(in root: UIView, initial: Int, tint: UInt32, appearance: Int, leading: Bool,
                 separate: Bool, fixedHeader: Bool) {
        self.fixedHeader = fixedHeader
        deck.isHidden = true
        expected = Array(repeating: 0, count: pages.count)
        if appearance == 1 { root.overrideUserInterfaceStyle = .light }
        if appearance == 2 { root.overrideUserInterfaceStyle = .dark }
        if tint != 0 {
            controller.tabBar.tintColor = UIColor(red: CGFloat((tint >> 16) & 255) / 255,
                green: CGFloat((tint >> 8) & 255) / 255, blue: CGFloat(tint & 255) / 255, alpha: 1)
        }
        for nav in pages {
            nav.delegate = self
            custom.attach(nav)
            let item = nav.viewControllers[0].navigationItem
            if #available(iOS 14, *) { item.backButtonDisplayMode = .minimal }
            if fixedHeader {
                (nav.viewControllers.first as? TabPage)?.fixedHeader = true
                item.largeTitleDisplayMode = .never
                if leading, #available(iOS 16, *) { item.style = .browser }
                let style = UINavigationBarAppearance()
                style.configureWithTransparentBackground()
                style.shadowColor = .clear
                let title = UIFont.preferredFont(forTextStyle: .title2)
                style.titleTextAttributes = [.font: UIFont.boldSystemFont(ofSize: title.pointSize)]
                item.standardAppearance = style
                item.scrollEdgeAppearance = style
                item.compactAppearance = style
                if #available(iOS 15, *) { item.compactScrollEdgeAppearance = style }
            } else if leading {
                if #available(iOS 17, *) {
                    nav.navigationBar.prefersLargeTitles = true
                    item.largeTitleDisplayMode = .inline
                } else if #available(iOS 16, *) {
                    item.style = .browser
                }
            }
            item.rightBarButtonItems = actions.indices.reversed().map { index in
                let (label, icon) = actions[index]
                let button = UIBarButtonItem(image: UIImage(systemName: icon), style: .plain,
                                             target: self, action: #selector(activate(_:)))
                if #available(iOS 26, *) { button.sharesBackground = !separate }
                button.tag = index
                button.accessibilityLabel = label
                return button
            }
            nav.navigationBar.tintColor = .label
        }
        controller.viewControllers = pages
        controller.selectedIndex = initial
        frame = root.bounds
        autoresizingMask = [.flexibleWidth, .flexibleHeight]
        root.addSubview(self)
    }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        guard window != nil, controller.parent == nil, report != nil else { return }
        var candidate: UIResponder? = superview
        while let responder = candidate, !(responder is UIViewController) { candidate = responder.next }
        guard let owner = candidate as? UIViewController else { return }
        owner.addChild(controller)
        controller.view.frame = bounds
        controller.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        addSubview(controller.view)
        controller.didMove(toParent: owner)
        show(controller.selectedIndex)
    }

    func show(_ index: Int) {
        guard pages.indices.contains(index) else { return }
        if controller.selectedIndex != index { controller.selectedIndex = index }
    }

    func display(_ view: UIView, index: Int, id: UInt64, previous: UInt64, title: String, back: Bool, animate: Bool, covers: Bool,
                 motion: PageMotion?) {
        guard pages.indices.contains(index) else { return }
        show(index)
        let nav = pages[index]
        expected[index] = id
        let animated = animate && nav.viewIfLoaded?.window != nil
            && UIView.areAnimationsEnabled && !UIAccessibility.isReduceMotionEnabled
        // A programmatic pop releases the Rust subtree immediately. Keep the
        // visible content until UIKit completes its own interactive transition.
        func preserveOutgoing() {
            guard animated, let outgoing = nav.topViewController?.viewIfLoaded,
                  let image = outgoing.snapshotView(afterScreenUpdates: false) else { return }
            image.frame = outgoing.bounds
            image.isUserInteractionEnabled = false
            image.accessibilityElementsHidden = true
            outgoing.addSubview(image)
        }
        if let existing = nav.viewControllers.compactMap({ $0 as? TabPage }).first(where: { $0.pageID == id }) {
            if previous != 0 { existing.navigationItem.hidesBackButton = !back }
            if nav.topViewController !== existing {
                preserveOutgoing()
                nav.popToViewController(existing, animated: animated)
            }
            return
        }
        if previous == 0, let root = nav.viewControllers.first as? TabPage {
            if nav.viewControllers.count > 1 {
                preserveOutgoing()
                nav.popToRootViewController(animated: animated)
            } else if animated, root.pageID != 0 {
                UIView.transition(with: root.view, duration: CATransaction.animationDuration(),
                                  options: .transitionCrossDissolve) { root.mount(view, id: id) }
                return
            }
            root.mount(view, id: id)
            return
        }
        let page = TabPage()
        page.view.backgroundColor = .systemBackground
        page.fixedHeader = fixedHeader
        page.motion = motion
        page.navigationItem.title = title
        page.navigationItem.largeTitleDisplayMode = .never
        page.navigationItem.hidesBackButton = !back
        if #available(iOS 14, *) { page.navigationItem.backButtonDisplayMode = .minimal }
        // On iPad a regular-width tab bar sits above the navigation bar.
        // Hiding it on push can leave the root's navigation item in place.
        page.hidesBottomBarWhenPushed = covers && nav.traitCollection.horizontalSizeClass == .compact
        page.mount(view, id: id)
        prepare(nav, for: page)
        if (nav.topViewController as? TabPage)?.pageID == previous {
            if animated {
                nav.pushViewController(page, animated: true)
            } else {
                UIView.performWithoutAnimation { nav.pushViewController(page, animated: false) }
            }
        } else if let parent = nav.viewControllers.firstIndex(where: { ($0 as? TabPage)?.pageID == previous }) {
            preserveOutgoing()
            nav.setViewControllers(Array(nav.viewControllers.prefix(parent + 1)) + [page], animated: animated)
        }
    }

    /// Only a page with its own transition may have a delegate that animates.
    private func prepare(_ nav: UINavigationController, for page: UIViewController?) {
        let next: UINavigationControllerDelegate = (page as? TabPage)?.motion == nil ? self : custom
        if nav.delegate !== next { nav.delegate = next }
    }

    func navigationController(_ navigationController: UINavigationController,
                              didShow viewController: UIViewController, animated: Bool) {
        // A swipe can start at any time, so choose before it does.
        prepare(navigationController, for: viewController)
        guard let page = viewController as? TabPage,
              let index = pages.firstIndex(of: navigationController),
              index == controller.selectedIndex, expected.indices.contains(index) else { return }
        let outgoing = expected[index]
        // didShow also runs after a cancelled swipe. Only acknowledge an
        // actual removal that was initiated by UIKit, once it has finished.
        if outgoing != 0, page.pageID != outgoing,
           !navigationController.viewControllers.contains(where: { ($0 as? TabPage)?.pageID == outgoing }) {
            expected[index] = page.pageID
            report?(token, Int(outgoing), -2)
        }
    }

    @objc private func activate(_ button: UIBarButtonItem) {
        report?(token, controller.selectedIndex, button.tag)
    }

    func tabBarController(_ tabBarController: UITabBarController, didSelect viewController: UIViewController) {
        let index = tabBarController.selectedIndex
        guard pages.indices.contains(index) else { return }
        show(index)
        report?(token, index, -1)
    }

    func detach() {
        report = nil
        controller.delegate = nil
        for nav in pages { nav.delegate = nil }
        deck.isHidden = false
        if controller.parent != nil {
            controller.willMove(toParent: nil)
            controller.view.removeFromSuperview()
            controller.removeFromParent()
        }
        removeFromSuperview()
    }
}

@MainActor @_cdecl("rnkit_tabs_create")
public func createTabs(_ deck: UnsafeMutableRawPointer, _ token: UInt64, _ report: TabReport?) -> UnsafeMutableRawPointer {
    let content = Unmanaged<UIView>.fromOpaque(deck).takeUnretainedValue()
    return Unmanaged.passRetained(TabContainer(deck: content, token: token, report: report)).toOpaque()
}

@MainActor @_cdecl("rnkit_tabs_add")
public func addTab(_ ptr: UnsafeMutableRawPointer, _ label: UnsafePointer<CChar>,
                   _ icon: UnsafePointer<CChar>, _ title: UnsafePointer<CChar>?) {
    let tabs = Unmanaged<TabContainer>.fromOpaque(ptr).takeUnretainedValue()
    let name = String(cString: label)
    let symbol = String(cString: icon)
    guard let title else { tabs.actions.append((name, symbol)); return }
    let page = TabPage()
    page.navigationItem.title = String(cString: title)
    page.view.backgroundColor = .systemBackground
    let nav = UINavigationController(rootViewController: page)
    nav.tabBarItem = UITabBarItem(title: name, image: UIImage(systemName: symbol),
                                 selectedImage: UIImage(systemName: symbol + ".fill"))
    tabs.pages.append(nav)
}

@MainActor @_cdecl("rnkit_tabs_install")
public func installTabs(_ ptr: UnsafeMutableRawPointer, _ root: UnsafeMutableRawPointer,
                        _ initial: Int, _ tint: UInt32, _ appearance: Int, _ leading: Bool,
                        _ separate: Bool, _ fixedHeader: Bool) {
    let tabs = Unmanaged<TabContainer>.fromOpaque(ptr).takeUnretainedValue()
    tabs.install(in: Unmanaged<UIView>.fromOpaque(root).takeUnretainedValue(),
                 initial: initial, tint: tint, appearance: appearance, leading: leading,
                 separate: separate, fixedHeader: fixedHeader)
}

@MainActor @_cdecl("rnkit_tabs_icon")
public func updateTabIcon(_ ptr: UnsafeMutableRawPointer, _ index: Int,
                          _ text: UnsafePointer<UInt8>, _ length: Int) {
    let tabs = Unmanaged<TabContainer>.fromOpaque(ptr).takeUnretainedValue()
    let symbol = String(decoding: UnsafeBufferPointer(start: text, count: length), as: UTF8.self)
    let item = tabs.controller.selectedViewController as? UINavigationController
    let buttons = item?.viewControllers.first?.navigationItem.rightBarButtonItems
    buttons?.first(where: { $0.tag == index })?.image = UIImage(systemName: symbol)
}

@MainActor @_cdecl("rnkit_tabs_select")
public func selectTab(_ ptr: UnsafeMutableRawPointer, _ index: Int) {
    Unmanaged<TabContainer>.fromOpaque(ptr).takeUnretainedValue().show(index)
}

@MainActor @_cdecl("rnkit_tabs_page")
public func showTabPage(_ ptr: UnsafeMutableRawPointer, _ content: UnsafeMutableRawPointer,
                        _ index: Int, _ id: UInt64, _ previous: UInt64, _ title: UnsafePointer<UInt8>,
                        _ length: Int, _ back: Bool, _ animated: Bool, _ covers: Bool, _ motion: UnsafePointer<Float>?) {
    let label = String(decoding: UnsafeBufferPointer(start: title, count: length), as: UTF8.self)
    let page = Unmanaged<UIView>.fromOpaque(content).takeUnretainedValue()
    Unmanaged<TabContainer>.fromOpaque(ptr).takeUnretainedValue()
        .display(page, index: index, id: id, previous: previous, title: label, back: back, animate: animated, covers: covers,
                 motion: motion.map { PageMotion($0) })
}

@MainActor @_cdecl("rnkit_tabs_release")
public func releaseTabs(_ ptr: UnsafeMutableRawPointer) {
    Unmanaged<TabContainer>.fromOpaque(ptr).takeRetainedValue().detach()
}
