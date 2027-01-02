import UIKit

@main
final class GameApp: UIResponder, UIApplicationDelegate {
    func application(_ application: UIApplication, configurationForConnecting session: UISceneSession,
                     options: UIScene.ConnectionOptions) -> UISceneConfiguration {
        let config = UISceneConfiguration(name: nil, sessionRole: session.role)
        config.delegateClass = GameScene.self
        return config
    }
}

final class GameScene: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    private let controller = GameController()
    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options: UIScene.ConnectionOptions) {
        guard let scene = scene as? UIWindowScene else { return }
        let window = UIWindow(windowScene: scene)
        window.rootViewController = controller
        self.window = window
        window.makeKeyAndVisible()
    }
    func sceneDidBecomeActive(_ scene: UIScene) { controller.resume() }
    func sceneWillResignActive(_ scene: UIScene) { controller.suspend() }
    func sceneDidDisconnect(_ scene: UIScene) { controller.close() }
}

final class GameController: UIViewController {
    private var link: CADisplayLink?
    private var surfaces = [UIView]()
    private var compact = false
    private let toggle = UIButton(type: .system)
    private let second = UIButton(type: .system)
    private let stress = CommandLine.arguments.contains("--stress")
    private let reopen = CommandLine.arguments.contains("--reopen")
    private let dual = CommandLine.arguments.contains("--dual")
    private let alternate = CommandLine.arguments.contains("--toggle")
    private let cycles: Int = {
        let args = CommandLine.arguments
        guard let i = args.firstIndex(of: "--cycles"), i + 1 < args.count,
              let n = Int(args[i + 1]), (1...2000).contains(n) else { return 100 }
        return n
    }()
    private var frame = 0
    private var transitions = 0
    private var ticks: UInt64 = 0
    private var peakBytes: UInt64 = 0
    private var samples = [[String: UInt64]]()

    override var prefersStatusBarHidden: Bool { true }
    override var prefersHomeIndicatorAutoHidden: Bool { true }
    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = UIColor(red: 0.055, green: 0.11, blue: 0.19, alpha: 1)
        toggle.setTitle("Resize game", for: .normal)
        toggle.tintColor = .systemMint
        toggle.addTarget(self, action: #selector(resize), for: .touchUpInside)
        toggle.accessibilityIdentifier = "game.resize"
        view.addSubview(toggle)
        second.tintColor = .systemMint
        second.accessibilityIdentifier = "game.secondary"
        second.addTarget(self, action: #selector(toggleSecondary), for: .touchUpInside)
        view.addSubview(second)
        for i in 0..<(dual ? 2 : 1) {
            guard let root = game_open(i) else { fatalError("Missing game root") }
            surfaces.append(root)
            view.addSubview(root)
        }
        updateTitle()
    }

    private func updateTitle() {
        second.setTitle(surfaces.count == 1 ? "Two views" : "One view", for: .normal)
    }

    @objc private func toggleSecondary() {
        if surfaces.count == 1 {
            guard let root = game_open(1) else { return }
            surfaces.append(root)
            view.addSubview(root)
        } else if surfaces.count == 2 {
            game_suspend(1)
            surfaces.removeLast().removeFromSuperview()
            game_close(1)
        }
        updateTitle()
        view.setNeedsLayout()
        view.layoutIfNeeded()
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        var area = view.bounds.inset(by: view.safeAreaInsets)
        let half = area.width * 0.5
        let bar = min(max(0, area.height), 44)
        toggle.frame = CGRect(x: area.minX, y: area.minY, width: half, height: bar)
        second.frame = CGRect(x: area.midX, y: area.minY, width: half, height: bar)
        area.origin.y += bar
        area.size.height = max(0, area.height - bar)
        // A tablet can resize its window independently of device orientation.
        // Keep the worlds mounted and only change their native rectangles.
        let count = CGFloat(max(1, surfaces.count))
        let stacked = area.height > area.width
        let width = stacked ? area.width : area.width / count
        let height = stacked ? area.height / count : area.height
        for (i, root) in surfaces.enumerated() {
            let x = stacked ? area.minX : area.minX + CGFloat(i) * width
            let y = stacked ? area.minY + CGFloat(i) * height : area.minY
            let rect = CGRect(x: x, y: y, width: width, height: height)
            root.frame = compact ? rect.insetBy(dx: rect.width * 0.2, dy: rect.height * 0.2) : rect
        }
    }

    @objc private func resize() {
        compact.toggle()
        view.setNeedsLayout()
        view.layoutIfNeeded()
    }

    func resume() {
        if link == nil {
            let clock = CADisplayLink(target: self, selector: #selector(draw))
            clock.preferredFramesPerSecond = 60
            clock.add(to: .main, forMode: .common)
            link = clock
        }
        link?.isPaused = false
    }
    func suspend() {
        link?.isPaused = true
        for i in surfaces.indices { game_suspend(i) }
    }
    func close() {
        suspend()
        link?.invalidate()
        link = nil
        for (i, root) in surfaces.enumerated() {
            root.removeFromSuperview()
            game_close(i)
        }
        surfaces.removeAll()
    }
    @objc private func draw() {
        guard view.window != nil else { return }
        frame += 1
        for i in surfaces.indices {
            let value = game_frame(i)
            if i == 0 {
                precondition(value >= ticks, "A resize discarded the live session")
                ticks = value
            }
        }
        guard (stress || reopen || alternate) && frame >= 60 && transitions < cycles
                && frame % 6 == 0 && !surfaces.isEmpty else { return }
        if alternate {
            let previous = surfaces.count
            second.sendActions(for: .touchUpInside)
            precondition(surfaces.count == 3 - previous, "Second view did not toggle")
            transitions += 1
            writeProgress()
            return
        }
        let index = surfaces.count - 1
        game_suspend(index)
        surfaces[index].removeFromSuperview()
        if reopen {
            game_close(index)
            if index == 0 { ticks = 0 }
            guard let next = game_open(index) else { fatalError("Remount failed") }
            surfaces[index] = next
        }
        view.addSubview(surfaces[index])
        resize()
        transitions += 1
        writeProgress()
    }

    private func writeProgress() {
        var stats = task_vm_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout.size(ofValue: stats) / MemoryLayout<integer_t>.size)
        let result = withUnsafeMutablePointer(to: &stats) { ptr in
            ptr.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
            }
        }
        if result == KERN_SUCCESS { peakBytes = max(peakBytes, stats.phys_footprint) }
        if transitions == 1 || transitions % 10 == 0 || transitions == cycles {
            samples.append(["transition": UInt64(transitions), "ticks": ticks,
                            "bytes": stats.phys_footprint, "peak_bytes": peakBytes,
                            "views": UInt64(surfaces.count)])
            let name = alternate ? "toggle.json" : (reopen ? "remount.json" : "resize.json")
            let url = URL.documentsDirectory.appendingPathComponent(name)
            do { try JSONSerialization.data(withJSONObject: samples).write(to: url, options: .atomic) }
            catch { print(error) }
        }
    }
}
