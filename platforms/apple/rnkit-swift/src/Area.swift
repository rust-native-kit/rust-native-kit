#if os(macOS)
import AppKit
private typealias EditorRoot = NSScrollView
private typealias AreaDelegate = NSTextViewDelegate
private typealias Ink = NSColor
#else
import UIKit
private typealias EditorRoot = Area
private typealias AreaDelegate = UITextViewDelegate
private typealias Ink = UIColor
#endif

// A nil buffer denotes live marked text. An empty commit carries a non-nil buffer.
public typealias AreaReport = @convention(c) (UInt64, UnsafePointer<UInt8>?, Int) -> Void

#if os(macOS)
private final class Area: NSTextView {
    weak var owner: AreaOwner?
    var hint = ""
    override func setMarkedText(_ value: Any, selectedRange: NSRange, replacementRange: NSRange) {
        owner?.mark()
        super.setMarkedText(value, selectedRange: selectedRange, replacementRange: replacementRange)
        if !hasMarkedText() { owner?.report() }
    }
    override func unmarkText() {
        let marked = hasMarkedText()
        super.unmarkText()
        if marked { owner?.report() }
    }
    override func draw(_ dirtyRect: NSRect) {
        super.draw(dirtyRect)
        if string.isEmpty && !hint.isEmpty {
            (hint as NSString).draw(in: bounds,
                withAttributes: [.font: font ?? NSFont.systemFont(ofSize: 17), .foregroundColor: NSColor.placeholderTextColor])
        }
    }
}
#else
private final class Area: UITextView {
    weak var owner: AreaOwner?
    var hint = ""
    override func setMarkedText(_ markedText: String?, selectedRange: NSRange) {
        owner?.mark()
        super.setMarkedText(markedText, selectedRange: selectedRange)
        if markedTextRange == nil { owner?.report() }
    }
    override func unmarkText() {
        let marked = markedTextRange != nil
        super.unmarkText()
        if marked { owner?.report() }
    }
    override func draw(_ rect: CGRect) {
        super.draw(rect)
        if !hasText && !hint.isEmpty {
            (hint as NSString).draw(in: bounds,
                withAttributes: [.font: font ?? UIFont.preferredFont(forTextStyle: .body), .foregroundColor: UIColor.placeholderText])
        }
    }
}
#endif

private func selection(_ range:NSRange, before:String, after:String) -> NSRange {
    let a=before as NSString
    let b=after as NSString
    let n=min(a.length,b.length)
    var prefix=0, suffix=0
    while prefix<n && a.character(at:prefix)==b.character(at:prefix) { prefix += 1 }
    while suffix<n-prefix && a.character(at:a.length-suffix-1)==b.character(at:b.length-suffix-1) { suffix += 1 }
    func offset(_ value:Int)->Int {
        let v=min(value,a.length)
        let p = v >= a.length-suffix ? b.length-(a.length-v) : v <= prefix ? v : b.length-suffix
        if p>0 && p<b.length && (0xdc00...0xdfff).contains(b.character(at:p)) {return p-1}
        return p
    }
    if range.location == NSNotFound {return NSRange(location:0,length:0)}
    let start=offset(range.location), end=offset(NSMaxRange(range))
    return NSRange(location:start,length:max(0,end-start))
}

