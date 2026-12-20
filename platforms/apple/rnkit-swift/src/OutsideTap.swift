// Observe taps on each RNKit surface, including independently presented sheets.
// Do not intercept controls or let a delayed dismissal blur a new editor.
#if os(macOS)
import AppKit
private typealias Surface = NSView

private final class OutsideTap: NSClickGestureRecognizer, NSGestureRecognizerDelegate {
    private weak var editor: NSTextView?
    private weak var owner: NSView?

    func gestureRecognizer(_ gestureRecognizer: NSGestureRecognizer,
                           shouldAttemptToRecognizeWith event: NSEvent) -> Bool {
        guard event.type == .leftMouseDown, let root = view, let window = root.window,
              let text = window.firstResponder as? NSTextView, text.isEditable else { return false }
        // AppKit can lend the same field editor to two different text fields.
        let host = text.isFieldEditor ? (text.delegate as? NSView) : text
        guard let host, host.isDescendant(of: root) else { return false }
        var hit = root.hitTest(root.superview?.convert(event.locationInWindow, from: nil)
                               ?? event.locationInWindow)
        while let target = hit {
            if target is NSTextView || (target as? NSTextField)?.isEditable == true { return false }
            if target === root { break }
            hit = target.superview
        }
        editor = text
        owner = host
        return true
    }

    func gestureRecognizer(_ gestureRecognizer: NSGestureRecognizer,
                           shouldRecognizeSimultaneouslyWith other: NSGestureRecognizer) -> Bool { true }

    @objc func tapped() {
        guard let editor, let owner, let window = view?.window else { return }
        DispatchQueue.main.async { [weak editor, weak owner, weak window] in
            guard let window, let editor, let owner, window.firstResponder === editor,
                  !editor.isFieldEditor || editor.delegate === owner else { return }
            window.makeFirstResponder(nil)
        }
    }
}

func observeOutsideTaps(in root: NSView) {
    let tap = OutsideTap(target: nil, action: nil)
    tap.target = tap
    tap.action = #selector(OutsideTap.tapped)
    tap.delegate = tap
    tap.delaysPrimaryMouseButtonEvents = false
    root.addGestureRecognizer(tap)
}
#else
import UIKit
private typealias Surface = UIView

private final class OutsideTap: UITapGestureRecognizer, UIGestureRecognizerDelegate {
    private weak var editor: UIView?
    private weak var initial: UIView?

    @objc func began(_ note: Notification) {
        guard let root = view, let field = note.object as? UIView,
              field.isDescendant(of: root) else { return }
        editor = field
    }

    func gestureRecognizer(_ gestureRecognizer: UIGestureRecognizer, shouldReceive touch: UITouch) -> Bool {
        guard let editor, editor.isFirstResponder, let root = view,
              editor.isDescendant(of: root) else { return false }
        var hit = touch.view
        while let target = hit {
            if target is UITextInput { return false }
            if target === root { break }
            hit = target.superview
        }
        initial = editor
        return true
    }

    func gestureRecognizer(_ gestureRecognizer: UIGestureRecognizer,
                           shouldRecognizeSimultaneouslyWith other: UIGestureRecognizer) -> Bool { true }

    @objc func tapped() {
        guard let initial, let root = view else { return }
        // A button can submit, navigate or hand off the keyboard synchronously.
        DispatchQueue.main.async { [weak initial, weak root] in
            guard let initial, let root, initial.isFirstResponder, initial.window != nil,
                  initial.isDescendant(of: root) else { return }
            initial.resignFirstResponder()
        }
    }
}

func observeOutsideTaps(in root: UIView) {
    let tap = OutsideTap()
    tap.addTarget(tap, action: #selector(OutsideTap.tapped))
    tap.delegate = tap
    tap.cancelsTouchesInView = false
    tap.delaysTouchesBegan = false
    tap.delaysTouchesEnded = false
    root.addGestureRecognizer(tap)
    for name in [UITextField.textDidBeginEditingNotification, UITextView.textDidBeginEditingNotification] {
        NotificationCenter.default.addObserver(tap, selector: #selector(OutsideTap.began(_:)),
                                               name: name, object: nil)
    }
}
#endif

@MainActor @_cdecl("rnkit_observe_outside_taps")
public func observeOutsideTaps(_ ptr: UnsafeMutableRawPointer) {
    observeOutsideTaps(in: Unmanaged<Surface>.fromOpaque(ptr).takeUnretainedValue())
}
