#if os(macOS)
import AppKit
private typealias NativeView = NSView
#else
import UIKit
private typealias NativeView = UIView
#endif

public typealias PresentationReport = @convention(c) (UInt64) -> Void

#if os(macOS)
private final class Panel: NSPanel {
    weak var owner: Destination?
    override func performClose(_ sender: Any?) { owner?.cancel() }
    override func cancelOperation(_ sender: Any?) { owner?.cancel() }
}

private final class Destination: NSObject, NSWindowDelegate {
    let container = NSView()
    let panel: Panel
    let dismissible: Bool
    let token: UInt64
    var report: PresentationReport?
    init(_ flags: UInt16, _ token: UInt64, _ report: @escaping PresentationReport) {
        self.token = token
        self.report = report
        dismissible = flags & 4 != 0
        panel = Panel(contentRect: NSRect(x: 0, y: 0, width: 320, height: 180),
                      styleMask: dismissible ? [.titled,.closable] : [.titled],
                      backing: .buffered, defer: false)
        super.init()
        panel.isReleasedWhenClosed = false
        panel.contentView = container
        panel.owner = self
        panel.delegate = self
    }
    func title(_ value: String) { panel.title = value }
    func mount(_ child: NSView) {
        container.addSubview(child)
        NSLayoutConstraint.activate([
            child.centerXAnchor.constraint(equalTo: container.centerXAnchor),
            child.centerYAnchor.constraint(equalTo: container.centerYAnchor),
            container.widthAnchor.constraint(greaterThanOrEqualTo: child.widthAnchor),
            container.heightAnchor.constraint(greaterThanOrEqualTo: child.heightAnchor)
        ])
    }
    func show(_ root: NSView) {
        guard var host = root.window else {
            DispatchQueue.main.async { [weak root, weak self] in
                if let root, root.window != nil { self?.show(root) }
            }
            return
        }
        while let child = host.attachedSheet { host = child }
        let fit = container.fittingSize
        panel.setContentSize(NSSize(width: max(300, fit.width), height: max(128, fit.height)))
        host.beginSheet(panel) { [weak self] _ in self?.cancel() }
    }
    func windowShouldClose(_ sender: NSWindow) -> Bool {
        cancel()
        return false
    }
    func cancel() {
        guard dismissible, let callback = report else { return }
        report = nil
        callback(token)
    }
    func close() {
        report = nil
        panel.delegate = nil
        if let host = panel.sheetParent { host.endSheet(panel) }
        else { panel.orderOut(nil) }
    }
}
#else
private final class Destination: UIViewController, UIAdaptivePresentationControllerDelegate {
    let container = UIView()
    private let header = UILabel()
    private var headerTop: NSLayoutConstraint!
    private var viewport: UIScrollView?
    private var measuredHeight: CGFloat = 0
    private var sizes: (height: Int32, limit: Int32)?
    private weak var sheetContent: UIView?

