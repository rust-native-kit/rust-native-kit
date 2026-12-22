import UIKit

@main
final class App: UIResponder, UIApplicationDelegate {
    func application(_ application: UIApplication,
                     didFinishLaunchingWithOptions options: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
        // The tap on a notification that started the app arrives after this.
        rnkit_device_ready()
        return true
    }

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
        key = rnkit_open()
        guard let root = rnkit_view(key) else { fatalError("Missing native root") }
        if root.backgroundColor == nil { root.backgroundColor = .systemBackground }
        controller.view = root
        window.rootViewController = controller
        self.window = window
        window.makeKeyAndVisible()
        receive(connectionOptions.urlContexts)
        connectionOptions.userActivities.forEach(receive)
    }

    func scene(_ scene: UIScene, openURLContexts contexts: Set<UIOpenURLContext>) {
        receive(contexts)
    }

    // Links to the web domains of the app.
    func scene(_ scene: UIScene, continue activity: NSUserActivity) {
        receive(activity)
    }

    private func receive(_ activity: NSUserActivity) {
        guard activity.activityType == NSUserActivityTypeBrowsingWeb, let url = activity.webpageURL else { return }
        _ = url.absoluteString.withCString { rnkit_open_url(key, $0) }
    }

    private func receive(_ contexts: Set<UIOpenURLContext>) {
        for context in contexts {
            _ = context.url.absoluteString.withCString { rnkit_open_url(key, $0) }
        }
    }

    func sceneDidDisconnect(_ scene: UIScene) {
        rnkit_close(key)
        key = 0
        window = nil
    }
}
