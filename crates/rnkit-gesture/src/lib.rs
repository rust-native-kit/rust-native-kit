//! Logical device-independent pointer samples and contact lifetime.
//! Each native delivery can contain historical samples. The runtime flushes
//! changes after the whole batch so coalescing does not lose stroke detail.

mod arena;
mod recognizers;
pub use arena::*;
pub use recognizers::*;

/// Run every successful recognizer at the same time.
#[macro_export]
macro_rules! together {
    ($($item:expr),+ $(,)?) => {
        $crate::GestureSet::group($crate::Rule::Together, ::std::vec![$($crate::IntoGesture::into_gesture($item)),+])
    };
}

/// The first recognizer to succeed wins.
#[macro_export]
macro_rules! race {
    ($($item:expr),+ $(,)?) => {
        $crate::GestureSet::group($crate::Rule::Race, ::std::vec![$($crate::IntoGesture::into_gesture($item)),+])
    };
}

/// Hand off to the next recognizer only after the current one succeeds.
#[macro_export]
macro_rules! sequence {
    ($($item:expr),+ $(,)?) => {
        $crate::GestureSet::group($crate::Rule::Sequence, ::std::vec![$($crate::IntoGesture::into_gesture($item)),+])
    };
}

/// Wait for an earlier alternative to fail before committing a later one.
#[macro_export]
macro_rules! prefer {
    ($($item:expr),+ $(,)?) => {
        $crate::GestureSet::group($crate::Rule::Prefer, ::std::vec![$($crate::IntoGesture::into_gesture($item)),+])
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum PointerKind {
    Unknown,
    Touch,
    Pen,
    Mouse,
    Eraser,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum PointerPhase {
    Down,
    Move,
    Up,
    Cancel,
    Hover,
}

/// Coordinates are local to the view and can leave its bounds during capture.
/// Time is monotonic within a device stream, in milliseconds. Do not compare
/// timestamps between devices. Pressure is normalized to 0..=1 when reported.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct PointerEvent {
    pub id: u64,
    pub phase: PointerPhase,
    pub kind: PointerKind,
    pub x: f32,
    pub y: f32,
    pub timestamp_ms: f64,
    pub pressure: Option<f32>,
    /// Inclination in degrees from the surface normal, in the two local axes.
    pub tilt: Option<[f32; 2]>,
    /// Primary (1), secondary (2), auxiliary (4) and device-specific buttons.
    pub buttons: u32,
}

impl PointerEvent {
    pub const fn new(
        id: u64,
        kind: PointerKind,
        phase: PointerPhase,
        x: f32,
        y: f32,
        timestamp_ms: f64,
    ) -> Self {
        Self {
            id,
            phase,
            kind,
            x,
            y,
            timestamp_ms,
            pressure: None,
            tilt: None,
            buttons: 0,
        }
    }

    pub fn with_pressure(mut self, pressure: f32) -> Self {
        self.pressure = pressure.is_finite().then(|| pressure.clamp(0., 1.));
        self
    }

    pub fn with_tilt(mut self, x: f32, y: f32) -> Self {
        self.tilt =
            (x.is_finite() && y.is_finite()).then(|| [x.clamp(-90., 90.), y.clamp(-90., 90.)]);
        self
    }

    pub const fn with_buttons(mut self, mask: u32) -> Self {
        self.buttons = mask;
        self
    }
    fn is_finite(&self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.timestamp_ms.is_finite()
    }
}

/// Inline the common case of a single pointer without a heap allocation.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum PointerBatch {
    One(PointerEvent),
    Many(Vec<PointerEvent>),
    #[doc(hidden)]
    Timer(u64),
}
impl From<PointerEvent> for PointerBatch {
    fn from(event: PointerEvent) -> Self {
        Self::One(event)
    }
}
impl From<Vec<PointerEvent>> for PointerBatch {
    fn from(events: Vec<PointerEvent>) -> Self {
        Self::Many(events)
    }
}
impl AsRef<[PointerEvent]> for PointerBatch {
    fn as_ref(&self) -> &[PointerEvent] {
        match self {
            Self::One(event) => std::slice::from_ref(event),
            Self::Many(events) => events,
            Self::Timer(_) => &[],
        }
    }
}

pub type OnSamples = Box<dyn FnMut(&[PointerEvent])>;
pub type OnPoint = Box<dyn FnMut(PointerEvent)>;

#[doc(hidden)]
#[derive(Default)]
pub struct Shortcuts {
    pub tap: Option<GestureSet>,
    pub double: Option<GestureSet>,
    pub hold: Option<GestureSet>,
    pub drag: Option<GestureSet>,
}
impl Shortcuts {
    fn finish(self) -> GestureSet {
        let mut items = Vec::new();
        items.extend(self.drag);
        items.extend(self.hold);
        match (self.double, self.tap) {
            (Some(d), Some(t)) => items.push(prefer! {d,t}),
            (d, t) => items.extend(d.or(t)),
        }
        if items.len() == 1 {
            items.pop().unwrap()
        } else {
            GestureSet::group(Rule::Race, items)
        }
    }
}

/// A platform subscribes once on each participating view.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct PointerTarget {
    pub capture: bool,
}

