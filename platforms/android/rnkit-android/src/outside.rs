//! Observe a completed tap without changing which child receives the gesture.
use rnkit_android_sdk::{
    Env, Global, Reference,
    android::{
        content::Context,
        graphics::Rect,
        view::{MotionEvent, View, ViewConfiguration, ViewGroup},
        widget::{FrameLayout, LinearLayout},
    },
    extend_local,
    java::lang::{Runnable, r#ref::WeakReference},
};
use std::cell::Cell;

struct Contact {
    field: Global<WeakReference>,
    x: f32,
    y: f32,
}

pub(super) struct OutsideTap {
    slop: f32,
    contact: Cell<Option<Contact>>,
}

impl OutsideTap {
    pub(super) fn new(context: &Context) -> Self {
        let slop = ViewConfiguration::get(context.env(), context)
            .map_or(0., |c| c.get_scaled_touch_slop() as f32);
        Self {
            slop,
            contact: Cell::new(None),
        }
    }

    fn begin(&self, root: &ViewGroup, x: f32, y: f32) -> Option<Contact> {
        let field = root.find_focus()?;
        if !field.on_check_is_text_editor() || !field.has_window_focus() {
            return None;
        }
        let rect = Rect::new(root.env());
        field.get_drawing_rect(rect);
        root.offset_descendant_rect_to_my_coords(field, rect);
        if rect.contains_int_int(x as i32, y as i32) {
            return None;
        }
        let field = WeakReference::new_object(root.env(), field).global();
        Some(Contact { field, x, y })
    }

    pub(super) fn dispatch(
        &self,
        root: &ViewGroup,
        event: &MotionEvent,
        send: impl FnOnce() -> bool,
    ) -> bool {
        let action = event.get_action_masked();
        let contact = self.contact.take();
        if action == MotionEvent::ACTION_DOWN {
            let next = self.begin(root, event.get_x(), event.get_y());
            let watching = next.is_some();
            self.contact.set(next);
            // A blank part of the background has no other recipient for UP.
            return send() || watching;
        }
        let Some(contact) = contact else {
            return send();
        };
        let handled = send();
        if !matches!(action, MotionEvent::ACTION_MOVE | MotionEvent::ACTION_UP)
            || (event.get_x() - contact.x).hypot(event.get_y() - contact.y) > self.slop
            || event.get_event_time() - event.get_down_time()
                >= i64::from(ViewConfiguration::get_long_press_timeout(event.env()))
        {
            return handled;
        }
        if action == MotionEvent::ACTION_MOVE {
            self.contact.set(Some(contact));
        } else {
            // View posts performClick. Let it move focus or replace the page
            // first. Never dismiss a new editor or keep a closed dialog alive.
            let weak = contact.field;
            root.post(Runnable::from_fn_local(root.env(), move |this| {
                if let Some(field) = weak
                    .get(this.env())
                    .get()
                    .and_then(|v| v.as_any().cast::<View>())
                    && field.is_focused()
                    && field.has_window_focus()
                    && field.is_attached_to_window()
                {
                    crate::input::dismiss_keyboard(field);
                    field.clear_focus();
                }
            }));
        }
        true
    }
}

pub(super) fn root<'a>(env: Env<'a>, context: &Context) -> &'a FrameLayout {
    let class = extend_local::<FrameLayout, OutsideTap>(env, |class| {
        class.dispatch_touch_event(|tap, this, event| {
            let Some(event) = event else { return false };
            tap.dispatch(this.object().upcast(), event, || {
                this.above().dispatch_touch_event(event)
            })
        });
    });
    class.new_context(env, OutsideTap::new(context), context)
}

pub(super) fn dialog<'a>(env: Env<'a>, context: &Context) -> &'a LinearLayout {
    let class = extend_local::<LinearLayout, OutsideTap>(env, |class| {
        class.dispatch_touch_event(|tap, this, event| {
            let Some(event) = event else { return false };
            tap.dispatch(this.object().upcast(), event, || {
                this.above().dispatch_touch_event(event)
            })
        });
    });
    class.new_context(env, OutsideTap::new(context), context)
}
