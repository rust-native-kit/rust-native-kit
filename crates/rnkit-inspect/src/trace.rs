//! Opt-in, bounded monotonic trace. No JSON conversion on the input path.
use super::{Registry, access};
use rnkit_core::{BindingId, ViewId};
use rnkit_inspect_protocol::{Counts, Event, Fault, Input, Params, Profile, Report, Stage};
use std::{cell::Cell, collections::VecDeque, marker::PhantomData, rc::Rc};

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub(super) fn micros() -> u64 {
    use std::time::Instant;
    thread_local! { static START:Instant=Instant::now(); }
    START.with(|t| t.elapsed().as_micros() as u64)
}
#[cfg(rnkit_vm_guest)]
pub(super) fn micros() -> u64 {
    0
}
#[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
pub(super) fn micros() -> u64 {
    thread_local! {static CLOCK:Option<web_sys::Performance>=web_sys::window().and_then(|w| w.performance());}
    CLOCK.with(|p| p.as_ref().map_or(0, |p| (p.now() * 1000.0) as u64))
}

thread_local! {
    static RECORD:Cell<bool>=const {Cell::new(false)};
    static INPUT:Cell<Option<(u64,ViewId)>>=const{Cell::new(None)};
    static WRITING:Cell<Option<u64>>=const{Cell::new(None)};
}

#[derive(Default)]
pub(super) struct Recorder {
    since: u64,
    last: u64,
    start: u64,
    duration_ms: u32,
    capacity: u16,
    counts: Counts,
    events: VecDeque<Event>,
}
impl Recorder {
    fn active(&self, now: u64) -> bool {
        if RECORD.get() && now.saturating_sub(self.start) >= u64::from(self.duration_ms) * 1000 {
            RECORD.set(false);
        }
        RECORD.get()
    }
    pub(super) fn start(&mut self, args: &Params) -> Result<Report, Fault> {
        if self.active(micros()) {
            return Err(Fault::new(-32007, "PROFILE_RUNNING"));
        }
        self.since = self.last;
        self.duration_ms = args.duration_ms.unwrap_or(15_000);
        self.capacity = args.capacity.unwrap_or(2048);
        self.events = VecDeque::with_capacity(usize::from(self.capacity));
        self.counts = Counts::default();
        self.start = micros();
        RECORD.set(true);
        Ok(Report::Started {
            profile: self.profile(),
        })
    }
    fn profile(&self) -> Profile {
        Profile {
            active: self.active(micros()),
            capacity: self.capacity,
            duration_ms: self.duration_ms,
            since: self.since,
            last: self.last,
            dropped: self.last - self.since - self.events.len() as u64,
            counts: self.counts,
        }
    }
    pub(super) fn stop(&self) -> Report {
        RECORD.set(false);
        Report::Stopped {
            profile: self.profile(),
        }
    }
    pub(super) fn read(&self, args: &Params) -> Result<Report, Fault> {
        let profile = self.profile();
        let after = args.after.unwrap_or(self.since);
        if after > self.last {
            return Err(Fault::new(-32008, "INVALID_CURSOR"));
        }
        let first = self.last - self.events.len() as u64;
        let gap = (after < first).then(|| first - after);
        let skip = after.saturating_sub(first) as usize;
        let events: Vec<_> = self
            .events
            .iter()
            .skip(skip)
            .take(args.page())
            .copied()
            .collect();
        let next = events.last().filter(|e| e.seq < self.last).map(|e| e.seq);
        Ok(Report::Trace {
            profile,
            events,
            next,
            gap,
        })
    }
    /// An input took as long as everything that ran because of it.
    fn finish(&mut self, seq: u64) {
        let first = self.last - self.events.len() as u64;
        let now = micros().saturating_sub(self.start);
        if let Some(event) = seq
            .checked_sub(first + 1)
            .and_then(|index| self.events.get_mut(index as usize))
        {
            event.duration_us = Some(now.saturating_sub(event.at_us));
        }
    }
    fn push(&mut self, mut event: Event) -> u64 {
        let now = micros();
        if !self.active(now) {
            return 0;
        }
        self.last += 1;
        event.seq = self.last;
        event.at_us = now - self.start;
        event.action = if event.stage == Stage::Input {
            self.last
        } else {
            INPUT.get().map_or(0, |(seq, _)| seq)
        };
        let c = &mut self.counts;
        let count = match event.stage {
            Stage::Input => &mut c.inputs,
            Stage::Write => &mut c.writes,
            Stage::Schedule => &mut c.scheduled,
            Stage::Coalesce => &mut c.coalesced,
            Stage::Calculate => &mut c.calculations,
            Stage::Apply => &mut c.applied,
            Stage::Unchanged => &mut c.unchanged,
            Stage::Build => &mut c.builds,
            Stage::Create => &mut c.created,
            Stage::Remove => &mut c.removed,
            Stage::Dispose => &mut c.disposed,
            Stage::Command => &mut c.commands,
        };
        *count += 1;
        if self.events.len() == usize::from(self.capacity) {
            self.events.pop_front();
        }
        self.events.push_back(event);
        self.last
    }
}
fn entry(stage: Stage, view: Option<ViewId>) -> Event {
    Event {
        seq: 0,
        at_us: 0,
        action: 0,
        stage,
        window: view.map(|v| v.window().number()),
        view: view.map(|v| v.generation()),
        binding: None,
        input: None,
        duration_us: None,
        state: None,
    }
}
impl Registry {
    pub(super) fn mark(&mut self, window: u64, id: u64, stage: Stage) {
        if RECORD.get() {
            self.recorder.push(Event {
                window: Some(window),
                view: Some(id),
                ..entry(stage, None)
            });
        }
    }
    fn signal(&mut self, id: BindingId, stage: Stage, duration_us: Option<u64>) {
        let Some(binding) = self.get_binding(id) else {
            return;
        };
        let state = if matches!(stage, Stage::Schedule | Stage::Coalesce) {
            WRITING.get()
        } else {
            None
        };
        let event = Event {
            binding: Some(id.generation()),
            duration_us,
            state,
            window: Some(id.window().number()),
            view: Some(binding.node),
            ..entry(stage, None)
        };
        self.recorder.push(event);
    }
}

