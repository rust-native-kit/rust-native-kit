import UIKit

@main
final class App: UIResponder, UIApplicationDelegate {
    func application(_ application: UIApplication, configurationForConnecting session: UISceneSession,
                     options: UIScene.ConnectionOptions) -> UISceneConfiguration {
        let config = UISceneConfiguration(name: nil, sessionRole: session.role)
        config.delegateClass = Scene.self
        return config
    }
}

final class Scene: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    private var key: UInt64 = 0

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession,
               options connectionOptions: UIScene.ConnectionOptions) {
        guard let scene = scene as? UIWindowScene else { return }
        let window = UIWindow(windowScene: scene)
        let controller = UIViewController()
        // "-switches" shows the screen with a UISwitch in it.
        if CommandLine.arguments.contains("-grid") {
            key = counter_open_grid()
        } else if CommandLine.arguments.contains("-gallery") {
            key = counter_open_gallery()
        } else if CommandLine.arguments.contains("-levels") {
            key = counter_open_levels()
        } else if CommandLine.arguments.contains("-notes") {
            key = counter_open_notes()
        } else if CommandLine.arguments.contains("-shares") {
            key = counter_open_shares()
        } else if CommandLine.arguments.contains("-dialogs") {
            key = counter_open_dialogs()
        } else if CommandLine.arguments.contains("-ink") {
            key = counter_open_ink()
        } else if CommandLine.arguments.contains("-orbit") {
            key = counter_open_orbit()
        } else if CommandLine.arguments.contains("-chapters") {
            key = counter_open_chapters()
        } else if CommandLine.arguments.contains("-tints") {
            key = counter_open_tints()
        } else if CommandLine.arguments.contains("-adaptive") {
            key = counter_open_adaptive()
        } else if CommandLine.arguments.contains("-regions") {
            key = counter_open_regions()
        } else if CommandLine.arguments.contains("-motion") {
            key = counter_open_motion()
        } else if CommandLine.arguments.contains("-dock") {
            key = counter_open_dock()
        } else if CommandLine.arguments.contains("-reveal") {
            key = counter_open_reveal()
        } else if CommandLine.arguments.contains("-focus") {
            key = counter_open_focus()
        } else if CommandLine.arguments.contains("-profile") {
            key = counter_open_profile()
        } else if CommandLine.arguments.contains("-covers") {
            key = counter_open_covers()
        } else if CommandLine.arguments.contains("-swatches") {
            key = counter_open_swatches()
        } else if CommandLine.arguments.contains("-spacing") {
            key = counter_open_spacing()
        } else if CommandLine.arguments.contains("-work") {
            key = counter_open_work()
        } else if CommandLine.arguments.contains("-reading") {
            key = counter_open_reading()
        } else if CommandLine.arguments.contains("-lookup") {
            key = counter_open_lookup()
        } else if CommandLine.arguments.contains("-inbox") {
            key = counter_open_inbox()
        } else if CommandLine.arguments.contains("-press-list") {
            key = counter_open_press_list()
        } else if CommandLine.arguments.contains("-press") {
            key = counter_open_press()
        } else if CommandLine.arguments.contains("-scroll") {
            key = counter_open_scroll()
        } else if CommandLine.arguments.contains("-layers") {
            key = counter_open_layers()
        } else if CommandLine.arguments.contains("-photos") {
            key = counter_open_photos()
        } else if CommandLine.arguments.contains("-cards") {
            key = counter_open_cards()
        } else if CommandLine.arguments.contains("-history") {
            key = counter_open_history()
        } else if CommandLine.arguments.contains("-fields") {
            key = counter_open_fields()
        } else {
            key = CommandLine.arguments.contains("-switches") ? counter_open_switches() : counter_open()
        }
        guard let root = counter_view(key) else { fatalError("Missing native root") }
        root.backgroundColor = .systemBackground
        #if DEBUG
        if CommandLine.arguments.contains("-test-geometry") && UIDevice.current.userInterfaceIdiom == .pad {
            // iPadOS windowing can refuse programmatic interface rotation.
            // The embedded UIKit host can still move between two pane sizes.
            let pane = GeometryPane(frame: window.bounds)
            pane.backgroundColor = .systemBackground
            pane.addSubview(root)
            pane.content = root
            root.accessibilityIdentifier = "test-pane"
            controller.view = pane
        } else {
            controller.view = root
        }
        #else
        controller.view = root
        #endif
        window.rootViewController = controller
        self.window = window
        window.makeKeyAndVisible()
        #if DEBUG
        if #available(iOS 17.0, *), CommandLine.arguments.contains("-test-type") {
            controller.traitOverrides.preferredContentSizeCategory = .large
            for direction in [UISwipeGestureRecognizer.Direction.left, .right] {
                let swipe = UISwipeGestureRecognizer(target: self, action: #selector(typeSize(_:)))
                swipe.direction = direction
                controller.view.addGestureRecognizer(swipe)
            }
        }
        if CommandLine.arguments.contains("-test-interrupt") {
            // XCTest normally waits until UIKit has finished animating before
            // delivering its next tap. Use the actual Stop button midway.
            func findButton(_ node: UIView, _ title: String) -> UIButton? {
                if let button = node as? UIButton, button.currentTitle == title { return button }
                for child in node.subviews {
                    if let button = findButton(child, title) { return button }
                }
                return nil
            }
            let stop = findButton(root, "멈춤")
            findButton(root, "자동 이동")?.addAction(UIAction { [weak stop] _ in
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.7) {
                    stop?.sendActions(for: .primaryActionTriggered)
                }
            }, for: .primaryActionTriggered)
        }
        if CommandLine.arguments.contains("-test-geometry") {
            // A sensor change can leave the interface fixed on a simulator.
            // Exercise UIKit's scene geometry path without injecting Rust values.
            for direction in [UISwipeGestureRecognizer.Direction.left, .right] {
                let swipe = UISwipeGestureRecognizer(target: self, action: #selector(resize(_:)))
                swipe.direction = direction
                controller.view.addGestureRecognizer(swipe)
            }
        }
        #endif
    }

    #if DEBUG
    private final class GeometryPane: UIView {
        weak var content: UIView?
        var wide = false { didSet { setNeedsLayout() } }
        override func layoutSubviews() {
            super.layoutSubviews()
            let size = wide
                ? CGSize(width: bounds.width, height: min(bounds.width * 0.55, bounds.height))
                : CGSize(width: min(510, bounds.width), height: bounds.height)
            content?.frame = CGRect(x: bounds.midX - size.width / 2,
                                    y: bounds.midY - size.height / 2,
                                    width: size.width, height: size.height)
        }
    }

    @available(iOS 17.0, *)
    @objc private func typeSize(_ recognizer: UISwipeGestureRecognizer) {
        window?.rootViewController?.traitOverrides.preferredContentSizeCategory =
            recognizer.direction == .left ? .accessibilityLarge : .large
    }

    @objc private func resize(_ recognizer: UISwipeGestureRecognizer) {
        if let pane = recognizer.view as? GeometryPane {
            pane.wide = recognizer.direction == .left
            return
        }
        let mask: UIInterfaceOrientationMask = recognizer.direction == .left ? .landscapeRight : .portrait
        window?.windowScene?.requestGeometryUpdate(.iOS(interfaceOrientations: mask)) { error in
            NSLog("RNKit geometry request failed %@", error.localizedDescription)
        }
    }
    #endif

    func sceneDidDisconnect(_ scene: UIScene) {
        counter_close(key)
        key = 0
        window = nil
    }
}