@MainActor
private final class AreaOwner: NSObject, AreaDelegate {
    let root: EditorRoot
    let editor: Area
    let token: UInt64
    let send: AreaReport
    private var writing=false
    private var marked=false
    init(_ token:UInt64,_ hint:String,_ report:@escaping AreaReport) {
        self.token=token
        self.send=report
        #if os(macOS)
        root=NSScrollView(frame:.zero)
        editor=Area(frame:.zero)
        root.hasVerticalScroller=true
        root.autohidesScrollers=true
        root.drawsBackground=false
        editor.drawsBackground=false
        editor.isRichText=false
        editor.allowsUndo=true
        editor.isVerticallyResizable=true
        editor.isHorizontallyResizable=false
        editor.autoresizingMask=[.width]
        editor.maxSize=NSSize(width:CGFloat.greatestFiniteMagnitude,height:CGFloat.greatestFiniteMagnitude)
        editor.textContainer?.widthTracksTextView=true
        editor.textContainerInset = .zero
        editor.textContainer?.lineFragmentPadding=0
        editor.textColor = .textColor
        root.borderType = .noBorder
        editor.font=NSFont.systemFont(ofSize:17)
        editor.setAccessibilityPlaceholderValue(hint)
        root.documentView=editor
        #else
        let area=Area(frame:.zero)
        root=area
        editor=area
        editor.font=UIFontMetrics.default.scaledFont(for:.systemFont(ofSize:17))
        editor.backgroundColor = .clear
        editor.adjustsFontForContentSizeCategory=true
        editor.textContainerInset = .zero
        editor.textContainer.lineFragmentPadding=0
        editor.accessibilityLabel=hint
        #endif
        super.init()
        editor.hint=hint
        editor.owner=self
        editor.delegate=self
    }
    func mark() {
        if !writing && !marked {
            marked=true
            send(token,nil,0)
        }
    }
    func report() {
        guard !writing else{return}
        #if os(macOS)
        editor.needsDisplay=true
        if editor.hasMarkedText() { mark();return }
        var value=editor.string
        #else
        editor.setNeedsDisplay()
        if editor.markedTextRange != nil { mark();return }
        var value=editor.text ?? ""
        #endif
        marked=false
        if value.isEmpty {
            var empty:UInt8=0
            send(token,&empty,0)
        } else {
            value.withUTF8 { bytes in send(token,bytes.baseAddress,bytes.count) }
        }
    }
    func write(_ value:String) {
        writing=true
        defer {writing=false}
        #if os(macOS)
        let previous=editor.string
        guard previous != value else {return}
        let range=selection(editor.selectedRange(),before:previous,after:value)
        editor.string=value
        editor.setSelectedRange(range)
        editor.needsDisplay=true
        #else
        let previous=editor.text ?? ""
        guard previous != value else {return}
        let range=selection(editor.selectedRange,before:previous,after:value)
        let offset=editor.contentOffset
        editor.text=value
        editor.selectedRange=range
        editor.setContentOffset(offset,animated:false)
        editor.setNeedsDisplay()
        #endif
    }
    #if os(macOS)
    func textDidChange(_ note:Notification) {report()}
    func textDidEndEditing(_ note:Notification) {report()}
    #else
    func textViewDidChange(_ textView:UITextView) {report()}
    func textViewDidEndEditing(_ textView:UITextView) {report()}
    #endif
}

@MainActor @_cdecl("rnkit_area_create")
public func makeArea(_ token:UInt64,_ bytes:UnsafePointer<UInt8>,_ count:Int,_ report:@escaping AreaReport,
                     _ owner:UnsafeMutablePointer<UnsafeMutableRawPointer?>)->UnsafeMutableRawPointer {
    let field=AreaOwner(token,String(decoding:UnsafeBufferPointer(start:bytes,count:count),as:UTF8.self),report)
    owner.pointee=Unmanaged.passRetained(field).toOpaque()
    return Unmanaged.passRetained(field.root).toOpaque()
}

@MainActor @_cdecl("rnkit_area_write")
public func writeArea(_ raw:UnsafeMutableRawPointer,_ bytes:UnsafePointer<UInt8>,_ count:Int) {
    Unmanaged<AreaOwner>.fromOpaque(raw).takeUnretainedValue().write(
        String(decoding:UnsafeBufferPointer(start:bytes,count:count),as:UTF8.self))
}
@MainActor @_cdecl("rnkit_area_ink")
public func inkArea(_ raw:UnsafeMutableRawPointer,_ rgb:UInt32) {
    let color=Ink(red:CGFloat((rgb>>16)&255)/255,green:CGFloat((rgb>>8)&255)/255,blue:CGFloat(rgb&255)/255,alpha:1)
    Unmanaged<AreaOwner>.fromOpaque(raw).takeUnretainedValue().editor.textColor=color
}
@MainActor @_cdecl("rnkit_area_release")
public func releaseArea(_ raw:UnsafeMutableRawPointer) {
    let field=Unmanaged<AreaOwner>.fromOpaque(raw).takeRetainedValue()
    field.editor.delegate=nil
    field.editor.owner=nil
}

