//! A finger that pulls a view at its start down and lets go.
use rnkit_android_sdk::{
    Env, ListenerScope,
    android::view::{MotionEvent as Motion, View, View_OnTouchListener},
};
use std::cell::Cell;

pub(super) fn watch(
    view: &View,
    owner: &ListenerScope,
    density: f32,
    pulled: impl for<'a> Fn(Env<'a>) + 'static,
) {
    let distance = f32::from(rnkit_layout::PULL_DISTANCE) * density;
    // The system hands over a press on a control only after the finger has
    // moved, so the first event seen can already be a move.
    let start = Cell::new(None);
    let listener = owner.install(|| {
        View_OnTouchListener::from_fn_local(view.env(), move |this, view, event| {
            let (Some(view), Some(event)) = (view, event) else {
                return false;
            };
            if view.get_scroll_y() > 0 {
                start.set(None);
                return false;
            }
            let y = event.get_raw_y();
            match event.get_action_masked() {
                Motion::ACTION_DOWN => start.set(Some(y)),
                Motion::ACTION_MOVE if start.get().is_none() => start.set(Some(y)),
                Motion::ACTION_UP => {
                    if start.take().is_some_and(|from| y - from >= distance) {
                        pulled(this.env());
                    }
                }
                Motion::ACTION_CANCEL => start.set(None),
                _ => {}
            }
            false
        })
    });
    view.set_on_touch_listener(listener);
}
