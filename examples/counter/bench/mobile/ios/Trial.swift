import UIKit
import QuartzCore

private func stamp() -> UInt64 { DispatchTime.now().uptimeNanoseconds }

private func cpuMs() -> Double {
    var usage = rusage()
    precondition(getrusage(RUSAGE_SELF, &usage) == 0)
    func ms(_ t: timeval) -> Double { Double(t.tv_sec) * 1000 + Double(t.tv_usec) / 1000 }
    return ms(usage.ru_utime) + ms(usage.ru_stime)
}

private func residentKB() -> UInt64 {
    var info = mach_task_basic_info()
    var length = mach_msg_type_number_t(MemoryLayout.size(ofValue: info) / 4)
    let result = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: integer_t.self, capacity: Int(length)) {
            task_info(mach_task_self_, task_flavor_t(MACH_TASK_BASIC_INFO), $0, &length)
        }
    }
    precondition(result == KERN_SUCCESS)
    return info.resident_size / 1024
}

@main
final class App: UIResponder, UIApplicationDelegate {
    // RCTKeyWindow queries this while the first scene is still connecting.
    weak var window: UIWindow?

    func application(_ app: UIApplication, configurationForConnecting session: UISceneSession,
                     options: UIScene.ConnectionOptions) -> UISceneConfiguration {
        let config = UISceneConfiguration(name: nil, sessionRole: session.role)
        config.delegateClass = TrialScene.self
        return config
    }
}

final class TrialScene: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    private var key: UInt64 = 0

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession,
               options: UIScene.ConnectionOptions) {
        guard let scene = scene as? UIWindowScene else { return }
        let window = TrialWindow(windowScene: scene)
        (UIApplication.shared.delegate as? App)?.window = window
        let controller = UIViewController()
        window.overrideUserInterfaceStyle = .light
        window.start = stamp()
        switch window.mode {
        case "native": controller.view = nativeCounters()
        case "rnkit":
            key = counter_open()
            controller.view = counter_view(key)!
        case "fabric": controller.view = makeFabricView()
        default: fatalError("Select a comparison mode")
        }
        controller.view.backgroundColor = .systemBackground
        window.rootViewController = controller
        self.window = window
        window.makeKeyAndVisible()
        window.observe()
    }

    func sceneDidDisconnect(_ scene: UIScene) {
        (window as? TrialWindow)?.stop()
        if key != 0 { counter_close(key); key = 0 }
    }

    private func nativeCounters() -> UIView {
        let root = UIView()
        let column = UIStackView()
        column.translatesAutoresizingMaskIntoConstraints = false
        column.axis = .vertical
        column.alignment = .center
        column.spacing = 12
        root.addSubview(column)
        NSLayoutConstraint.activate([
            column.centerXAnchor.constraint(equalTo: root.centerXAnchor),
            column.centerYAnchor.constraint(equalTo: root.centerYAnchor)
        ])
        for row in 0..<3 {
            let label = UILabel()
            label.textAlignment = .center
            label.font = .systemFont(ofSize: 17)
            label.text = "0"
            label.widthAnchor.constraint(greaterThanOrEqualToConstant: 36).isActive = true
            var count = 0
            func action(_ title: String, step: Int) -> UIButton {
                let button = UIButton(type: .system)
                button.setTitle(title, for: .normal)
                if row == 2 {
                    button.backgroundColor = UIColor(red: 47/255, green: 85/255, blue: 230/255, alpha: 1)
                    button.setTitleColor(.white, for: .normal)
                    button.layer.cornerRadius = 14
                }
                button.widthAnchor.constraint(greaterThanOrEqualToConstant: 48).isActive = true
                button.heightAnchor.constraint(greaterThanOrEqualToConstant: 48).isActive = true
                button.addAction(UIAction { _ in count += step; label.text = String(count) },
                                 for: .primaryActionTriggered)
                return button
            }
            let stack = UIStackView(arrangedSubviews: [action("−", step: -1), label, action("+", step: 1)])
            stack.spacing = 12
            stack.alignment = .center
            column.addArrangedSubview(stack)
        }
        return root
    }
}

