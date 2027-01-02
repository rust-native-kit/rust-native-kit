use objc2::{
    ClassType, DefinedClass, MainThreadOnly, Message, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject, Sel},
};
use objc2_app_kit::{
    NSColor, NSControl, NSControlTextEditingDelegate, NSEvent, NSFocusRingType, NSFont,
    NSFontAttributeName, NSForegroundColorAttributeName, NSSecureTextField, NSSecureTextFieldCell,
    NSText, NSTextField, NSTextFieldCell, NSTextFieldDelegate, NSTextInputClient, NSTextView,
    NSView,
};
use objc2_foundation::{
    MainThreadMarker, NSAttributedString, NSDictionary, NSNotification, NSObject, NSObjectProtocol,
    NSRange, NSRect, NSString,
};
use rnkit_core::ViewId;
use rnkit_platform::{Edit, EventSink, selection_after};
use std::cell::Cell;

// AppKit's single-line cell normally starts text at the top of a tall
// control. Keep its native drawing, focus ring and field editor, and only
// adjust the text rectangle. Never replace the process-wide cell class.
macro_rules! centered {
    ($cell:ident, $above:ty, $name:literal) => {
        define_class!(
            // SAFETY: Both cells support subclassing. There are no new ivars.
            #[unsafe(super = $above)]
            #[thread_kind = MainThreadOnly]
            #[name = $name]
            struct $cell;

            impl $cell {
                #[unsafe(method(drawingRectForBounds:))]
                fn drawing_rect(&self, bounds:NSRect) -> NSRect {
                    // SAFETY: Same selector, argument and return type as NSCell.
                    let mut rect:NSRect=unsafe {msg_send![super(self),drawingRectForBounds: bounds]};
                    // The cell keeps two points on each side for its bezel.
                    rect.origin.x -= 2.0;
                    rect.size.width += 4.0;
                    if let Some(font)=self.font() {
                        let height=(font.ascender()-font.descender()+font.leading()).ceil();
                        if rect.size.height > height {
                            rect.origin.y += ((rect.size.height-height)/2.0).floor();
                            rect.size.height=height;
                        }
                    }
                    rect
                }
                // AppKit puts the editor of a focused field at the top of the frame
                // it gets. Hand it the centered line, so the text stays in place.
                #[unsafe(method(editWithFrame:inView:editor:delegate:event:))]
                fn edit(
                    &self,
                    frame: NSRect,
                    view: &NSView,
                    editor: &NSText,
                    delegate: Option<&AnyObject>,
                    event: Option<&NSEvent>,
                ) {
                    let frame = self.drawingRectForBounds(frame);
                    // SAFETY: Same selector and arguments as NSCell.
                    unsafe {
                        msg_send![super(self), editWithFrame: frame, inView: view, editor: editor, delegate: delegate, event: event]
                    }
                }
                #[unsafe(method(selectWithFrame:inView:editor:delegate:start:length:))]
                fn select(
                    &self,
                    frame: NSRect,
                    view: &NSView,
                    editor: &NSText,
                    delegate: Option<&AnyObject>,
                    start: isize,
                    length: isize,
                ) {
                    let frame = self.drawingRectForBounds(frame);
                    // SAFETY: Same selector and arguments as NSCell.
                    unsafe {
                        msg_send![super(self), selectWithFrame: frame, inView: view, editor: editor, delegate: delegate, start: start, length: length]
                    }
                }
            }
        );
    };
}
centered!(SingleLineCell, NSTextFieldCell, "RNKitSingleLineCell");
centered!(SecretCell, NSSecureTextFieldCell, "RNKitSecretCell");

define_class!(
    // SAFETY: NSTextField supports subclassing. Its cell remains an NSTextFieldCell.
    #[unsafe(super = NSTextField)]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitSingleLineField"]
    struct SingleLineField;

    impl SingleLineField {
        #[unsafe(method(cellClass))]
        fn cell_class() -> &'static objc2::runtime::AnyClass { SingleLineCell::class() }
    }
);

define_class!(
    // SAFETY: NSSecureTextField supports subclassing. Its cell remains a secure one.
    #[unsafe(super = NSSecureTextField)]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitSecretField"]
    struct SecretField;

    impl SecretField {
        #[unsafe(method(cellClass))]
        fn cell_class() -> &'static objc2::runtime::AnyClass { SecretCell::class() }
    }
);

struct State {
    id: ViewId,
    sink: EventSink,
    writing: Cell<bool>,
    submit: Cell<bool>,
}

define_class!(
    // SAFETY: NSObject supports subclassing. AppKit edits on the main thread.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitFieldDelegate"]
    #[ivars = State]
    struct Delegate;

    // SAFETY: NSObject implements the protocol.
    unsafe impl NSObjectProtocol for Delegate {}
    // SAFETY: All additional delegate methods are optional.
    unsafe impl NSTextFieldDelegate for Delegate {}
    // SAFETY: Both selectors have one notification argument and return void.
    unsafe impl NSControlTextEditingDelegate for Delegate {
        #[unsafe(method(control:textView:doCommandBySelector:))]
        fn command(&self, _control: &NSControl, editor: &NSTextView, selector: Sel) -> bool {
            self.submit_command(editor, selector)
        }

        #[unsafe(method(controlTextDidChange:))]
        fn changed(&self, note: &NSNotification) {
            self.retain().report(note, false);
        }
        #[unsafe(method(controlTextDidEndEditing:))]
        fn ended(&self, note: &NSNotification) {
            self.retain().report(note, true);
        }
    }
);