    // Positive values are points, negative values are percentages. Int32.max
    // follows measured content. Zero leaves the corresponding option unset.
    func configureSheet(_ height: Int32, _ limit: Int32, _ color: Int64, _ radius: Int32, _ grabber: Int32) {
        if color >= 0 {
            let byte: (Int) -> CGFloat = { CGFloat((color >> $0) & 255) / 255 }
            let fill = UIView(frame: container.bounds)
            fill.autoresizingMask = [.flexibleWidth, .flexibleHeight]
            fill.isUserInteractionEnabled = false
            fill.backgroundColor = UIColor(red: byte(16), green: byte(8), blue: byte(0), alpha: byte(24))
            container.backgroundColor = .clear
            container.insertSubview(fill, at: 0)
        }
        guard #available(iOS 15.0, *), let sheet = sheetPresentationController else { return }
        if radius >= 0 { sheet.preferredCornerRadius = CGFloat(radius) }
        if grabber >= 0 { sheet.prefersGrabberVisible = grabber != 0 }
        headerTop.constant = sheet.prefersGrabberVisible ? 30 : 0
        guard height != 0 || limit != 0 else { return }
        sizes = (height == 0 ? .max : height, limit)
        if #available(iOS 16.0, *) {
            sheet.detents = [.custom { [weak self] context in
                self?.resolvedHeight(context.maximumDetentValue)
            }]
        } else {
            sheet.detents = [.medium(), .large()]
        }
    }

    private func resolvedHeight(_ maximum: CGFloat) -> CGFloat {
        guard let sizes else { return maximum }
        func resolve(_ value: Int32) -> CGFloat {
            switch value {
            case 0: return maximum
            case .max: return measuredHeight > 0 ? measuredHeight : maximum
            case ..<0: return maximum * CGFloat(-value) / 100
            default: return CGFloat(value)
            }
        }
        return min(maximum, resolve(sizes.limit), resolve(sizes.height))
    }

    private func measureSheet(width: CGFloat) {
        guard let sizes, sizes.height == .max || sizes.limit == .max,
              let content = sheetContent, width > 0 else { return }
        let extent = content.systemLayoutSizeFitting(
            CGSize(width: width, height: UIView.layoutFittingCompressedSize.height),
            withHorizontalFittingPriority: UILayoutPriority(999), verticalFittingPriority: .fittingSizeLevel)
        let titleHeight = header.sizeThatFits(CGSize(width: max(1, width - 32), height: .greatestFiniteMagnitude)).height
        let height = ceil(headerTop.constant + titleHeight + extent.height)
        guard height > 0, measuredHeight != height else { return }
        measuredHeight = height
        if #available(iOS 16.0, *) { sheetPresentationController?.invalidateDetents() }
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        if let viewport { measureSheet(width: viewport.bounds.width) }
    }

    let dismissible: Bool
    let token: UInt64
    var report: PresentationReport?

    init(_ flags: UInt16, _ token: UInt64, _ report: @escaping PresentationReport) {
        self.token = token
        self.report = report
        dismissible = flags & 4 != 0
        super.init(nibName: nil, bundle: nil)
        modalPresentationStyle = flags & 3 == 1 ? .formSheet : .pageSheet
        isModalInPresentation = !dismissible
        preferredContentSize = CGSize(width: 420, height: 360)
        if #available(iOS 15.0, *), flags & 3 != 1, let sheet = sheetPresentationController {
            sheet.detents = [.medium(), .large()]
            sheet.prefersGrabberVisible = dismissible
        }
        container.backgroundColor = .systemBackground
        container.accessibilityViewIsModal = true
        header.font = .preferredFont(forTextStyle: .headline)
        header.adjustsFontForContentSizeCategory = true
        header.accessibilityTraits = .header
        header.numberOfLines = 2
        header.textAlignment = .center
        header.translatesAutoresizingMaskIntoConstraints = false
        container.addSubview(header)
        let safe = container.safeAreaLayoutGuide
        headerTop = header.topAnchor.constraint(equalTo: safe.topAnchor, constant: 24)
        NSLayoutConstraint.activate([
            headerTop,
            header.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: 16),
            header.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -16)
        ])
    }
    required init?(coder: NSCoder) { fatalError("Programmatic destination") }
    override func loadView() { view = container }
    func title(_ value: String) { header.text = value; title = value }
    func mount(_ child: UIView) {
        if sizes != nil {
            let scroll = UIScrollView()
            scroll.translatesAutoresizingMaskIntoConstraints = false
            scroll.contentInsetAdjustmentBehavior = .never
            scroll.keyboardDismissMode = .interactive
            container.addSubview(scroll)
            scroll.addSubview(child)
            viewport = scroll
            sheetContent = child
            let guide = scroll.contentLayoutGuide
            let frame = scroll.frameLayoutGuide
            let width = child.widthAnchor.constraint(equalTo: frame.widthAnchor)
            // Resolve the viewport before UIKit computes multiline intrinsic
            // heights. Only an explicit width can override this constraint.
            width.priority = UILayoutPriority(999)
            let bottom: NSLayoutYAxisAnchor
            if #available(iOS 15.0, *) { bottom = container.keyboardLayoutGuide.topAnchor }
            else { bottom = container.safeAreaLayoutGuide.bottomAnchor }
            NSLayoutConstraint.activate([
                scroll.leadingAnchor.constraint(equalTo: container.safeAreaLayoutGuide.leadingAnchor),
                scroll.trailingAnchor.constraint(equalTo: container.safeAreaLayoutGuide.trailingAnchor),
                scroll.topAnchor.constraint(equalTo: header.bottomAnchor),
                scroll.bottomAnchor.constraint(equalTo: bottom),
                guide.widthAnchor.constraint(equalTo: frame.widthAnchor),
                child.centerXAnchor.constraint(equalTo: guide.centerXAnchor),
                child.topAnchor.constraint(equalTo: guide.topAnchor),
                child.bottomAnchor.constraint(equalTo: guide.bottomAnchor), width
            ])
            return
        }
        container.addSubview(child)
        let guide = UILayoutGuide()
        container.addLayoutGuide(guide)
        let safe = container.safeAreaLayoutGuide
        let bottom: NSLayoutYAxisAnchor
        if #available(iOS 15.0, *) { bottom = container.keyboardLayoutGuide.topAnchor }
        else { bottom = safe.bottomAnchor }
        NSLayoutConstraint.activate([
            guide.topAnchor.constraint(equalTo: header.bottomAnchor),
            guide.bottomAnchor.constraint(equalTo: bottom),
            guide.leadingAnchor.constraint(equalTo: safe.leadingAnchor),
            guide.trailingAnchor.constraint(equalTo: safe.trailingAnchor),
            child.centerXAnchor.constraint(equalTo: guide.centerXAnchor),
            child.centerYAnchor.constraint(equalTo: guide.centerYAnchor)
        ])
    }
    func show(_ root: UIView) {
        guard report != nil else { return }
        guard var host = root.window?.rootViewController else {
            // A destination may be requested before the host's first layout.
            DispatchQueue.main.async { [weak root, weak self] in
                if let root, root.window != nil { self?.show(root) }
            }
            return
        }
        while let child = host.presentedViewController { host = child }
        if let transition = host.transitionCoordinator,
           transition.animate(alongsideTransition: nil, completion: { [weak self, weak root] _ in
               DispatchQueue.main.async { if let root { self?.show(root) } }
           }) { return }
        measureSheet(width: root.bounds.width)
        host.present(self, animated: true)
        presentationController?.delegate = self
    }
    func presentationControllerDidDismiss(_ controller: UIPresentationController) {
        cancel()
    }
    override func accessibilityPerformEscape() -> Bool {
        guard dismissible else { return false }
        cancel()
        return true
    }
    private func cancel() {
        guard dismissible, let callback = report else { return }
        report = nil
        callback(token)
    }
    func close() {
        report = nil
        presentationController?.delegate = nil
        guard presentingViewController != nil && !isBeingDismissed else { return }
        if isBeingPresented, let transition = transitionCoordinator,
           transition.animate(alongsideTransition: nil, completion: { [weak self] _ in
               DispatchQueue.main.async { self?.close() }
           }) { return }
        dismiss(animated: true)
    }
}
#endif