// A command carries no retained Rust payload. Weak captures only cover the
// case where on_appear ran just before the host attached its root window.
#if os(macOS)
private typealias InputView = NSView

@MainActor
private func applyFieldCommand(_ root: NSView, _ action: UInt8) {
    guard let window = root.window, !root.isHiddenOrHasHiddenAncestor else { return }
    if let field = root as? NSTextField {
        if action == 2 {
            if let editor = field.currentEditor(), window.firstResponder === editor {
                window.makeFirstResponder(nil)
            }
        } else if field.isEditable {
            if field.currentEditor() == nil && !window.makeFirstResponder(field) { return }
            if action == 3, let editor = field.currentEditor() as? NSTextView, !editor.hasMarkedText() {
                editor.selectAll(nil)
            }
        }
    } else if let area = (root as? NSScrollView)?.documentView as? NSTextView {
        if action == 2 {
            if window.firstResponder === area { window.makeFirstResponder(nil) }
        } else if window.makeFirstResponder(area) && action == 3 && !area.hasMarkedText() {
            area.selectAll(nil)
        }
    }
}
#else
private typealias InputView = UIView

// A sheet requested during a screen transition can be attached several
// run-loop turns after on_appear. Keep one cancellable request on the field
// until it actually enters the window, without retaining a detached screen.
@MainActor private final class PendingFocus: UIView {
    var action: UInt8 = 1
    var range: NSRange?
    fileprivate func apply(_ field: UIView) {
        applyFieldCommand(field, action)
        if let range { choose(field, range) }
    }
    // A presentation may be dismissing while its replacement is mounted.
    // Transfer focus in the same run-loop turn, before the keyboard starts
    // hiding. Interactive transitions must wait for a committed dismissal.
    private func transfer(_ field: UIView) -> Bool {
        var responder: UIResponder? = field
        while let current = responder {
            if let controller = current as? UIViewController,
               let transition = controller.transitionCoordinator,
               !transition.isInteractive,
               let from = transition.viewController(forKey: .from),
               from.isBeingDismissed, from !== controller {
                apply(field)
                if field.isFirstResponder {
                    removeFromSuperview()
                    return true
                }
            }
            responder = current.next
        }
        return false
    }

    override func didMoveToWindow() {
        guard window != nil, let field = superview, !transfer(field) else { return }
        DispatchQueue.main.async { [weak self] in
            guard let self, let field = self.superview, field.window != nil,
                  !self.transfer(field) else { return }
            var responder: UIResponder? = field
            while let current = responder {
                if let controller = current as? UIViewController,
                   let transition = controller.transitionCoordinator,
                   transition.animate(alongsideTransition: nil, completion: { [weak self] context in
                       self?.finish(!context.isCancelled)
                   }) { return }
                responder = current.next
            }
            self.finish(true)
        }
    }
    func finish(_ accepted: Bool) {
        guard let field = superview else { return }
        removeFromSuperview()
        if accepted && field.window != nil { apply(field) }
    }
}

// Transfer to an editor in the same update before tearing down the sheet.
// If UIKit cannot grant focus yet, leave the ordinary pending request intact.
@MainActor @_cdecl("rnkit_field_handoff")
public func fieldHandoff(_ raw: UnsafeMutableRawPointer) {
    let field = Unmanaged<UIView>.fromOpaque(raw).takeUnretainedValue()
    guard let request = field.subviews.first(where: { $0 is PendingFocus }) as? PendingFocus,
          field.window?.rootViewController?.transitionCoordinator?.isInteractive != true else { return }
    request.apply(field)
    if field.isFirstResponder { request.removeFromSuperview() }
}

