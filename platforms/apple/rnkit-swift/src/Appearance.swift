#if os(macOS)
import AppKit

extension NSAppearance {
    /// Colors that follow light and dark mode, as this appearance has them.
    /// The method of AppKit for it begins with macOS 11, and Intel Macs can
    /// have 10.15.
    func whileDrawing(_ work: () -> Void) {
        if #available(macOS 11.0, *) {
            performAsCurrentDrawingAppearance(work)
        } else {
            let before = NSAppearance.current
            NSAppearance.current = self
            work()
            NSAppearance.current = before
        }
    }
}
#endif
