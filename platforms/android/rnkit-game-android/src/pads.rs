//! Game controllers and vibration of an Android phone, through the view of the
//! game. It needs no permission.
#[cfg(feature = "view")]
use rnkit_android_sdk::{
    Env,
    android::view::{KeyEvent, MotionEvent, View_OnGenericMotionListener, View_OnKeyListener},
};
use rnkit_android_sdk::{
    Global,
    android::view::{HapticFeedbackConstants as Haptic, InputDevice, View},
    java::lang::Runnable,
};
use std::sync::Mutex;

/// What the player holds down. From 0 to 1, in this order: south, east, north,
/// west, left and right shoulder, left and right trigger, select, start, home,
/// left and right stick, up, down, left, right. Sticks are left x and y, then
/// right x and y, from -1 to 1 with up and right above zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pad {
    pub id: u32,
    pub buttons: [f32; 17],
    pub sticks: [f32; 4],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tap {
    Select,
    Light,
    Medium,
    Heavy,
    Success,
    Warning,
    Failure,
}
/// Controllers belong to the phone, and not to one of its views.
struct State {
    pads: Vec<Pad>,
    /// Buttons that went down since the last read, by controller. A short tap
    /// can end before the game looks.
    taps: Vec<(u32, usize)>,
    /// Reads since the last look at what is still connected.
    reads: u32,
    /// The view that was attached last.
    view: Option<Global<View>>,
}
static STATE: Mutex<State> = Mutex::new(State {
    pads: Vec::new(),
    taps: Vec::new(),
    reads: 0,
    view: None,
});
fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}
#[cfg(feature = "view")]
impl State {
    fn pad(&mut self, device: i32) -> &mut Pad {
        let id = device as u32;
        let at = self.pads.iter().position(|pad| pad.id == id);
        let at = at.unwrap_or_else(|| {
            self.pads.push(Pad {
                id,
                buttons: [0.; 17],
                sticks: [0.; 4],
            });
            self.pads.len() - 1
        });
        &mut self.pads[at]
    }
}
#[cfg(feature = "view")]
fn button(key: i32) -> Option<usize> {
    Some(match key {
        KeyEvent::KEYCODE_BUTTON_A => 0,
        KeyEvent::KEYCODE_BUTTON_B => 1,
        KeyEvent::KEYCODE_BUTTON_Y => 2,
        KeyEvent::KEYCODE_BUTTON_X => 3,
        KeyEvent::KEYCODE_BUTTON_L1 => 4,
        KeyEvent::KEYCODE_BUTTON_R1 => 5,
        KeyEvent::KEYCODE_BUTTON_L2 => 6,
        KeyEvent::KEYCODE_BUTTON_R2 => 7,
        KeyEvent::KEYCODE_BUTTON_SELECT => 8,
        KeyEvent::KEYCODE_BUTTON_START => 9,
        KeyEvent::KEYCODE_BUTTON_MODE => 10,
        KeyEvent::KEYCODE_BUTTON_THUMBL => 11,
        KeyEvent::KEYCODE_BUTTON_THUMBR => 12,
        KeyEvent::KEYCODE_DPAD_UP => 13,
        KeyEvent::KEYCODE_DPAD_DOWN => 14,
        KeyEvent::KEYCODE_DPAD_LEFT => 15,
        KeyEvent::KEYCODE_DPAD_RIGHT => 16,
        _ => return None,
    })
}
#[cfg(feature = "view")]
fn from(source: i32, kind: i32) -> bool {
    source & kind == kind
}
/// Hear the controllers while `view` is on the screen. `changed` runs on the
#[cfg(feature = "view")]
/// thread of the screen.
pub(crate) fn watch(env: Env<'_>, view: &View, changed: impl Fn() + Clone + 'static) {
    view.set_focusable(true);
    view.set_focusable_in_touch_mode(true);
    view.set_default_focus_highlight_enabled(false);
    let heard = changed.clone();
    view.set_on_key_listener(View_OnKeyListener::from_fn_local(
        env,
        move |_, _, key, event| {
            let (Some(event), Some(at)) = (event, button(key)) else {
                return false;
            };
            let source = event.get_source();
            // The arrows of a keyboard are not a controller.
            if !from(source, InputDevice::SOURCE_GAMEPAD)
                && !from(source, InputDevice::SOURCE_JOYSTICK)
            {
                return false;
            }
            let down = event.get_action() == KeyEvent::ACTION_DOWN;
            let device = event.get_device_id();
            let mut state = state();
            state.pad(device).buttons[at] = f32::from(u8::from(down));
            if down && event.get_repeat_count() == 0 {
                state.taps.push((device as u32, at));
            }
            drop(state);
            heard();
            true
        },
    ));
    view.set_on_generic_motion_listener(View_OnGenericMotionListener::from_fn_local(
        env,
        move |_, _, event| {
            let Some(event) = event else { return false };
            if !from(event.get_source(), InputDevice::SOURCE_JOYSTICK)
                || event.get_action_masked() != MotionEvent::ACTION_MOVE
            {
                return false;
            }
            let axis = |axis| event.get_axis_value_int(axis);
            // Makers put a trigger on one of two axes.
            let left = axis(MotionEvent::AXIS_LTRIGGER).max(axis(MotionEvent::AXIS_BRAKE));
            let right = axis(MotionEvent::AXIS_RTRIGGER).max(axis(MotionEvent::AXIS_GAS));
            let (x, y) = (axis(MotionEvent::AXIS_HAT_X), axis(MotionEvent::AXIS_HAT_Y));
            let sticks = [
                axis(MotionEvent::AXIS_X),
                -axis(MotionEvent::AXIS_Y),
                axis(MotionEvent::AXIS_Z),
                -axis(MotionEvent::AXIS_RZ),
            ];
            {
                let mut state = state();
                let pad = state.pad(event.get_device_id());
                pad.sticks = sticks;
                pad.buttons[6..8].copy_from_slice(&[left, right]);
                let cross = [-y, y, -x, x].map(|v| f32::from(u8::from(v > 0.5)));
                pad.buttons[13..17].copy_from_slice(&cross);
            }
            changed();
            true
        },
    ));
}
#[cfg(feature = "view")]
/// The view is on the screen and can hear.
pub(crate) fn attach(view: &View) {
    view.request_focus();
    state().view = Some(Global::new(view));
}
#[cfg(feature = "view")]
/// Nothing stays held down in a game that cannot hear the release.
pub(crate) fn detach(env: Env<'_>, view: &View) {
    let mut state = state();
    for pad in &mut state.pads {
        (pad.buttons, pad.sticks) = ([0.; 17], [0.; 4]);
    }
    state.taps.clear();
    if state
        .view
        .as_ref()
        .is_some_and(|v| v.get(env).is_same(view))
    {
        state.view = None;
    }
}
/// Replace `out` with the controllers that were used and are still connected.
pub fn read_pads(out: &mut Vec<Pad>) {
    out.clear();
    let mut state = state();
    state.reads += 1;
    if state.reads >= 120 && !state.pads.is_empty() {
        state.reads = 0;
        rnkit_android_sdk::attach(|env| {
            state
                .pads
                .retain(|pad| InputDevice::get_device(env, pad.id as i32).is_some());
        });
    }
    out.extend_from_slice(&state.pads);
    for (id, at) in state.taps.drain(..) {
        if let Some(pad) = out.iter_mut().find(|pad| pad.id == id) {
            pad.buttons[at] = 1.;
        }
    }
}
pub fn pad_name(id: u32) -> Option<String> {
    rnkit_android_sdk::attach(|env| {
        let device = InputDevice::get_device(env, id as i32)?;
        device.get_name().map(|name| name.to_string())
    })
}
/// Shake a controller. `strong` and `weak` go from 0 to 1. Does nothing for one
/// that cannot.
pub fn shake_pad(id: u32, strong: f32, weak: f32, seconds: f64) {
    use rnkit_android_sdk::android::os::VibrationEffect;
    rnkit_android_sdk::attach(|env| {
        let device = InputDevice::get_device(env, id as i32)?;
        // Newer systems can move each motor by itself. This one moves them
        // together, and is there since the first Android that runs a game.
        #[allow(deprecated)]
        let motor = device.get_vibrator()?;
        if !motor.has_vibrator() {
            return None;
        }
        let power = (strong.max(weak).clamp(0., 1.) * 255.).round() as i32;
        let millis = (seconds * 1000.).round() as i64;
        if power == 0 || millis <= 0 {
            motor.cancel();
        } else if let Some(effect) = VibrationEffect::create_one_shot(env, millis, power) {
            motor.vibrate_vibration_effect(effect);
        }
        Some(())
    });
}
/// Play a tap. The phone stays still if its owner turned this off.
pub fn feel(tap: Tap) {
    let state = state();
    let Some(view) = &state.view else { return };
    rnkit_android_sdk::attach(|env| {
        let new = rnkit_android_sdk::android::os::Build_VERSION::sdk_int(env) >= 30;
        let effect = match tap {
            Tap::Select => Haptic::CLOCK_TICK,
            Tap::Light => Haptic::KEYBOARD_TAP,
            Tap::Medium => Haptic::CONTEXT_CLICK,
            Tap::Success if new => Haptic::CONFIRM,
            Tap::Warning | Tap::Failure if new => Haptic::REJECT,
            _ => Haptic::LONG_PRESS,
        };
        let view = view.get(env);
        // The game runs on a thread of its own.
        let target = Global::new(view);
        view.post(Runnable::from_fn(env, move |this| {
            target.get(this.env()).perform_haptic_feedback_int(effect);
        }));
    });
}