#[must_use]
pub struct Action(Option<(u64, ViewId)>, PhantomData<Rc<()>>);
impl Drop for Action {
    fn drop(&mut self) {
        let ended = INPUT.replace(self.0);
        if ended != self.0
            && let Some((seq, _)) = ended
        {
            access(|r| r.recorder.finish(seq));
        }
    }
}
pub fn input(view: ViewId, kind: Input) -> Action {
    if matches!(kind, Input::Scroll | Input::Adjust | Input::Edit) {
        super::moved();
    }
    let previous = INPUT.get();
    if RECORD.get() {
        access(|r| {
            let seq = r.recorder.push(Event {
                input: Some(kind),
                ..entry(Stage::Input, Some(view))
            });
            if seq > 0 {
                INPUT.set(Some((seq, view)));
            }
        });
    }
    Action(previous, PhantomData)
}

#[must_use]
pub struct Write(Option<u64>, PhantomData<Rc<()>>);
impl Drop for Write {
    fn drop(&mut self) {
        WRITING.set(self.0)
    }
}
pub fn writing(key: u64) -> Write {
    let previous = WRITING.get();
    if RECORD.get() {
        access(|r| {
            r.recorder.push(Event {
                state: Some(key),
                ..entry(Stage::Write, INPUT.get().map(|(_, v)| v))
            });
        });
        WRITING.set(Some(key));
    }
    Write(previous, PhantomData)
}

pub fn schedule(id: BindingId, queued: bool) {
    if RECORD.get() {
        access(|r| {
            r.signal(
                id,
                if queued {
                    Stage::Schedule
                } else {
                    Stage::Coalesce
                },
                None,
            )
        });
    }
}
pub fn evaluate() -> Option<u64> {
    RECORD.get().then(micros)
}
pub fn calculated(id: BindingId, before: Option<u64>) {
    if let Some(start) = before {
        access(|r| r.signal(id, Stage::Calculate, Some(micros().saturating_sub(start))));
    }
}
pub fn applied(id: BindingId, written: bool) {
    if RECORD.get() {
        access(|r| {
            r.signal(
                id,
                if written {
                    Stage::Apply
                } else {
                    Stage::Unchanged
                },
                None,
            )
        });
    }
}
pub fn command(view: ViewId) {
    if RECORD.get() {
        access(|r| r.mark(view.window().number(), view.generation(), Stage::Command));
    }
}
