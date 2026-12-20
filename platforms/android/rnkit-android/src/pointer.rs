//! Convert one Android delivery, including historical coordinates, to one batch.
use rnkit_android_sdk::{
    Env, Global, ListenerScope, Reference,
    android::view::{MotionEvent as Motion, View, View_OnHoverListener, View_OnTouchListener},
    java::lang::Runnable,
};
use rnkit_platform::{
    GestureTimer, PointerBatch, PointerEvent as Point, PointerKind as Kind, PointerPhase as Phase,
};
use std::rc::{Rc, Weak};

type Handler = dyn for<'a> Fn(Env<'a>, u64, PointerBatch);
pub(super) type Input = Rc<Handler>;

/// Owns the touch and hover listeners on a native Android view.
pub struct PointerBinding {
    view: Global<View>,
    _input: Input,
}

impl Drop for PointerBinding {
    fn drop(&mut self) {
        rnkit_android_sdk::attach(|env| {
            let view = self.view.get(env);
            view.set_on_touch_listener(rnkit_android_sdk::Null);
            view.set_on_hover_listener(rnkit_android_sdk::Null);
        });
    }
}

/// Receive Android motion events in logical units, including historical
/// samples. Set `capture` to prevent parent interception during a gesture.
/// This owns both listener slots. Keep one binding per view until cleanup.
#[must_use = "dropping the binding stops pointer reports"]
pub fn watch_pointer(
    view: &View,
    capture: bool,
    receive: impl Fn(PointerBatch) + 'static,
) -> PointerBinding {
    let density = view
        .get_resources()
        .and_then(|resources| resources.get_display_metrics())
        .map_or(1.0, |metrics| metrics.density());
    let input: Input = Rc::new(move |_, _, batch| receive(batch));
    bind(view, 0, density, capture, &input);
    PointerBinding {
        view: view.global(),
        _input: input,
    }
}

