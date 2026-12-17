use crate::{
    Gesture, GestureEvent, GestureInput, GesturePhase as Phase, GestureSignal as Signal,
    PointerEvent, PointerKind, Recognition,
};

type Pair = (f32, f32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Any,
    Horizontal,
    Vertical,
    Left,
    Right,
    Up,
    Down,
}
impl Direction {
    fn accepts(self, (x, y): Pair) -> bool {
        match self {
            Self::Any => true,
            Self::Horizontal => x.abs() >= y.abs(),
            Self::Vertical => y.abs() >= x.abs(),
            Self::Left => -x > y.abs(),
            Self::Right => x > y.abs(),
            Self::Up => -y > x.abs(),
            Self::Down => y > x.abs(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Tap,
    Double,
    Hold,
    Drag,
    Pinch,
    Rotation,
    Swipe,
}
struct Geometry {
    center: Pair,
    count: usize,
    span: Pair,
}
impl Geometry {
    fn read(points: impl Iterator<Item = PointerEvent>) -> Self {
        let mut count = 0;
        let mut center = (0., 0.);
        let mut span = (0., 0.);
        for point in points {
            count += 1;
            if count == 1 {
                span = (point.x, point.y)
            } else if count == 2 {
                span = (point.x - span.0, point.y - span.1)
            }
            center.0 += point.x;
            center.1 += point.y;
        }
        if count > 0 {
            center.0 /= count as f32;
            center.1 /= count as f32;
        }
        if count < 2 {
            span = (0., 0.)
        }
        Self {
            center,
            count,
            span,
        }
    }
}

struct Tracking {
    last: Geometry,
    event: GestureEvent,
    start: f64,
    live: bool,
}
impl Tracking {
    fn update(&mut self, next: Geometry, now: f64) {
        let e = &mut self.event;
        let dt = ((now - e.timestamp_ms) / 1000.) as f32;
        if self.last.count == next.count {
            let dx = next.center.0 - self.last.center.0;
            let dy = next.center.1 - self.last.center.1;
            e.translation.0 += dx;
            e.translation.1 += dy;
            if dt > 0. && (dx != 0. || dy != 0. || dt > 0.080) {
                e.velocity = (dx / dt, dy / dt);
            }
            if next.count >= 2 {
                let (x, y) = self.last.span;
                let (a, b) = next.span;
                let l = x.hypot(y);
                let r = a.hypot(b);
                // A coincident pair has no stable angle. Rebase when separated.
                if l >= 0.5 && r >= 0.5 {
                    e.scale = (e.scale * (r / l)).clamp(0.0001, 10000.);
                    e.rotation += (x * b - y * a).atan2(x * a + y * b);
                }
            }
        } else {
            e.velocity = (0., 0.);
        }
        self.last = next;
        e.timestamp_ms = now;
        e.center = self.last.center;
        e.fingers = self.last.count;
    }
    fn emit(&mut self, phase: Phase) -> Recognition {
        self.event.phase = phase;
        if phase == Phase::Start {
            self.live = true
        }
        Recognition::Emit(self.event)
    }
}

type Callback = Box<dyn FnMut(GestureEvent)>;
#[derive(Default)]
struct Callbacks {
    all: Option<Callback>,
    start: Option<Callback>,
    change: Option<Callback>,
    end: Option<Callback>,
    cancel: Option<Callback>,
}

#[must_use]
pub struct Recognizer {
    kind: Kind,
    device: Option<PointerKind>,
    fingers: usize,
    direction: Direction,
    distance: f32,
    interval_ms: f64,
    tracking: Option<Tracking>,
    first: Option<(f64, Pair, PointerKind)>,
    actions: Callbacks,
}
impl Recognizer {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            device: None,
            fingers: if matches!(kind, Kind::Pinch | Kind::Rotation) {
                2
            } else {
                1
            },
            direction: Direction::Any,
            distance: match kind {
                Kind::Swipe => 36.,
                Kind::Drag => 4.,
                Kind::Pinch => 0.01,
                Kind::Rotation => 0.02,
                _ => 10.,
            },
            interval_ms: if kind == Kind::Hold { 500. } else { 300. },
            tracking: None,
            first: None,
            actions: Callbacks::default(),
        }
    }
    /// Only this input device participates. Other contacts remain available to
    /// simultaneous recognizers on the same view.
    pub fn input(mut self, kind: PointerKind) -> Self {
        self.device = Some(kind);
        self
    }
    pub fn fingers(mut self, n: usize) -> Self {
        self.fingers = n.max(if matches!(self.kind, Kind::Pinch | Kind::Rotation) {
            2
        } else {
            1
        });
        self
    }
    pub fn direction(mut self, d: Direction) -> Self {
        self.direction = d;
        self
    }
    pub fn minimum_distance(mut self, d: f32) -> Self {
        assert!(
            d.is_finite() && d >= 0.,
            "expected a nonnegative gesture distance"
        );
        self.distance = d;
        self
    }
    pub fn duration_ms(mut self, ms: u32) -> Self {
        self.interval_ms = ms.max(1) as f64;
        self
    }
    pub fn on_event(mut self, f: impl FnMut(GestureEvent) + 'static) -> Self {
        self.actions.all = Some(Box::new(f));
        self
    }
    pub fn on_start(mut self, f: impl FnMut(GestureEvent) + 'static) -> Self {
        self.actions.start = Some(Box::new(f));
        self
    }
    /// Includes the displacement that crossed the threshold.
    pub fn on_change(mut self, f: impl FnMut(GestureEvent) + 'static) -> Self {
        self.actions.change = Some(Box::new(f));
        self
    }
    pub fn on_end(mut self, f: impl FnMut(GestureEvent) + 'static) -> Self {
        self.actions.end = Some(Box::new(f));
        self
    }
    pub fn on_cancel(mut self, f: impl FnMut(GestureEvent) + 'static) -> Self {
        self.actions.cancel = Some(Box::new(f));
        self
    }
    fn timed(&self) -> Option<f64> {
        if let Some(t) = &self.tracking {
            // A tap or swipe is decided on release. A first touch needs
            // no native timer unless a hold or a pending tap depends on it.
            if !t.live && (self.kind == Kind::Hold || self.first.is_some()) {
                return Some(t.start + self.interval_ms);
            }
        } else if let Some((first, _, _)) = self.first {
            return Some(first + self.interval_ms);
        }
        None
    }
}

impl Gesture for Recognizer {
    fn captures_motion(&self) -> bool {
        matches!(
            self.kind,
            Kind::Drag | Kind::Pinch | Kind::Rotation | Kind::Swipe
        )
    }
    fn reset(&mut self) {
        self.tracking = None;
        self.first = None;
    }
    fn deadline(&self) -> Option<f64> {
        self.timed()
    }
    fn deliver(&mut self, e: GestureEvent) {
        let actions = &mut self.actions;
        if let Some(f) = &mut actions.all {
            f(e)
        }
        if e.phase == Phase::Start
            && let Some(f) = &mut actions.start
        {
            f(e)
        }
        if let Some(f) = match e.phase {
            Phase::Start | Phase::Change => &mut actions.change,
            Phase::End => &mut actions.end,
            Phase::Cancel => &mut actions.cancel,
        } {
            f(e)
        }
    }
    fn observe(&mut self, input: GestureInput<'_>) -> Recognition {
        let now = input.timestamp_ms;
        if input.signal == Signal::Timer {
            if self.kind == Kind::Hold
                && let Some(t) = &mut self.tracking
            {
                t.event.timestamp_ms = now;
                return t.emit(Phase::Start);
            }
            return Recognition::Reject;
        }
        let device = self.device;
        let accepts = |e: &PointerEvent| device.is_none_or(|d| e.kind == d);
        let Some(change) = input.changed.iter().find(|e| accepts(e)).copied() else {
            return Recognition::Possible;
        };
        if input.signal == Signal::Cancel {
            return Recognition::Reject;
        }
        let contacts = || input.contacts.iter().copied().filter(accepts);
        let next = Geometry::read(contacts());
        let starting = matches!(input.signal, Signal::Down | Signal::Handoff);
        let ending = input.signal == Signal::Up;
        if matches!(self.kind, Kind::Tap | Kind::Double | Kind::Hold) && next.count > self.fingers {
            return Recognition::Reject;
        }
        if self.tracking.is_none() {
            if !starting || next.count < self.fingers {
                return Recognition::Possible;
            }
            if let Some((_, (x, y), kind)) = self.first
                && (change.kind != kind
                    || (next.center.0 - x).hypot(next.center.1 - y) > self.distance * 2.5)
            {
                return Recognition::Reject;
            }
            let mut event = GestureEvent::new(Phase::Start, change);
            event.center = next.center;
            event.timestamp_ms = now;
            event.fingers = next.count;
            let mut track = Tracking {
                last: next,
                start: now,
                live: false,
                event,
            };
            let result = if self.kind == Kind::Drag && self.distance == 0. {
                track.emit(Phase::Start)
            } else {
                Recognition::Possible
            };
            self.tracking = Some(track);
            return result;
        }
        let t = self.tracking.as_mut().unwrap();
        if matches!(self.kind, Kind::Tap | Kind::Double | Kind::Swipe)
            && now - t.start >= self.interval_ms
        {
            return Recognition::Reject;
        }
        let previous = t.event;
        t.update(next, now);
        let (x, y) = t.event.translation;
        let distance = x.hypot(y);
        if !t.live
            && matches!(self.kind, Kind::Tap | Kind::Double | Kind::Hold)
            && distance > self.distance
        {
            return Recognition::Reject;
        }
        if ending {
            let remaining =
                Geometry::read(contacts().filter(|p| p.id != change.id || p.kind != change.kind));
            if remaining.count < self.fingers {
                if t.live {
                    return t.emit(Phase::End);
                }
                return match self.kind {
                    Kind::Double if self.first.is_none() => {
                        self.first = Some((now, t.event.center, t.event.source));
                        self.tracking = None;
                        Recognition::Possible
                    }
                    Kind::Tap | Kind::Double => t.emit(Phase::End),
                    Kind::Swipe if distance >= self.distance && self.direction.accepts((x, y)) => {
                        t.emit(Phase::End)
                    }
                    _ => Recognition::Reject,
                };
            }
            t.update(remaining, now);
            return Recognition::Possible;
        }
        if starting {
            return Recognition::Possible;
        }
        let changed = match self.kind {
            Kind::Pinch => previous.scale != t.event.scale,
            Kind::Rotation => previous.rotation != t.event.rotation,
            Kind::Drag => previous.translation != t.event.translation,
            _ => false,
        };
        if changed {
            if t.live {
                return t.emit(Phase::Change);
            }
            let n = match self.kind {
                Kind::Pinch => (t.event.scale - 1.).abs(),
                Kind::Rotation => t.event.rotation.abs(),
                _ => distance,
            };
            if n >= self.distance {
                if self.kind == Kind::Drag && !self.direction.accepts((x, y)) {
                    return Recognition::Reject;
                }
                return t.emit(Phase::Start);
            }
        }
        Recognition::Possible
    }
}

pub fn tap() -> Recognizer {
    Recognizer::new(Kind::Tap)
}
pub fn double_tap() -> Recognizer {
    Recognizer::new(Kind::Double)
}
pub fn long_press() -> Recognizer {
    Recognizer::new(Kind::Hold)
}
pub fn drag() -> Recognizer {
    Recognizer::new(Kind::Drag)
}
pub fn pinch() -> Recognizer {
    Recognizer::new(Kind::Pinch)
}
pub fn rotation() -> Recognizer {
    Recognizer::new(Kind::Rotation)
}
pub fn swipe() -> Recognizer {
    Recognizer::new(Kind::Swipe)
}
