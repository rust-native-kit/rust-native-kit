// Exercise the native bridge during animations, before XCTest would deliver
// another tap. Run with transitions_ios.sh on a booted iPhone simulator.
import UIKit

private func raw(_ view: UIView) -> UnsafeMutableRawPointer {
    Unmanaged.passUnretained(view).toOpaque()
}

private final class Editor: UITextField {
    var beforeBlur: (() -> Void)?
    override func resignFirstResponder() -> Bool {
        beforeBlur?()
        return super.resignFirstResponder()
    }
}

private final class Keyboard: NSObject {
    var hides = 0
    @objc func willHide(_ note: Notification) { hides += 1 }
}

@main final class TestApp: UIResponder, UIApplicationDelegate {
    var window: UIWindow?

    func application(_ application: UIApplication, didFinishLaunchingWithOptions options:
                     [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
        let window = UIWindow(frame: UIScreen.main.bounds)
        let host = UIViewController()
        self.window = window
        window.rootViewController = host
        window.makeKeyAndVisible()
        Task { @MainActor in
            await exercise(host)
            print("RNKIT_TRANSITIONS_PASS")
            fflush(stdout)
            exit(0)
        }
        return true
    }

    private func wait(_ ms: UInt64) async {
        try? await Task.sleep(nanoseconds: ms * 1_000_000)
    }

    private func exercise(_ host: UIViewController) async {
        let root = UIView(frame: host.view.bounds)
        host.view.addSubview(root)
        let probe = watchWindow(raw(root), 0) { _,_,_,_,_,_,_,_,_,_ in }
        defer { unwatchWindow(probe) }
        let deck = UIView(frame: root.bounds)
        deck.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        root.addSubview(deck)
        func mount() -> UIView {
            let page = UIView()
            page.translatesAutoresizingMaskIntoConstraints = false
            deck.addSubview(page)
            NSLayoutConstraint.activate([
                page.leadingAnchor.constraint(equalTo: deck.leadingAnchor),
                page.topAnchor.constraint(equalTo: deck.topAnchor),
                page.widthAnchor.constraint(equalTo: deck.widthAnchor),
                page.heightAnchor.constraint(equalTo: deck.heightAnchor)
            ])
            return page
        }
        func replace(_ old: UIView, _ page: UIView, delay: Float = 0) {
            let parts: [Float] = [0,0,0,1, 0,0,0,1, 5,350,delay, 0.2,0,0,1]
            guard let swap = pageCapture(raw(deck), raw(old), parts, false) else {
                preconditionFailure("no outgoing snapshot, check the simulator is in the foreground")
            }
            _ = pageSet(raw(root), raw(deck), raw(old), nil, false, [0], 0, 0, { _ in })
            pagePlay(swap, raw(page))
        }

        let first = mount()
        let editor = Editor(frame: CGRect(x: 12, y: 90, width: 160, height: 32))
        first.addSubview(editor)
        root.layoutIfNeeded()
        await wait(250)
        precondition(editor.becomeFirstResponder())
        await wait(450)
        let second = mount()
        var sizeAtBlur: CGSize?
        editor.beforeBlur = { sizeAtBlur = second.bounds.size }
        replace(first, second)
        precondition(sizeAtBlur == deck.bounds.size, "unresolved page at keyboard dismissal")
        await wait(60)
        precondition(second.layer.presentation()?.bounds.size == deck.bounds.size, "page grew from zero")

        let last = mount()
        last.alpha = 0.8
        let independent = CABasicAnimation(keyPath: "cornerRadius")
        independent.fromValue = 0
        independent.toValue = 12
        independent.duration = 3
        last.layer.add(independent, forKey: "app")
        replace(second, last, delay: 150)
        precondition(deck.subviews.count == 2, "more than one outgoing page")
        root.frame.size.width -= 48
        root.layoutIfNeeded()
        precondition(deck.subviews == [last] && !deck.clipsToBounds, "snapshot survived resize")
        await wait(650)
        precondition(last.bounds.size == deck.bounds.size && abs(last.alpha - 0.8) < 0.001)
        precondition(last.layer.animation(forKey: "app") != nil, "lost unrelated animation")

        // Simulate a switch with no page animation. Child-first removal
        // temporarily changes sizing constraints above the outgoing field.
        let header = UIView()
        header.translatesAutoresizingMaskIntoConstraints = false
        last.addSubview(header)
        let y = header.topAnchor.constraint(equalTo: last.topAnchor, constant: 108)
        NSLayoutConstraint.activate([
            header.leadingAnchor.constraint(equalTo: last.leadingAnchor), y,
            header.widthAnchor.constraint(equalToConstant: 120),
            header.heightAnchor.constraint(equalToConstant: 36)
        ])
        let code = UITextField(frame: editor.frame)
        last.addSubview(code)
        root.layoutIfNeeded()
        precondition(code.becomeFirstResponder())
        await wait(450)
        y.constant = 8
        pageResign(raw(code))
        code.removeFromSuperview()
        y.constant = 108
        pageSettle(raw(root))
        await wait(70)
        let shown = header.layer.presentation()?.frame ?? header.frame
        precondition(abs(shown.minY - 108) < 1, "keyboard moved the persistent header")
        await wait(400)

        // The runtime drops the sheet content before releasing its binding.
        var owner: UnsafeMutableRawPointer?
        let ptr = destinationCreate(4, 0, { _ in fatalError("duplicate dismissal") }, &owner)
        let sheet = Unmanaged<UIView>.fromOpaque(ptr).takeRetainedValue()
        let field = UITextField()
        field.text = "sheet"
        field.translatesAutoresizingMaskIntoConstraints = false
        destinationSheet(owner!, 260, 0, -1, -1, 1, -1)
        destinationMount(owner!, raw(field))
        destinationShow(owner!, raw(root))
        fieldCommand(raw(field), 1)
        await wait(900)
        precondition(sheet.window != nil && field.isFirstResponder)
        let events = Keyboard()
        NotificationCenter.default.addObserver(events, selector: #selector(Keyboard.willHide(_:)),
                                               name: UIResponder.keyboardWillHideNotification, object: nil)
        defer { NotificationCenter.default.removeObserver(events) }
        let next = UITextField(frame: editor.frame)
        last.addSubview(next)
        fieldCommand(raw(next), 1)
        fieldHandoff(raw(next))
        precondition(next.isFirstResponder && !field.isFirstResponder)
        field.removeFromSuperview()
        let count = sheet.subviews.count
        destinationRelease(owner!)
        precondition(sheet.subviews.count == count + 1 && sheet.subviews.last!.accessibilityElementsHidden,
                     "empty sheet during dismissal")
        pageSettle(raw(root))
        precondition(next.isFirstResponder, "missed the keyboard handoff during dismissal")
        await wait(900)
        precondition(host.presentedViewController == nil && next.isFirstResponder)
        precondition(events.hides == 0, "dismissal hid and reopened the keyboard")
    }
}
