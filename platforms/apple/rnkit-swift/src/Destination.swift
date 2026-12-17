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
            container.widthAnchor.constraint(greaterThanOrEqualTo: child.widthAnchor, constant: 48),
            container.heightAnchor.constraint(greaterThanOrEqualTo: child.heightAnchor, constant: 48)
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
        NSLayoutConstraint.activate([
            header.topAnchor.constraint(equalTo: safe.topAnchor, constant: 24),
            header.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: 16),
            header.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -16)
        ])
    }
    required init?(coder: NSCoder) { fatalError("Programmatic destination") }
    override func loadView() { view = container }
    func title(_ value: String) { header.text = value; title = value }
    func mount(_ child: UIView) {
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
