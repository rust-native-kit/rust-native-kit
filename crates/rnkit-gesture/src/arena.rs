//! Recognition and application callbacks are separate. In particular a lower
//! priority tap may finish before a double tap has had a chance to fail.
use crate::{PointerEvent, PointerKind, PointerPhase};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GesturePhase {
    Start,
    Change,
    End,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct GestureEvent {
    pub phase: GesturePhase,
    pub source: PointerKind,
    pub timestamp_ms: f64,
    pub fingers: usize,
    /// Local centroid. Adding a contact can change this, not the translation.
    pub center: (f32, f32),
    /// Cumulative change from the first qualifying set of contacts.
    pub translation: (f32, f32),
    /// Logical units per second.
    pub velocity: (f32, f32),
    pub scale: f32,
    /// Cumulative angle in radians, clockwise in screen coordinates.
    pub rotation: f32,
}

impl GestureEvent {
    pub fn new(phase: GesturePhase, pointer: PointerEvent) -> Self {
        Self {
            phase,
            source: pointer.kind,
            timestamp_ms: pointer.timestamp_ms,
            fingers: 1,
            center: (pointer.x, pointer.y),
            translation: (0., 0.),
            velocity: (0., 0.),
            scale: 1.,
            rotation: 0.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GestureSignal {
    Down,
    Move,
    Up,
    Cancel,
    /// A deadline elapsed without another pointer event.
    Timer,
    /// The previous step of a sequence handed off its active contacts.
    Handoff,
}

/// Valid until the recognizer returns. A contact is included through Up or
/// Cancel. Simultaneous moves with the same timestamp form a single sample.
#[derive(Clone, Copy, Debug)]
pub struct GestureInput<'a> {
    pub signal: GestureSignal,
    pub timestamp_ms: f64,
    pub contacts: &'a [PointerEvent],
    pub changed: &'a [PointerEvent],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Recognition {
    /// Continue observing without taking the input.
    Possible,
    /// Give up for this stream, leaving an alternative free to proceed.
    Reject,
    /// The group decides if and when to deliver this event.
    Emit(GestureEvent),
}

/// Custom recognizers examine input in `observe`. Perform application effects
/// only in `deliver` so a losing candidate cannot execute a pending action.
pub trait Gesture: 'static {
    fn observe(&mut self, input: GestureInput<'_>) -> Recognition;
    fn deliver(&mut self, event: GestureEvent);
    fn deadline(&self) -> Option<f64> {
        None
    }
    fn reset(&mut self);
    /// Whether native scrolling should yield while this surface is tracking.
    fn captures_motion(&self) -> bool {
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[doc(hidden)]
pub enum Rule {
    Together,
    Race,
    Prefer,
    Sequence,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Status {
    Waiting,
    Live,
    Done,
    Lost,
}
impl Status {
    fn settled(self) -> bool {
        matches!(self, Self::Done | Self::Lost)
    }
    fn recognized(self) -> bool {
        matches!(self, Self::Live | Self::Done)
    }
}

struct Candidate {
    recognizer: Box<dyn Gesture>,
    pending: Vec<GestureEvent>,
    delivered: Option<GestureEvent>,
}
struct Group {
    rule: Rule,
    items: Vec<GestureSet>,
    selected: Option<usize>,
    until: Option<f64>,
}
enum Node {
    Leaf(Candidate),
    Group(Group),
}

#[must_use]
pub struct GestureSet {
    node: Node,
    status: Status,
}
pub trait IntoGesture {
    fn into_gesture(self) -> GestureSet;
}
impl<G: Gesture> IntoGesture for G {
    fn into_gesture(self) -> GestureSet {
        GestureSet {
            node: Node::Leaf(Candidate {
                recognizer: Box::new(self),
                pending: Vec::new(),
                delivered: None,
            }),
            status: Status::Waiting,
        }
    }
}
impl IntoGesture for GestureSet {
    fn into_gesture(self) -> GestureSet {
        self
    }
}
impl GestureSet {
    pub fn captures_motion(&self) -> bool {
        match &self.node {
            Node::Leaf(leaf) => leaf.recognizer.captures_motion(),
            Node::Group(group) => group.items.iter().any(Self::captures_motion),
        }
    }
    #[doc(hidden)]
    pub fn group(rule: Rule, items: Vec<Self>) -> Self {
        assert!(!items.is_empty(), "empty gesture composition");
        Self {
            node: Node::Group(Group {
                rule,
                items,
                selected: None,
                until: None,
            }),
            status: Status::Waiting,
        }
    }

    fn reset(&mut self) {
        self.status = Status::Waiting;
        match &mut self.node {
            Node::Leaf(leaf) => {
                leaf.pending.clear();
                leaf.delivered = None;
                leaf.recognizer.reset();
            }
            Node::Group(group) => {
                group.selected = None;
                group.until = None;
                for item in &mut group.items {
                    item.reset()
                }
            }
        }
    }

    fn discard(&mut self) {
        if self.status == Status::Lost {
            return;
        }
        match &mut self.node {
            Node::Leaf(leaf) => {
                leaf.pending.clear();
                if let Some(mut event) = leaf.delivered.take() {
                    event.phase = GesturePhase::Cancel;
                    leaf.recognizer.deliver(event);
                }
            }
            Node::Group(group) => {
                for item in &mut group.items {
                    item.discard()
                }
            }
        }
        self.status = Status::Lost;
    }
    fn deadline(&self) -> Option<f64> {
        if self.status.settled() {
            return None;
        }
        match &self.node {
            Node::Leaf(leaf) => leaf.recognizer.deadline().filter(|t| t.is_finite()),
            Node::Group(group) => group
                .items
                .iter()
                .filter_map(Self::deadline)
                .chain(group.until)
                .min_by(f64::total_cmp),
        }
    }

    fn commit(&mut self) {
        if !self.status.recognized() {
            return;
        }
        match &mut self.node {
            Node::Leaf(leaf) => {
                for event in leaf.pending.drain(..) {
                    leaf.delivered =
                        matches!(event.phase, GesturePhase::Start | GesturePhase::Change)
                            .then_some(event);
                    leaf.recognizer.deliver(event);
                }
            }
            Node::Group(group) => {
                if let Some(winner) = group.selected
                    && matches!(group.rule, Rule::Race | Rule::Prefer)
                {
                    group.items[winner].commit();
                } else {
                    for item in &mut group.items {
                        item.commit()
                    }
                }
            }
        }
    }

    fn observe(&mut self, frame: GestureInput<'_>) {
        if self.status.settled() {
            return;
        }
        match &mut self.node {
            Node::Leaf(leaf) => {
                if frame.signal == GestureSignal::Timer
                    && !leaf
                        .recognizer
                        .deadline()
                        .is_some_and(|d| d <= frame.timestamp_ms)
                {
                    return;
                }
                match leaf.recognizer.observe(frame) {
                    Recognition::Possible => (),
                    Recognition::Reject => self.discard(),
                    Recognition::Emit(event) => {
                        if event.phase == GesturePhase::Cancel {
                            if leaf.delivered.is_some() {
                                leaf.delivered = Some(event)
                            }
                            self.discard();
                        } else {
                            self.status = if event.phase == GesturePhase::End {
                                Status::Done
                            } else {
                                Status::Live
                            };
                            leaf.pending.push(event);
                        }
                    }
                }
            }
            Node::Group(g) => {
                let result = g.observe(frame);
                if result == Status::Lost {
                    self.discard()
                } else {
                    self.status = result
                }
            }
        }
    }
}

impl Group {
    fn observe(&mut self, frame: GestureInput<'_>) -> Status {
        match self.rule {
            Rule::Together => {
                let mut live = false;
                let mut waiting = false;
                let mut done = false;
                for item in &mut self.items {
                    if frame.signal == GestureSignal::Down && item.status.settled() {
                        item.reset()
                    }
                    item.observe(frame);
                    match item.status {
                        Status::Waiting => waiting = true,
                        Status::Live => live = true,
                        Status::Done => done = true,
                        Status::Lost => (),
                    }
                }
                match (live, done, waiting) {
                    (true, _, _) | (false, true, true) => Status::Live,
                    (false, true, false) => Status::Done,
                    (false, false, true) => Status::Waiting,
                    _ => Status::Lost,
                }
            }
            Rule::Prefer | Rule::Race => {
                if let Some(i) = self.selected {
                    self.items[i].observe(frame);
                    return self.items[i].status;
                }
                if frame.signal == GestureSignal::Cancel {
                    return Status::Lost;
                }
                let mut waiting = false;
                let mut won = None;
                for (i, item) in self.items.iter_mut().enumerate() {
                    item.observe(frame);
                    if item.status == Status::Waiting {
                        waiting = true
                    }
                    if item.status.recognized() && (!waiting || self.rule == Rule::Race) {
                        won = Some(i);
                        break;
                    }
                }
                if let Some(winner) = won {
                    self.selected = Some(winner);
                    for (i, item) in self.items.iter_mut().enumerate() {
                        if i != winner {
                            item.discard()
                        }
                    }
                    return self.items[winner].status;
                }
                if waiting {
                    Status::Waiting
                } else {
                    Status::Lost
                }
            }
            Rule::Sequence => {
                let i = self.selected.unwrap_or(0);
                if self.until.is_some_and(|t| frame.timestamp_ms >= t) {
                    return Status::Lost;
                }
                if frame.signal == GestureSignal::Down {
                    self.until = None
                }
                if frame.signal == GestureSignal::Cancel {
                    return Status::Lost;
                }
                // A held prerequisite still receives its terminal event.
                for item in &mut self.items[..i] {
                    item.observe(frame);
                    if item.status == Status::Lost {
                        return Status::Lost;
                    }
                }
                self.items[i].observe(frame);
                let result = self.items[i].status;
                if i + 1 == self.items.len() || !result.recognized() {
                    if result == Status::Waiting && i > 0 {
                        return Status::Live;
                    }
                    return result;
                }
                self.selected = Some(i + 1);
                if frame.signal == GestureSignal::Up {
                    self.until = Some(frame.timestamp_ms + 400.);
                } else if !frame.contacts.is_empty() {
                    self.items[i + 1].observe(GestureInput {
                        signal: GestureSignal::Handoff,
                        changed: frame.contacts,
                        ..frame
                    });
                    if self.items[i + 1].status == Status::Lost {
                        return Status::Lost;
                    }
                }
                Status::Live
            }
        }
    }
}

/// Per-surface recognition. No global state, worker or periodic polling.
pub struct Arena {
    root: GestureSet,
    contacts: Vec<PointerEvent>,
    now: f64,
}

impl Arena {
    pub fn new(gesture: impl IntoGesture) -> Self {
        Self {
            root: gesture.into_gesture(),
            contacts: Vec::new(),
            now: 0.,
        }
    }
    pub fn deadline(&self) -> Option<f64> {
        self.root.deadline().filter(|d| *d > self.now)
    }
    pub fn now(&self) -> f64 {
        self.now
    }
    pub fn cancel(&mut self) {
        self.root.discard();
        self.root.reset();
        self.contacts.clear();
        self.now = 0.;
    }
    fn dispatch(&mut self, signal: GestureSignal, changed: &[PointerEvent]) {
        self.root.observe(GestureInput {
            signal,
            timestamp_ms: self.now,
            contacts: &self.contacts,
            changed,
        });
        self.root.commit();
    }
    /// Deliver due timers in order before later input, including tests and
    /// delayed UI thread callbacks. A recognizer cannot reschedule the past.
    pub fn advance(&mut self, now: f64) {
        if !now.is_finite() || now < self.now {
            return;
        }
        while let Some(due) = self.deadline().filter(|d| *d <= now) {
            self.now = due;
            self.dispatch(GestureSignal::Timer, &[]);
        }
        self.now = now;
    }

    /// Receives valid, ordered events from the surface's pointer listener.
    pub fn feed(&mut self, samples: &[PointerEvent]) {
        self.feed_with(samples, |_| {})
    }
    pub(crate) fn feed_with(
        &mut self,
        mut samples: &[PointerEvent],
        mut after: impl FnMut(&[PointerEvent]),
    ) {
        while let Some(first) = samples.first().copied() {
            let count = if first.phase == PointerPhase::Move {
                samples
                    .iter()
                    .take_while(|e| {
                        e.phase == PointerPhase::Move && e.timestamp_ms == first.timestamp_ms
                    })
                    .count()
            } else {
                1
            };
            let (set, rest) = samples.split_at(count);
            samples = rest;
            if first.phase == PointerPhase::Hover {
                after(set);
                continue;
            }
            if first.phase != PointerPhase::Cancel {
                self.advance(first.timestamp_ms)
            }
            if first.phase == PointerPhase::Down
                && self.contacts.is_empty()
                && (self.root.status.settled() || self.root.deadline().is_none())
            {
                self.root.reset();
            }
            for e in set {
                if let Some(c) = self
                    .contacts
                    .iter_mut()
                    .find(|p| p.id == e.id && p.kind == e.kind)
                {
                    *c = *e
                } else if e.phase == PointerPhase::Down {
                    self.contacts.push(*e)
                }
            }
            self.dispatch(
                match first.phase {
                    PointerPhase::Down => GestureSignal::Down,
                    PointerPhase::Move => GestureSignal::Move,
                    PointerPhase::Up => GestureSignal::Up,
                    PointerPhase::Cancel => GestureSignal::Cancel,
                    PointerPhase::Hover => unreachable!(),
                },
                set,
            );
            after(set);
            if matches!(first.phase, PointerPhase::Up | PointerPhase::Cancel) {
                self.contacts
                    .retain(|e| !(e.id == first.id && e.kind == first.kind));
                if self.contacts.is_empty() && first.phase == PointerPhase::Cancel {
                    self.cancel();
                }
            }
        }
    }
}