@MainActor
private func applyFieldCommand(_ root: UIView, _ action: UInt8) {
    guard root.window != nil, let field = root as? UITextInput else { return }
    var parent: UIView? = root
    while let view = parent {
        if view.isHidden { return }
        parent = view.superview
    }
    if action == 2 {
        if root.isFirstResponder { root.resignFirstResponder() }
    } else if (root.isFirstResponder || root.becomeFirstResponder()) && action == 3 &&
                field.markedTextRange == nil {
        field.selectedTextRange = field.textRange(from: field.beginningOfDocument, to: field.endOfDocument)
    }
}
#endif

#if os(macOS)
/// The view that edits the words. A single line has one only with the focus.
@MainActor
private func words(_ root: NSView) -> NSTextView? {
    (root as? NSTextField)?.currentEditor() as? NSTextView ?? (root as? NSScrollView)?.documentView as? NSTextView
}
#endif

/// Finish a composition and tell which part is chosen, or that nobody has
/// been in the field.
@MainActor @_cdecl("rnkit_field_selection")
public func fieldSelection(_ raw: UnsafeMutableRawPointer, _ ends: UnsafeMutablePointer<UInt32>) -> Bool {
    let root = Unmanaged<InputView>.fromOpaque(raw).takeUnretainedValue()
    #if os(macOS)
    guard let field = words(root) else { return false }
    if field.hasMarkedText() {
        field.unmarkText()
        field.inputContext?.discardMarkedText()
        // A field hears of its editor only through this.
        field.didChangeText()
    }
    let range = field.selectedRange()
    let (from, to) = (range.location, NSMaxRange(range))
    let focused = field.window?.firstResponder === field
    #else
    guard let field = root as? UITextInput else { return false }
    if field.markedTextRange != nil { field.unmarkText() }
    guard let range = field.selectedTextRange else { return false }
    let from = field.offset(from: field.beginningOfDocument, to: range.start)
    let to = field.offset(from: field.beginningOfDocument, to: range.end)
    let focused = root.isFirstResponder
    #endif
    ends[0] = UInt32(clamping: from)
    ends[1] = UInt32(clamping: to)
    return focused || to > 0
}

@MainActor @_cdecl("rnkit_field_select")
public func fieldSelect(_ raw: UnsafeMutableRawPointer, _ from: UInt32, _ to: UInt32) {
    let root = Unmanaged<InputView>.fromOpaque(raw).takeUnretainedValue()
    let range = NSRange(location: Int(from), length: Int(max(from, to) - from))
    #if os(iOS)
    // The focus that is still to come would put the caret at the end.
    if let request = root.subviews.first(where: { $0 is PendingFocus }) as? PendingFocus {
        request.range = range
    }
    #endif
    choose(root, range)
}
@MainActor
private func choose(_ root: InputView, _ range: NSRange) {
    #if os(macOS)
    guard let field = words(root), !field.hasMarkedText() else { return }
    let long = (field.string as NSString).length
    let from = min(range.location, long)
    field.setSelectedRange(NSRange(location: from, length: min(range.length, long - from)))
    field.scrollRangeToVisible(field.selectedRange())
    #else
    guard let field = root as? UITextInput, field.markedTextRange == nil else { return }
    let (start, end) = (field.beginningOfDocument, field.endOfDocument)
    let from = field.position(from: start, offset: range.location) ?? end
    let to = field.position(from: from, offset: range.length) ?? end
    field.selectedTextRange = field.textRange(from: from, to: to)
    #endif
}

@MainActor @_cdecl("rnkit_field_command")
public func fieldCommand(_ raw: UnsafeMutableRawPointer, _ action: UInt8) {
    let root = Unmanaged<InputView>.fromOpaque(raw).takeUnretainedValue()
    #if os(iOS)
    root.subviews.first(where: { $0 is PendingFocus })?.removeFromSuperview()
    if action != 2 && (root.window == nil || !root.isFirstResponder) {
        let request = PendingFocus(frame: .zero)
        request.isUserInteractionEnabled = false
        request.action = action
        root.addSubview(request)
        return
    }
    #endif
    if root.window != nil {
        applyFieldCommand(root, action)
    } else {
        DispatchQueue.main.async { [weak root] in
            if let root { applyFieldCommand(root, action) }
        }
    }
}
