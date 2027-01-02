//! Game controllers that are connected to an iPhone, an iPad or a Mac.
use objc2::{AnyThread, MainThreadMarker, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_core_haptics::{
    CHHapticEngine, CHHapticEvent, CHHapticEventParameter, CHHapticEventParameterIDHapticIntensity,
    CHHapticEventParameterIDHapticSharpness, CHHapticEventTypeHapticContinuous, CHHapticPattern,
    CHHapticPatternPlayer,
};
use objc2_foundation::NSArray;
use objc2_game_controller::{GCController, GCDevice, GCHapticsLocalityDefault};
use std::cell::RefCell;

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
struct Known {
    id: u32,
    controller: Retained<GCController>,
    shaker: Option<Shaker>,
}
struct Shaker {
    engine: Retained<CHHapticEngine>,
    /// Ends with its last owner, so it stays until the next one.
    player: Option<Retained<ProtocolObject<dyn CHHapticPatternPlayer>>>,
}
#[derive(Default)]
struct Pads {
    last: u32,
    known: Vec<Known>,
}
thread_local!(static PADS: RefCell<Pads> = RefCell::default());

/// Replace `out` with the controllers that are connected now. Finds none away
/// from the main thread.
pub fn read_pads(out: &mut Vec<Pad>) {
    out.clear();
    if MainThreadMarker::new().is_none() {
        return;
    }
    PADS.with_borrow_mut(|pads| {
        // SAFETY: this is the main thread, where the system changes the list
        // and the values of controllers.
        let now = unsafe { GCController::controllers() };
        pads.known
            .retain(|k| now.iter().any(|c| *c == *k.controller));
        for controller in now {
            if !pads.known.iter().any(|k| *k.controller == *controller) {
                pads.last += 1;
                pads.known.push(Known {
                    id: pads.last,
                    controller,
                    shaker: None,
                });
            }
        }
        for known in &pads.known {
            out.extend(read(known));
        }
    });
}
fn read(known: &Known) -> Option<Pad> {
    // SAFETY: only called from the main thread. Every element belongs to the
    // controller, which `known` keeps.
    unsafe {
        let pad = known.controller.extendedGamepad()?;
        let maybe = |button: Option<Retained<_>>| {
            button.map_or(
                0.,
                |b: Retained<objc2_game_controller::GCControllerButtonInput>| b.value(),
            )
        };
        let (cross, left, right) = (pad.dpad(), pad.leftThumbstick(), pad.rightThumbstick());
        Some(Pad {
            id: known.id,
            buttons: [
                pad.buttonA().value(),
                pad.buttonB().value(),
                pad.buttonY().value(),
                pad.buttonX().value(),
                pad.leftShoulder().value(),
                pad.rightShoulder().value(),
                pad.leftTrigger().value(),
                pad.rightTrigger().value(),
                maybe(pad.buttonOptions()),
                pad.buttonMenu().value(),
                maybe(pad.buttonHome()),
                maybe(pad.leftThumbstickButton()),
                maybe(pad.rightThumbstickButton()),
                cross.up().value(),
                cross.down().value(),
                cross.left().value(),
                cross.right().value(),
            ],
            sticks: [
                left.xAxis().value(),
                left.yAxis().value(),
                right.xAxis().value(),
                right.yAxis().value(),
            ],
        })
    }
}
pub fn pad_name(id: u32) -> Option<String> {
    PADS.with_borrow(|pads| {
        let known = pads.known.iter().find(|k| k.id == id)?;
        // SAFETY: a plain copy of the name, on the thread that found it.
        unsafe { known.controller.vendorName() }.map(|name| name.to_string())
    })
}
/// Shake the controller that was used last. For a Mac, where another library
/// reads the controllers and counts them in its own way.
pub fn shake_current(strong: f32, weak: f32, seconds: f64) {
    let mut all = Vec::new();
    read_pads(&mut all);
    // SAFETY: `read_pads` finds controllers on the main thread only, and
    // without one nothing is asked here.
    let current = (!all.is_empty())
        .then(|| unsafe { GCController::current() })
        .flatten();
    let id = PADS.with_borrow(|pads| {
        let known = pads
            .known
            .iter()
            .find(|k| current.as_ref().is_some_and(|c| **c == *k.controller));
        known.or(pads.known.first()).map(|k| k.id)
    });
    if let Some(id) = id {
        shake_pad(id, strong, weak, seconds);
    }
}
/// Shake a controller. `strong` and `weak` go from 0 to 1. Does nothing for
/// one that cannot.
pub fn shake_pad(id: u32, strong: f32, weak: f32, seconds: f64) {
    PADS.with_borrow_mut(|pads| {
        if let Some(known) = pads.known.iter_mut().find(|k| k.id == id)
            && shake(known, strong, weak, seconds).is_none()
        {
            // The engine ends when the app goes away. The next one is new.
            known.shaker = None;
        }
    });
}
fn shake(known: &mut Known, strong: f32, weak: f32, seconds: f64) -> Option<()> {
    // SAFETY: main thread, as `known` only exists there. All of the constants
    // are in the frameworks since iOS 14.
    unsafe {
        if known.shaker.is_none() {
            let haptics = known.controller.haptics()?;
            // The bindings have this method for phones only.
            let engine: Option<Retained<CHHapticEngine>> =
                msg_send![&*haptics, createEngineWithLocality: GCHapticsLocalityDefault];
            let engine = engine?;
            known.shaker = Some(Shaker {
                engine,
                player: None,
            });
        }
        let shaker = known.shaker.as_mut()?;
        shaker.engine.startAndReturnError().ok()?;
        let value = |id, value| {
            CHHapticEventParameter::initWithParameterID_value(
                CHHapticEventParameter::alloc(),
                id,
                value,
            )
        };
        // The heavy motor is a dull shake and the light one a sharp one.
        let power = strong.max(weak).clamp(0., 1.);
        let sharp = weak / (strong + weak).max(f32::EPSILON);
        let parameters = NSArray::from_retained_slice(&[
            value(CHHapticEventParameterIDHapticIntensity, power),
            value(CHHapticEventParameterIDHapticSharpness, sharp),
        ]);
        let event = CHHapticEvent::initWithEventType_parameters_relativeTime_duration(
            CHHapticEvent::alloc(),
            CHHapticEventTypeHapticContinuous,
            &parameters,
            0.,
            seconds,
        );
        let pattern = CHHapticPattern::initWithEvents_parameters_error(
            CHHapticPattern::alloc(),
            &NSArray::from_retained_slice(&[event]),
            &NSArray::new(),
        )
        .ok()?;
        let player = shaker.engine.createPlayerWithPattern_error(&pattern).ok()?;
        player.startAtTime_error(0.).ok()?;
        shaker.player = Some(player);
    }
    Some(())
}
