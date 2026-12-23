//! A UITextView under the page, which nobody sees.
use crate::{Ask, Typed, talk::Talk};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class,
    ffi::objc_msgSend,
    msg_send,
    rc::Retained,
    runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject, Sel},
    sel,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{
    NSArray, NSNotification, NSNotificationCenter, NSRange, NSRunLoopCommonModes, NSString, NSValue,
};
use objc2_ui_kit::{
    NSObjectUIAccessibility, NSValueUIGeometryExtensions, UIColor, UIFont,
    UIKeyboardFrameEndUserInfoKey, UIKeyboardWillChangeFrameNotification, UIResponder,
    UIScrollView, UIScrollViewDelegate, UITextInlinePredictionType, UITextInput, UITextRange,
    UITextSelectionRect, UITextView, UITextViewDelegate, UIView,
};
use rust_native::{
    ios::{NativeExt, native},
    prelude::*,
};
use std::cell::OnceCell;

struct Ivars {
    talk: Talk,
    keyboard: NativeEvent<f32>,
    field: OnceCell<Retained<Words>>,
}
define_class!(
    // SAFETY: UITextView may be subclassed, and what is overridden calls
    // the method it replaces.
    #[unsafe(super(UITextView, UIScrollView, UIView, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitEditorText"]
    struct Words;

    impl Words {
        #[unsafe(method(deleteBackward))]
        fn back(&self) {
            // SAFETY: The delegate is the view that made this one.
            let host = self.delegate();
            let host = host.as_deref().and_then(|d| {
                let d: &AnyObject = d.as_ref();
                d.downcast_ref::<Host>()
            });
            if let Some(host) = host {
                host.ivars().talk.back(&host.here())
            }
            // SAFETY: UITextView has it.
            let _: () = unsafe { msg_send![super(self), deleteBackward] };
        }
        // The page marks what is chosen. The system would put the round
        // grips of this field over the page, and black ones, as it does
        // not know a color that is clear.
        #[unsafe(method_id(selectionRectsForRange:))]
        fn marks(&self, _: &UITextRange) -> Retained<NSArray<UITextSelectionRect>> {
            NSArray::new()
        }
    }
);
define_class!(
    // The field itself lies under the page. There a tap beside it is
    // none that takes the keyboard away.
    // SAFETY: UIView may be subclassed, and what is overridden calls the
    // method it replaces.
    #[unsafe(super(UIView, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitEditorHost"]
    #[ivars = Ivars]
    struct Host;

    impl Host {
        #[unsafe(method(didMoveToWindow))]
        fn moved(&self) {
            // SAFETY: UIView has it.
            let _: () = unsafe { msg_send![super(self), didMoveToWindow] };
            let field = self.field();
            match self.window() {
                Some(window) => window.insertSubview_atIndex(field, 0),
                None => {
                    field.resignFirstResponder();
                    field.removeFromSuperview()
                }
            }
            self.settle();
        }
        #[unsafe(method(layoutSubviews))]
        fn laid_out(&self) {
            // SAFETY: As above.
            let _: () = unsafe { msg_send![super(self), layoutSubviews] };
            self.settle();
        }
        #[unsafe(method(rnkitTell))]
        fn tell(&self) {
            self.ivars().talk.tell(self.here());
            self.settle();
        }
        #[unsafe(method(rnkitKeyboard:))]
        fn keyboard(&self, note: &NSNotification) {
            let Some(window) = self.window() else { return };
            // SAFETY: It is a string that never changes.
            let key = unsafe { UIKeyboardFrameEndUserInfoKey };
            let frame = note.userInfo().and_then(|info| info.objectForKey(key));
            let Some(frame) = frame.and_then(|v| v.downcast::<NSValue>().ok()) else {
                return;
            };
            // SAFETY: UIKit puts a rectangle there.
            let frame = window.convertRect_fromWindow(unsafe { frame.CGRectValue() }, None);
            let end = window.bounds().size.height;
            let (top, low) = (frame.origin.y, frame.origin.y + frame.size.height);
            // One that floats covers no side of the window.
            let covers = if low < end - 1. { 0. } else { (end - top).max(0.) };
            self.ivars().keyboard.send(covers as f32);
        }
    }
    // SAFETY: Nothing more is asked of them.
    unsafe impl NSObjectProtocol for Host {}
    // SAFETY: As above.
    unsafe impl UIScrollViewDelegate for Host {}
    // SAFETY: Both methods have the arguments that UIKit gives them.
    unsafe impl UITextViewDelegate for Host {
        #[unsafe(method(textViewDidChange:))]
        fn changed(&self, _: &UITextView) {
            self.news()
        }
        #[unsafe(method(textViewDidChangeSelection:))]
        fn chosen(&self, _: &UITextView) {
            self.news()
        }
    }
);
/// What the system would like to come next is no text yet.
///
/// A text view hands this setting on to another object. So its class has
/// no such method, which the checks of `msg_send!` take for a mistake.
fn guess_nothing(field: &UITextView) {
    type Set = unsafe extern "C-unwind" fn(&UITextView, Sel, UITextInlinePredictionType);
    let set = sel!(setInlinePredictionType:);
    // There is none before iOS 17.
    if !field.respondsToSelector(set) {
        return;
    }
    // SAFETY: The view answers to it, with one number and nothing back.
    unsafe {
        let send = std::mem::transmute::<unsafe extern "C-unwind" fn(), Set>(objc_msgSend);
        send(field, set, UITextInlinePredictionType::No)
    }
}
/// The field breaks a line with a sign of its own.
fn read(text: &NSString) -> String {
    text.to_string().replace('\u{2028}', "\u{b}")
}
impl Host {
    fn field(&self) -> &UITextView {
        self.ivars().field.get().expect("a field")
    }
    fn here(&self) -> Typed {
        let field = self.field();
        #[allow(deprecated)]
        let NSRange { location, length } = field.selectedRange();
        Typed {
            text: read(&field.text()),
            from: location,
            to: location + length,
            composing: field.markedTextRange().is_some(),
        }
    }
    fn news(&self) {
        if !self.ivars().talk.news() {
            return;
        }
        // SAFETY: The method takes no argument, and the run loop holds
        // the view until then.
        unsafe {
            let modes = NSArray::from_slice(&[NSRunLoopCommonModes]);
            let _: () = msg_send![
                self,
                performSelector: sel!(rnkitTell),
                withObject: None::<&AnyObject>,
                afterDelay: 0f64,
                inModes: &*modes
            ];
        }
    }
    /// Puts the field where its caret is that of the page.
    fn settle(&self) {
        let field = self.field();
        let Some(window) = field.window() else { return };
        let at = self.convertPoint_toView(CGPoint::ZERO, Some(&window));
        let caret = field.selectedTextRange().map_or(CGRect::ZERO, |range| {
            field.caretRectForPosition(&range.end())
        });
        let within = |v: f64| if v.is_finite() { v } else { 0. };
        field.setFrame(CGRect::new(
            CGPoint::new(at.x - within(caret.origin.x), at.y - within(caret.origin.y)),
            CGSize::new(600., 40.),
        ));
    }
    fn answer(&self, ask: &Ask) {
        let (talk, field) = (&self.ivars().talk, self.field());
        let act = talk.answer(ask, || self.here());
        talk.write(|| {
            if let Some(text) = act.text {
                field.setText(Some(&NSString::from_str(&text)))
            }
            if let Some((from, to)) = act.chosen {
                #[allow(deprecated)]
                field.setSelectedRange(NSRange::new(from, to - from));
            }
        });
        if act.hide {
            field.resignFirstResponder();
        }
        if act.show {
            field.becomeFirstResponder();
        }
        self.settle();
    }
}