#[derive(Default)]
#[doc(hidden)]
pub struct Subscriptions {
    pub native_source: bool,
    pub raw: Vec<OnSamples>,
    pub each: Vec<OnPoint>,
    pub shortcuts: Option<Box<Shortcuts>>,
    pub recognizers: Vec<GestureSet>,
}
impl Subscriptions {
    pub fn shortcuts(&mut self) -> &mut Shortcuts {
        self.shortcuts.get_or_insert_with(Box::default)
    }
    pub fn target(&self) -> Option<PointerTarget> {
        (!self.native_source).then(|| PointerTarget {
            capture: self.shortcuts.as_ref().is_some_and(|s| s.drag.is_some())
                || self.recognizers.iter().any(GestureSet::captures_motion),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct GestureTimer {
    pub token: u64,
    pub after_ms: u32,
}

/// Installed only when a view subscribes. Ignore move/up events from a
/// detached view and synthesize cancellation before the native host changes.
pub struct PointerListener {
    active: Vec<PointerEvent>,
    raw: Vec<OnSamples>,
    each: Vec<OnPoint>,
    arena: Option<Box<Arena>>,
    serial: u64,
    armed: Option<f64>,
}
impl PointerListener {
    pub fn new(deliver: impl FnMut(&[PointerEvent]) + 'static) -> Self {
        Self::from_callback(Box::new(deliver))
    }
    pub fn from_callback(deliver: OnSamples) -> Self {
        Self::subscribed(Subscriptions {
            raw: vec![deliver],
            ..Default::default()
        })
    }
    pub fn subscribed(mut input: Subscriptions) -> Self {
        if let Some(shortcuts) = input.shortcuts.take() {
            input.recognizers.push(shortcuts.finish());
        }
        let root = match input.recognizers.len() {
            0 => None,
            1 => input.recognizers.pop(),
            _ => Some(GestureSet::group(Rule::Together, input.recognizers)),
        };
        Self {
            active: Vec::new(),
            raw: input.raw,
            each: input.each,
            arena: root.map(|g| Box::new(Arena::new(g))),
            serial: 0,
            armed: None,
        }
    }
    /// Arm only a changed deadline. Previously posted ticks are cheap no-ops
    /// after another gesture, cancellation, replacement or window dismissal.
    pub fn next_timer(&mut self) -> Option<GestureTimer> {
        let arena = self.arena.as_ref()?;
        let due = arena.deadline();
        if self.armed == due {
            return None;
        }
        self.serial = self.serial.wrapping_add(1);
        self.armed = due;
        let after_ms = (due? - arena.now()).ceil().clamp(1., u32::MAX as f64) as u32;
        Some(GestureTimer {
            token: self.serial,
            after_ms,
        })
    }
    fn accept(&mut self, event: &mut PointerEvent) -> bool {
        let id = self
            .active
            .iter()
            .position(|e| e.id == event.id && e.kind == event.kind);
        if !event.is_finite() {
            if let Some(i) = id
                && matches!(event.phase, PointerPhase::Up | PointerPhase::Cancel)
            {
                *event = self.active.swap_remove(i);
                event.phase = PointerPhase::Cancel;
                event.buttons = 0;
                return true;
            }
            return false;
        }
        match (event.phase, id) {
            (PointerPhase::Hover, None) => (),
            (PointerPhase::Down, None) => self.active.push(*event),
            (PointerPhase::Move, Some(i)) => {
                if event.timestamp_ms < self.active[i].timestamp_ms {
                    return false;
                }
                self.active[i] = *event;
            }
            (PointerPhase::Up | PointerPhase::Cancel, Some(i)) => {
                if event.phase == PointerPhase::Up
                    && event.timestamp_ms < self.active[i].timestamp_ms
                {
                    return false;
                }
                self.active.swap_remove(i);
            }
            _ => return false,
        }
        true
    }
    pub fn receive(&mut self, mut samples: PointerBatch) -> bool {
        match &mut samples {
            PointerBatch::Timer(token) => {
                if *token != self.serial {
                    return false;
                }
                let Some(when) = self.armed.take() else {
                    return false;
                };
                self.arena
                    .as_mut()
                    .expect("timer without recognizers")
                    .advance(when);
                return true;
            }
            PointerBatch::One(event) => {
                if !self.accept(event) {
                    return false;
                }
            }
            PointerBatch::Many(list) => {
                list.retain_mut(|e| self.accept(e));
                if list.is_empty() {
                    return false;
                }
            }
        }
        let mut points = |group: &[PointerEvent]| {
            for callback in &mut self.each {
                for &point in group {
                    callback(point)
                }
            }
        };
        if let Some(arena) = &mut self.arena {
            arena.feed_with(samples.as_ref(), points)
        } else {
            points(samples.as_ref())
        }
        for deliver in &mut self.raw {
            deliver(samples.as_ref())
        }
        true
    }
    pub fn cancel(&mut self) {
        self.armed = None;
        if let Some(arena) = &mut self.arena {
            arena.cancel()
        }
        if self.active.is_empty() {
            return;
        }
        for e in &mut self.active {
            e.phase = PointerPhase::Cancel;
            e.buttons = 0;
        }
        for point in &mut self.each {
            for &event in &self.active {
                point(event)
            }
        }
        for deliver in &mut self.raw {
            deliver(&self.active)
        }
        self.active.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::{PointerEvent as Event, PointerKind as Kind, PointerPhase as Phase, *};
    use std::{cell::RefCell, rc::Rc};

    fn event(id: u64, phase: Phase, time: f64) -> Event {
        Event::new(id, Kind::Pen, phase, 1., 2., time)
    }

    #[test]
    fn pressure_and_tilt_are_optional_and_bounded() {
        let point = event(1, Phase::Down, 2.)
            .with_pressure(2.)
            .with_tilt(140., -4.);
        assert_eq!(point.pressure, Some(1.));
        assert_eq!(point.tilt, Some([90., -4.]));
        assert_eq!(point.with_pressure(f32::NAN).pressure, None);
        assert_eq!(point.with_tilt(f32::INFINITY, 2.).tilt, None);
    }

    #[test]
    fn historical_samples_stay_ordered_and_contacts_cancel_once() {
        let delivered = Rc::new(RefCell::new(Vec::new()));
        let sink = delivered.clone();
        let mut listener =
            PointerListener::new(move |samples| sink.borrow_mut().push(samples.to_vec()));
        assert!(!listener.receive(event(3, Phase::Move, 1.).into()));
        assert!(
            listener.receive(
                vec![
                    event(1, Phase::Down, 1.),
                    event(1, Phase::Down, 1.),
                    event(1, Phase::Move, 2.),
                    event(2, Phase::Down, 2.),
                    event(1, Phase::Move, 1.),
                    event(1, Phase::Up, 3.),
                    event(1, Phase::Move, 4.)
                ]
                .into()
            )
        );
        listener.cancel();
        listener.cancel();
        assert!(!listener.receive(event(2, Phase::Up, 4.).into()));
        let values = delivered.borrow();
        assert_eq!(values.len(), 2);
        assert_eq!(values[0].len(), 4);
        assert_eq!(values[1], vec![event(2, Phase::Cancel, 2.)]);
    }

    #[test]
    fn invalid_terminal_coordinates_cancel_and_recycle_the_id() {
        let mut listener = PointerListener::new(|events| assert!(events[0].is_finite()));
        let start = event(1, Phase::Down, 3.);
        assert!(listener.receive(start.into()));
        let mut up = event(1, Phase::Up, 4.);
        up.x = f32::NAN;
        assert!(listener.receive(up.into()));
        assert!(listener.receive(start.into()));
    }
}