impl Delegate {
    fn submit_command(&self, editor: &NSTextView, selector: Sel) -> bool {
        // AppKit resolves IME candidates before sending editing commands.
        if !self.ivars().submit.get()
            || selector != objc2::sel!(insertNewline:)
            || editor.hasMarkedText()
        {
            return false;
        }
        use objc2_app_kit::{NSApplication, NSEventType};
        let app = NSApplication::sharedApplication(self.mtm());
        if app
            .currentEvent()
            .is_some_and(|e| e.r#type() == NSEventType::KeyDown && e.isARepeat())
        {
            return true;
        }
        // A callback can remove the field and its delegate immediately.
        let delegate = self.retain();
        let state = delegate.ivars();
        state.sink.press(state.id);
        true
    }
    fn report(&self, note: &NSNotification, ended: bool) {
        let state = self.ivars();
        if state.writing.get() {
            return;
        }
        let Some(field) = note
            .object()
            .and_then(|obj| obj.downcast::<NSTextField>().ok())
        else {
            return;
        };
        let edit = match field.currentEditor() {
            Some(editor)
                if !ended
                    && editor
                        .downcast_ref::<NSTextView>()
                        .is_some_and(|view| view.hasMarkedText()) =>
            {
                Edit::Composing
            }
            Some(editor) if !ended => Edit::Commit(editor.string().to_string()),
            _ => Edit::Commit(field.stringValue().to_string()),
        };
        state.sink.edit(state.id, edit);
    }
}

pub(super) struct Field {
    pub view: Retained<NSTextField>,
    delegate: Retained<Delegate>,
}

/// As faint as on the other platforms. The color of AppKit is nearly the one of
/// what somebody writes. The Swift part keeps the font of it up to date.
fn show_hint(view: &NSTextField, hint: &str) {
    let color = NSColor::textColor().colorWithAlphaComponent(0.3);
    let font = view.font().unwrap_or_else(|| NSFont::systemFontOfSize(17.));
    // SAFETY: both names take the kind of object that stands beside them.
    let hint = unsafe {
        let names = [NSForegroundColorAttributeName, NSFontAttributeName];
        let values: [&AnyObject; 2] = [color.as_ref(), font.as_ref()];
        NSAttributedString::new_with_attributes(
            &NSString::from_str(hint),
            &NSDictionary::from_slices(&names, &values),
        )
    };
    view.setPlaceholderAttributedString(Some(&hint));
}

impl Field {
    pub fn new(
        mtm: MainThreadMarker,
        hint: &str,
        id: ViewId,
        sink: EventSink,
        secret: bool,
    ) -> Self {
        let view: Retained<NSTextField> = if secret {
            // SAFETY: The subclass adds no state and inherits the designated initializer.
            let field: Retained<SecretField> = unsafe { msg_send![SecretField::class(), new] };
            field.into_super().into_super()
        } else {
            // SAFETY: As above.
            let field: Retained<SingleLineField> =
                unsafe { msg_send![SingleLineField::class(), new] };
            field.into_super()
        };
        view.setUsesSingleLineMode(true);
        view.setBezeled(false);
        view.setBordered(false);
        // AppKit fills a field with its own color, black in dark mode.
        view.setDrawsBackground(false);
        view.setFocusRingType(NSFocusRingType::None);
        view.setFont(Some(&NSFont::systemFontOfSize(17.)));
        view.setTextColor(Some(&NSColor::textColor()));
        show_hint(&view, hint);
        let delegate = Delegate::alloc(mtm).set_ivars(State {
            id,
            sink,
            writing: Cell::new(false),
            submit: Cell::new(false),
        });
        // SAFETY: NSObject has no further initialization requirements.
        let delegate: Retained<Delegate> = unsafe { msg_send![super(delegate), init] };
        // SAFETY: The delegate is retained until explicitly disconnected in Drop.
        unsafe { view.setDelegate(Some(ProtocolObject::from_ref(&*delegate))) };
        Self { view, delegate }
    }

    pub fn enable_submit(&self) {
        self.delegate.ivars().submit.set(true);
    }
    pub fn write(&self, value: &str, string: &NSString) {
        let current = self.view.currentEditor().map(|editor| {
            let selection = editor.selectedRange();
            let (start, end) = selection_after(
                &editor.string().to_string(),
                value,
                selection.location,
                selection.location.saturating_add(selection.length),
            );
            (editor, NSRange::new(start, end - start))
        });
        self.delegate.ivars().writing.set(true);
        self.view.setStringValue(string);
        if let Some((editor, range)) = current {
            editor.setSelectedRange(range);
        }
        self.delegate.ivars().writing.set(false);
    }
}
impl Drop for Field {
    fn drop(&mut self) {
        // SAFETY: Clear the weak delegate before releasing its last owner.
        unsafe { self.view.setDelegate(None) };
    }
}
