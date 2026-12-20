import AppKit

// AppKit owns sizing, the divider, sidebar material and collapse animation.
// Do not give it a fixed width unless the application requested one.
private final class Sidebar {
    let split = NSSplitViewController()
    let changed: () -> Void
    var item: NSSplitViewItem?
    var observation: NSKeyValueObservation?
    var open = false
    var width: CGFloat = 0
    var ready = false
    init(root: NSView, changed: @escaping () -> Void) {
        self.changed = changed
        split.splitView.isVertical = true
        pin(split.view, to: root)
    }
    private func pin(_ child: NSView, to parent: NSView) {
        child.translatesAutoresizingMaskIntoConstraints = false
        parent.addSubview(child)
        NSLayoutConstraint.activate([
            child.leadingAnchor.constraint(equalTo: parent.leadingAnchor),
            child.trailingAnchor.constraint(equalTo: parent.trailingAnchor),
            child.topAnchor.constraint(equalTo: parent.topAnchor),
            child.bottomAnchor.constraint(equalTo: parent.bottomAnchor)
        ])
    }
    func mount(_ child: NSView) {
        let controller = NSViewController()
        controller.view = child
        if item == nil {
            let sidebar = NSSplitViewItem(sidebarWithViewController: controller)
            // The kit embeds this controller inside its existing window.
            // Leave the window frame alone when toggling the sidebar.
            sidebar.collapseBehavior = .preferResizingSiblingsWithFixedSplitView
            if width > 0 {
                sidebar.minimumThickness = width
                sidebar.maximumThickness = width
            }
            item = sidebar
            split.addSplitViewItem(sidebar)
        } else if let sidebar = item, !ready {
            split.addSplitViewItem(NSSplitViewItem(viewController: controller))
            sidebar.isCollapsed = !open
            ready = true
            observation = sidebar.observe(\.isCollapsed, options: [.new]) { [weak self] _, _ in
                // AppKit may be laying out the split or dispatching a divider
                // drag. Reconcile the final value outside the layout callback.
                DispatchQueue.main.async { [weak self] in
                    guard let self, let item = self.item, self.open == item.isCollapsed else { return }
                    self.open = !item.isCollapsed
                    self.changed()
                }
            }
        }
    }
    func configure(width: UInt16, open: Bool) {
        self.width = CGFloat(width)
        guard self.open != open else { return }
        self.open = open
        guard ready, let item else { return }
        if NSWorkspace.shared.accessibilityDisplayShouldReduceMotion {
            item.isCollapsed = !open
        } else if item.isCollapsed == open {
            split.toggleSidebar(nil)
        }
    }
    deinit {
        observation?.invalidate()
        split.view.removeFromSuperview()
    }
}
@_cdecl("rnkit_drawer_new")
public func newSidebar(_ view: UnsafeMutableRawPointer, _ token: UInt64, _ toggle: @escaping @convention(c) (UInt64) -> Void) -> UnsafeMutableRawPointer {
    let root = Unmanaged<NSView>.fromOpaque(view).takeUnretainedValue()
    return Unmanaged.passRetained(Sidebar(root: root) { toggle(token) }).toOpaque()
}
@_cdecl("rnkit_drawer_mount")
public func mountSidebar(_ raw: UnsafeMutableRawPointer, _ view: UnsafeMutableRawPointer) {
    Unmanaged<Sidebar>.fromOpaque(raw).takeUnretainedValue().mount(Unmanaged<NSView>.fromOpaque(view).takeUnretainedValue())
}
@_cdecl("rnkit_sidebar_configure")
public func configureSidebar(_ raw: UnsafeMutableRawPointer, _ width: UInt16, _ open: UInt8) {
    Unmanaged<Sidebar>.fromOpaque(raw).takeUnretainedValue().configure(width: width, open: open != 0)
}
@_cdecl("rnkit_drawer_drop")
public func dropSidebar(_ raw: UnsafeMutableRawPointer) {
    Unmanaged<Sidebar>.fromOpaque(raw).release()
}
