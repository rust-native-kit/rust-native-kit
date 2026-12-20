//! A single FrameLayout owns focus, press tracking and accessibility. Native
//! onTouchEvent handles touch slop, keyboard clicks and ScrollView interception.
use rnkit_android_sdk::{
    Env, Reference,
    android::{
        content::Context,
        view::{InputDevice, MotionEvent, View, ViewConfiguration, ViewGroup},
        widget::{Button, FrameLayout, HorizontalScrollView, ScrollView},
    },
    extend_local,
    java::lang::String as JavaString,
};
use rnkit_platform::PressChange;
use std::{cell::Cell, rc::Rc};

// Only a synchronous Android click may request feedback. Carry one request
// out of the Rust callback so remounting content cannot invalidate its target.
thread_local! {
    static FEEDBACK: Cell<Option<i32>> = const { Cell::new(None) };
}

/// Request a native HapticFeedbackConstants effect for the current click.
pub fn request_click_feedback(effect: i32) {
    FEEDBACK.set(Some(effect));
}

pub(super) fn dispatch_click(root: &FrameLayout, run: impl FnOnce()) {
    let outer = FEEDBACK.take();
    run();
    if let Some(effect) = FEEDBACK.replace(outer) {
        root.perform_haptic_feedback_int(effect);
    }
}

type Handler = dyn for<'a> Fn(Env<'a>, u64, PressChange);
pub(super) type Interaction = Rc<Handler>;

// Android posts the end of pressed feedback. During a burst, a pending
// release from an earlier tap can clear a later press between DOWN and UP.
// Protect only a short, stationary second tap that Android visibly accepted.
// Android still handles click dispatch, long presses and scrolling.
#[derive(Default)]
struct RepeatTap {
    last_up: Cell<Option<i64>>,
    pressed: Cell<Option<i64>>,
}

impl RepeatTap {
    fn touch(&self, view: &View, event: &MotionEvent, native: impl FnOnce() -> bool) -> bool {
        let previous = self.last_up.take();
        let pressed = self.pressed.take();
        match event.get_action_masked() {
            MotionEvent::ACTION_DOWN => {
                let handled = native();
                if handled
                    && previous.is_some_and(|up| {
                        let interval = event.get_down_time() - up;
                        (0..=i64::from(ViewConfiguration::get_double_tap_timeout(event.env())))
                            .contains(&interval)
                    })
                    && view.is_pressed()
                    && view.is_enabled()
                    && event.get_source() == InputDevice::SOURCE_TOUCHSCREEN
                {
                    self.pressed.set(Some(event.get_down_time()));
                }
                handled
            }
            MotionEvent::ACTION_UP => {
                let now = event.get_event_time();
                if pressed.is_some_and(|down| {
                    down == event.get_down_time()
                        && (0..=i64::from(ViewConfiguration::get_tap_timeout(event.env())))
                            .contains(&(now - down))
                }) && !view.is_pressed()
                    && view.is_enabled()
                    && view.is_clickable()
                    && view.has_window_focus()
                    && (0.0..view.get_width() as f32).contains(&event.get_x())
                    && (0.0..view.get_height() as f32).contains(&event.get_y())
                {
                    view.set_pressed(true);
                }
                let handled = native();
                if handled && view.is_pressed() {
                    self.last_up.set(Some(now));
                }
                handled
            }
            // Movement, cancellation or a second pointer disarms recovery.
            _ => native(),
        }
    }
}

struct Action {
    repeat: RepeatTap,
    id: u64,
    notify: std::rc::Weak<Handler>,
    previous: Cell<[bool; 3]>,
}

impl Action {
    fn changed(&self, view: &View) {
        let Some(send) = self.notify.upgrade() else {
            return;
        };
        let state = [view.is_pressed(), view.is_hovered(), view.is_focused()];
        let previous = self.previous.replace(state);
        for (n, (yes, no)) in [
            (PressChange::Down, PressChange::Up),
            (PressChange::Enter, PressChange::Leave),
            (PressChange::Focus, PressChange::Blur),
        ]
        .into_iter()
        .enumerate()
        {
            if previous[n] != state[n] {
                send(view.env(), self.id, if state[n] { yes } else { no });
            }
        }
    }
}
/// Retain the native text, input and accessibility behavior of android.widget.Button.
pub(super) fn button<'a>(
    env: Env<'a>,
    context: &'a Context,
    id: u64,
    notify: &Interaction,
) -> &'a Button {
    let class = extend_local::<Button, Action>(env, |class| {
        class.on_touch_event(|action, this, event| {
            let Some(event) = event else { return false };
            action.repeat.touch(this.object().upcast(), event, || {
                this.above().on_touch_event(event)
            })
        });
        class.drawable_state_changed(|action, this| {
            this.above().drawable_state_changed();
            action.changed(this.object().upcast());
        });
    });
    class.new_context(
        env,
        Action {
            id,
            notify: Rc::downgrade(notify),
            previous: Cell::default(),
            repeat: RepeatTap::default(),
        },
        context,
    )
}

fn build<'a>(env: Env<'a>, context: &'a Context, action: Action) -> &'a FrameLayout {
    let class = extend_local::<FrameLayout, Action>(env, |class| {
        class.get_accessibility_class_name(|_, this| {
            Some(JavaString::from_rust(this.env(), "android.widget.Button").upcast())
        });
        class.on_touch_event(|action, this, event| {
            let Some(event) = event else { return false };
            action.repeat.touch(this.object().upcast(), event, || {
                this.above().on_touch_event(event)
            })
        });
        class.drawable_state_changed(|action, this| {
            this.above().drawable_state_changed();
            action.changed(this.object().upcast());
        });
    });
    class.new_context(env, action, context)
}

/// The system waits before a button in a scroll view looks pressed, in case
/// the finger scrolls. Show the press at once. Scrolling still cancels it.
pub(super) fn scroller<'a>(
    env: Env<'a>,
    context: &'a Context,
    horizontal: bool,
) -> &'a FrameLayout {
    struct Prompt;
    if horizontal {
        let class = extend_local::<HorizontalScrollView, Prompt>(env, |class| {
            class.should_delay_child_pressed_state(|_, _| false);
        });
        class.new_context(env, Prompt, context).upcast()
    } else {
        let class = extend_local::<ScrollView, Prompt>(env, |class| {
            class.should_delay_child_pressed_state(|_, _| false);
        });
        class.new_context(env, Prompt, context).upcast()
    }
}

pub(super) fn create<'a>(
    env: Env<'a>,
    context: &'a Context,
    id: u64,
    observe: bool,
    notify: &Interaction,
) -> &'a FrameLayout {
    // The SDK caches each subclass. A button without an observer never
    // crosses JNI on drawable-state changes.
    let frame = if observe {
        build(
            env,
            context,
            Action {
                id,
                notify: Rc::downgrade(notify),
                previous: Cell::default(),
                repeat: RepeatTap::default(),
            },
        )
    } else {
        let class = extend_local::<FrameLayout, RepeatTap>(env, |class| {
            class.on_touch_event(|repeat, this, event| {
                let Some(event) = event else { return false };
                repeat.touch(this.object().upcast(), event, || {
                    this.above().on_touch_event(event)
                })
            });
            class.get_accessibility_class_name(|_, this| {
                Some(JavaString::from_rust(this.env(), "android.widget.Button").upcast())
            });
        });
        class.new_context(env, RepeatTap::default(), context)
    };
    frame.set_clickable(true);
    frame.set_focusable(true);
    frame.set_descendant_focusability(ViewGroup::FOCUS_BLOCK_DESCENDANTS);
    frame
}