private func owner(_ ptr: UnsafeMutableRawPointer) -> Destination {
    Unmanaged<Destination>.fromOpaque(ptr).takeUnretainedValue()
}

@_cdecl("rnkit_destination_create")
public func destinationCreate(_ flags: UInt16, _ token: UInt64, _ callback: @escaping PresentationReport,
                              _ out: UnsafeMutablePointer<UnsafeMutableRawPointer?>) -> UnsafeMutableRawPointer {
    let d = Destination(flags, token, callback)
    out.pointee = Unmanaged.passRetained(d).toOpaque()
    return Unmanaged.passRetained(d.container).toOpaque()
}
@_cdecl("rnkit_destination_title")
public func destinationTitle(_ ptr: UnsafeMutableRawPointer, _ bytes: UnsafePointer<UInt8>, _ len: Int) {
    owner(ptr).title(String(decoding: UnsafeBufferPointer(start: bytes, count: len), as: UTF8.self))
}
@_cdecl("rnkit_destination_mount")
public func destinationMount(_ ptr: UnsafeMutableRawPointer, _ child: UnsafeMutableRawPointer) {
    owner(ptr).mount(Unmanaged<NativeView>.fromOpaque(child).takeUnretainedValue())
}
@_cdecl("rnkit_destination_show")
public func destinationShow(_ ptr: UnsafeMutableRawPointer, _ root: UnsafeMutableRawPointer) {
    owner(ptr).show(Unmanaged<NativeView>.fromOpaque(root).takeUnretainedValue())
}
@_cdecl("rnkit_destination_release")
public func destinationRelease(_ ptr: UnsafeMutableRawPointer) {
    Unmanaged<Destination>.fromOpaque(ptr).takeRetainedValue().close()
}

#if os(iOS)
@_cdecl("rnkit_destination_sheet")
public func destinationSheet(_ ptr: UnsafeMutableRawPointer, _ height: Int32, _ limit: Int32,
                             _ color: Int64, _ radius: Int32, _ grabber: Int32) {
    owner(ptr).configureSheet(height, limit, color, radius, grabber)
}
#endif