pub(crate) fn view(
    ask: NativeProp<Ask>,
    typed: NativeEvent<(u32, Typed)>,
    start: NativeEvent<()>,
    keyboard: NativeEvent<f32>,
) -> Native {
    native(move |mtm: MainThreadMarker| {
        let view = Host::alloc(mtm).set_ivars(Ivars {
            talk: Talk::new(typed.clone(), start.clone()),
            keyboard: keyboard.clone(),
            field: OnceCell::new(),
        });
        // SAFETY: `init` is an initializer of UIView.
        let view: Retained<Host> = unsafe { msg_send![super(view), init] };
        let field = Words::alloc(mtm).set_ivars(());
        // SAFETY: `init` is an initializer of UITextView.
        let field: Retained<Words> = unsafe { msg_send![super(field), init] };
        let clear = UIColor::clearColor();
        field.setBackgroundColor(Some(&clear));
        field.setTextColor(Some(&clear));
        // SAFETY: It is a color.
        unsafe { field.setTintColor(Some(&clear)) };
        field.setFont(Some(&UIFont::systemFontOfSize(17.)));
        field.setScrollEnabled(false);
        field.setAccessibilityElementsHidden(true, mtm);
        guess_nothing(&field);
        // SAFETY: The field does not keep it alive, and goes with it.
        unsafe { field.setDelegate(Some(ProtocolObject::from_ref(&*view))) };
        let _ = view.ivars().field.set(field);
        // SAFETY: The method takes a notification. The center forgets the
        // view by itself.
        unsafe {
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                &view,
                sel!(rnkitKeyboard:),
                Some(UIKeyboardWillChangeFrameNotification),
                None,
            )
        };
        view
    })
    .bind_native(move || ask.get(), |view: &Host, ask: &Ask| view.answer(ask))
}