// The same observer in all three variants. No JS, Rust, or UIKit callback
// reports its own completion. Probe the text exposed by the mounted view.
private final class TrialWindow: UIWindow {
    let mode = UserDefaults.standard.string(forKey: "comparison") ?? "native"
    let samples = max(1, UserDefaults.standard.integer(forKey: "samples"))
    let warm = 20
    var start: UInt64 = 0
    private var ready: UInt64 = 0
    private var link: CADisplayLink?
    private var observer: CFRunLoopObserver?
    private var labels = [UIView]()
    private var sent = 0
    private var dispatch: UInt64 = 0
    private var first: UInt64 = 0
    private var cpu = 0.0
    private var changed = [UInt64]()
    private var ticks = [UInt64]()
    private var gaps = [UInt64]()
    private var budgets = [UInt64]()
    private var lastTick: CFTimeInterval = 0

    func observe() {
        let link = CADisplayLink(target: self, selector: #selector(tick(_:)))
        link.add(to: .main, forMode: .common)
        self.link = link
        observer = CFRunLoopObserverCreateWithHandler(
            nil, CFRunLoopActivity.beforeWaiting.rawValue, true, 0
        ) { [weak self] _, _ in
            MainActor.assumeIsolated { self?.checkLabel() }
        }
        CFRunLoopAddObserver(CFRunLoopGetMain(), observer, .commonModes)
    }

    func stop() {
        link?.invalidate()
        link = nil
        if let observer { CFRunLoopObserverInvalidate(observer); self.observer = nil }
    }

    private func zeros(in view: UIView) -> [UIView] {
        // Walk from the leaves to avoid treating a combined accessibility
        // label on an ancestor as another counter.
        let children = view.subviews.flatMap { zeros(in: $0) }
        if children.isEmpty && view.accessibilityLabel == "0" { return [view] }
        return children
    }

    override func sendEvent(_ event: UIEvent) {
        if event.type == .touches, event.allTouches?.contains(where: { $0.phase == .ended }) == true {
            precondition(ready > 0 && sent == ticks.count && sent < samples + warm)
            sent += 1
            if sent == warm + 1 { cpu = cpuMs(); first = stamp() }
            dispatch = stamp()
        }
        super.sendEvent(event)
    }

    private func checkLabel() {
        if changed.count < sent && labels[1].accessibilityLabel == String(sent) {
            changed.append(stamp() - dispatch)
        }
    }

    @objc private func tick(_ link: CADisplayLink) {
        if ready == 0 {
            labels = zeros(in: rootViewController!.view)
            if labels.count == 3 && labels.allSatisfy({ $0.bounds.width > 0 }) {
                ready = stamp()
                NSLog("Trial ready %@", mode)
            }
            return
        }
        if first != 0 {
            if lastTick > 0 {
                gaps.append(UInt64(max(0, link.timestamp - lastTick) * 1e9))
                budgets.append(UInt64((link.targetTimestamp - link.timestamp) * 1e9))
            }
            lastTick = link.timestamp
        }
        checkLabel()
        if ticks.count < changed.count {
            ticks.append(stamp() - dispatch)
            precondition(labels[0].accessibilityLabel == "0" && labels[2].accessibilityLabel == "0")
            precondition(labels.allSatisfy { $0.window === self })
            if ticks.count == warm + samples { writeResult(link) }
        }
    }

    private func writeResult(_ link: CADisplayLink) {
        let result: [String: Any] = [
            "platform": "ios", "mode": mode, "warmup": warm,
            "model": ProcessInfo.processInfo.environment["SIMULATOR_MODEL_IDENTIFIER"] ?? UIDevice.current.model,
            "sdk": UIDevice.current.systemVersion, "hz": 1 / (link.targetTimestamp - link.timestamp),
            "elapsedNs": stamp() - first, "cpuMs": cpuMs() - cpu, "residentKB": residentKB(),
            "readyNs": ready - start, "labelNs": Array(changed.dropFirst(warm)),
            "tickNs": Array(ticks.dropFirst(warm)), "frameNs": gaps, "budgetNs": budgets
        ]
        let url = FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("input-\(mode).json")
        let data = try! JSONSerialization.data(withJSONObject: result)
        try! data.write(to: url, options: .atomic)
        NSLog("Trial saved %@", url.path)
        stop()
    }
}
