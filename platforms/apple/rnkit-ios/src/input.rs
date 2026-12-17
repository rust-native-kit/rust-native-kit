use objc2::{DefinedClass, MainThreadOnly, Message, define_class, msg_send, rc::Retained};
use objc2_foundation::{MainThreadMarker, NSRange, NSString};
use objc2_ui_kit::{
    UIContentSizeCategoryAdjusting, UIControlEvents, UIFontMetrics, UITextBorderStyle, UITextField,
    UITextInput,
};
use rnkit_apple::ActionTarget;
use rnkit_core::ViewId;
use rnkit_platform::{Edit, EventSink, selection_after};

const EDIT: UIControlEvents = UIControlEvents::EditingChanged.union(UIControlEvents::EditingDidEnd);

struct Events {
    sink: EventSink,
    id: ViewId,
}

define_class!(
    // SAFETY: UITextField is subclassable. This instance and its ivars
    // are confined to the main thread.
    #[unsafe(super = UITextField)]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitTextField"]
    #[ivars = Events]
    struct NativeField;

    impl NativeField {
        // UIKit can change the marked range without emitting EditingChanged.
        #[unsafe(method(setMarkedText:selectedRange:))]
        fn mark(&self, text: Option<&NSString>, range: NSRange) {
            let field=self.retain();
            let events=field.ivars();
            events.sink.edit(events.id,Edit::Composing);
            // SAFETY: Forward the original UITextInput arguments unchanged.
            unsafe { let _:()=msg_send![super(self),setMarkedText:text,selectedRange:range]; }
            if field.markedTextRange().is_none() { field.report(); }
        }

        #[unsafe(method(unmarkText))]
        fn unmark(&self) {
            let field=self.retain();
            let marked=field.markedTextRange().is_some();
            // SAFETY: UITextInput's unmarkText takes no arguments and returns void.
            unsafe { let _:()=msg_send![super(self),unmarkText]; }
            if marked {field.report();}
        }
    }
);

impl NativeField {
    fn report(&self) {
        let edit = if self.markedTextRange().is_some() {
            Edit::Composing
        } else {
            Edit::Commit(self.text().map(|s| s.to_string()).unwrap_or_default())
        };
        let events = self.ivars();
        events.sink.edit(events.id, edit);
    }
}

pub(super) struct Field {
    pub view: Retained<UITextField>,
    target: Retained<ActionTarget>,
    submit: Option<Retained<ActionTarget>>,
}

impl Field {
    pub fn new(mtm: MainThreadMarker, hint: &str, id: ViewId, sink: EventSink) -> Self {
        let object = NativeField::alloc(mtm).set_ivars(Events { sink, id });
        // SAFETY: All ivars are initialized, and UITextField inherits init.
        let field: Retained<NativeField> = unsafe { msg_send![super(object), init] };
        let view = field.into_super();
        view.setPlaceholder(Some(&NSString::from_str(hint)));
        view.setBorderStyle(UITextBorderStyle::RoundedRect);
        if let Some(font) = view.font() {
            let scaled = UIFontMetrics::defaultMetrics().scaledFontForFont(&font);
            view.setFont(Some(&scaled));
            view.setAdjustsFontForContentSizeCategory(true);
        }
        let target = ActionTarget::new(mtm, move |sender| {
            if let Some(field) = sender.downcast_ref::<NativeField>() {
                field.retain().report();
            }
        });
        // SAFETY: The selector accepts the sending control and stays connected
        // only as long as this field owns the target.
        unsafe {
            view.addTarget_action_forControlEvents(Some(&target), ActionTarget::selector(), EDIT)
        };
        Self {
            view,
            target,
            submit: None,
        }
    }
    pub fn enable_submit(&mut self) {
        if self.submit.is_some() {
            return;
        }
        let action = ActionTarget::new(self.view.mtm(), move |sender| {
            if let Some(field) = sender.downcast_ref::<NativeField>()
                && field.markedTextRange().is_none()
            {
                let field = field.retain();
                let events = field.ivars();
                events.sink.press(events.id);
            }
        });
        // SAFETY: The target has the expected selector and is kept by this field.
        unsafe {
            self.view.addTarget_action_forControlEvents(
                Some(&action),
                ActionTarget::selector(),
                UIControlEvents::EditingDidEndOnExit,
            )
        };
        self.submit = Some(action);
    }
    pub fn write(&self, value: &str, text: &NSString) {
        let view = &self.view;
        let selection = view.selectedTextRange().map(|range| {
            let start = view.beginningOfDocument();
            let a = view
                .offsetFromPosition_toPosition(&start, &range.start())
                .max(0) as usize;
            let b = view
                .offsetFromPosition_toPosition(&start, &range.end())
                .max(0) as usize;
            let old = view.text().map(|s| s.to_string()).unwrap_or_default();
            selection_after(&old, value, a, b)
        });
        view.setText(Some(text));
        if let Some((a, b)) = selection {
            let start = view.beginningOfDocument();
            if let Some(a) = view.positionFromPosition_offset(&start, a as isize)
                && let Some(b) = view.positionFromPosition_offset(&start, b as isize)
                && let Some(range) = view.textRangeFromPosition_toPosition(&a, &b)
            {
                view.setSelectedTextRange(Some(&range));
            }
        }
    }
}
impl Drop for Field {
    fn drop(&mut self) {
        if let Some(action) = &self.submit {
            // SAFETY: Remove the matching target before releasing it.
            unsafe {
                self.view.removeTarget_action_forControlEvents(
                    Some(action),
                    Some(ActionTarget::selector()),
                    UIControlEvents::EditingDidEndOnExit,
                )
            };
        }
        // SAFETY: Disconnect exactly the target, action and mask installed above.
        unsafe {
            self.view.removeTarget_action_forControlEvents(
                Some(&self.target),
                Some(ActionTarget::selector()),
                EDIT,
            )
        };
    }
}