pub(super) struct Stream {
    id: u64,
    input: Weak<Handler>,
    logical: Option<(f32, f32)>,
    unit: f32,
    capture: bool,
}
impl Stream {
    #[cfg(feature = "canvas")]
    pub fn drawing(input: &Input, id: u64, width: f32, height: f32) -> Self {
        Self {
            id,
            input: Rc::downgrade(input),
            logical: Some((width, height)),
            unit: 1.,
            capture: true,
        }
    }
    pub fn touch(&self, env: Env<'_>, view: &View, event: &Motion, hover: bool) -> bool {
        let Some(send) = self.input.upgrade() else {
            return false;
        };
        let action = event.get_action_masked();
        let phase = match action {
            Motion::ACTION_DOWN | Motion::ACTION_POINTER_DOWN => Phase::Down,
            Motion::ACTION_MOVE => Phase::Move,
            Motion::ACTION_UP | Motion::ACTION_POINTER_UP => {
                if event.get_flags() & Motion::FLAG_CANCELED != 0 {
                    Phase::Cancel
                } else {
                    Phase::Up
                }
            }
            Motion::ACTION_CANCEL => Phase::Cancel,
            Motion::ACTION_HOVER_MOVE if hover => Phase::Hover,
            _ => return false,
        };
        if action == Motion::ACTION_DOWN
            && self.capture
            && let Some(parent) = view.get_parent()
        {
            parent.request_disallow_intercept_touch_event(true)
        }
        let (dx, dy) = self
            .logical
            .map_or((self.unit, self.unit), |(width, height)| {
                (
                    width / view.get_width().max(1) as f32,
                    height / view.get_height().max(1) as f32,
                )
            });
        let buttons = event.get_button_state() as u32;
        let sample = |i: i32, history: Option<i32>| {
            let kind = match event.get_tool_type(i) {
                Motion::TOOL_TYPE_STYLUS => Kind::Pen,
                Motion::TOOL_TYPE_ERASER => Kind::Eraser,
                Motion::TOOL_TYPE_FINGER => Kind::Touch,
                Motion::TOOL_TYPE_MOUSE => Kind::Mouse,
                _ => Kind::Unknown,
            };
            let id = event.get_pointer_id(i) as u64;
            let (x, y, time) = if let Some(h) = history {
                (
                    event.get_historical_x_int_int(i, h),
                    event.get_historical_y_int_int(i, h),
                    event.get_historical_event_time(h),
                )
            } else {
                (
                    event.get_x_int(i),
                    event.get_y_int(i),
                    event.get_event_time(),
                )
            };
            let pressed = matches!(phase, Phase::Down | Phase::Move);
            let mut point = Point::new(id, kind, phase, x * dx, y * dy, time as f64)
                .with_buttons(if pressed && buttons == 0 { 1 } else { buttons });
            if matches!(kind, Kind::Pen | Kind::Eraser | Kind::Touch) {
                let axis = |axis| {
                    if let Some(h) = history {
                        event.get_historical_axis_value_int_int_int(axis, i, h)
                    } else {
                        event.get_axis_value_int_int(axis, i)
                    }
                };
                point = point.with_pressure(axis(Motion::AXIS_PRESSURE));
                if kind != Kind::Touch {
                    let (s, c) = axis(Motion::AXIS_TILT).sin_cos();
                    let (x, y) = axis(Motion::AXIS_ORIENTATION).sin_cos();
                    point = point.with_tilt(
                        (s * x).atan2(c).to_degrees(),
                        (-s * y).atan2(c).to_degrees(),
                    );
                }
            }
            point
        };
        let all = matches!(
            action,
            Motion::ACTION_MOVE | Motion::ACTION_CANCEL | Motion::ACTION_HOVER_MOVE
        );
        let count = if all { event.get_pointer_count() } else { 1 };
        let start = if all { 0 } else { event.get_action_index() };
        let history = if phase == Phase::Move {
            event.get_history_size()
        } else {
            0
        };
        let input = if history == 0 && count == 1 {
            PointerBatch::One(sample(start, None))
        } else {
            let mut points = Vec::with_capacity((count * (history + 1)) as usize);
            for h in 0..history {
                for i in 0..count {
                    points.push(sample(i, Some(h)));
                }
            }
            for i in start..start + count {
                points.push(sample(i, None));
            }
            PointerBatch::Many(points)
        };
        send(env, self.id, input);
        true
    }
}

pub(super) fn bind(view: &View, id: u64, density: f32, capture: bool, input: &Input) {
    let stream = Rc::new(Stream {
        id,
        input: Rc::downgrade(input),
        logical: None,
        unit: 1. / density,
        capture,
    });
    let touches = stream.clone();
    let touch = View_OnTouchListener::from_fn_local(view.env(), move |this, v, e| {
        let (Some(v), Some(e)) = (v, e) else {
            return false;
        };
        touches.touch(this.env(), v, e, false)
    });
    view.set_on_touch_listener(touch);
    let hover = View_OnHoverListener::from_fn_local(view.env(), move |this, v, e| {
        if let (Some(v), Some(e)) = (v, e) {
            stream.touch(this.env(), v, e, true);
        }
        false
    });
    view.set_on_hover_listener(hover);
}

pub(super) struct Timer {
    action: Global<Runnable>,
    _owner: ListenerScope,
}
impl Timer {
    pub fn post(view: &View, id: u64, input: &Input, timer: GestureTimer) -> Option<Self> {
        let owner = ListenerScope::default();
        let callback = Rc::downgrade(input);
        let task = owner.install(|| {
            Runnable::from_fn_local(view.env(), move |this| {
                if let Some(send) = callback.upgrade() {
                    send(this.env(), id, PointerBatch::Timer(timer.token))
                }
            })
        });
        if !view.post_delayed(task, timer.after_ms.into()) {
            return None;
        }
        Some(Self {
            action: task.global(),
            _owner: owner,
        })
    }
    pub fn cancel(self, view: &View) {
        view.remove_callbacks(self.action.get(view.env()));
    }
}
