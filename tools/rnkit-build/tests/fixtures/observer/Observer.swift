#if os(iOS)
import UIKit
typealias RootView = UIView
#else
import AppKit
typealias RootView = NSView
#endif

@MainActor
enum RnkitObserver {
    static func install(_ root: RootView) -> @MainActor () -> Void {
        #if os(iOS)
        let previous = root.accessibilityIdentifier
        root.accessibilityIdentifier = "rnkit.observer"
        #else
        let previous = root.identifier
        root.identifier = NSUserInterfaceItemIdentifier("rnkit.observer")
        #endif
        NSLog("RnkitObserver attached")
        return { [weak root] in
            #if os(iOS)
            root?.accessibilityIdentifier = previous
            #else
            root?.identifier = previous
            #endif
            NSLog("RnkitObserver detached")
        }
    }
}
