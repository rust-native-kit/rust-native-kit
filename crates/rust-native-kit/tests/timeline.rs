//! Advance a synthetic UI clock by exact stage boundaries. No wall-clock
//! sleeps, pixels or callbacks per frame are required for these checks.
use rnkit_renderer::{Alarm, AnimationClock, Motion};
use rust_native::{Command, Connections, WindowMetrics, WindowSource, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

struct Timer {
    delay: u32,
    call: Rc<dyn Fn()>,
    active: Rc<Cell<bool>>,
}
struct Guard(Rc<Cell<bool>>);
impl Drop for Guard {
    fn drop(&mut self) {
        self.0.set(false)
    }
}
thread_local! {
    static NOW:Cell<f64>=const{Cell::new(0.)};
    static TASK:RefCell<Option<Timer>>=const{RefCell::new(None)};
    static GROUP:Cell<Option<Timeline>>=const{Cell::new(None)};
    static HITS:Cell<usize>=const{Cell::new(0)};
    static X:Cell<Option<Animatable>>=const{Cell::new(None)};
}
fn clock() -> AnimationClock {
    HITS.set(0);
    NOW.set(0.);
    TASK.take();
    fn schedule(delay: u32, call: Rc<dyn Fn()>) -> Option<Alarm> {
        let active = Rc::new(Cell::new(true));
        let last = TASK.replace(Some(Timer {
            delay,
            call,
            active: active.clone(),
        }));
        assert!(last.is_none_or(|t| !t.active.get()));
        Some(Box::new(Guard(active)))
    }
    AnimationClock::new(|| NOW.get(), schedule)
}
fn advance(ms: u32) {
    NOW.set(NOW.get() + f64::from(ms))
}
fn posted() -> Timer {
    TASK.take().expect("stage deadline")
}
fn fire(ms: u32) {
    let t = posted();
    assert_eq!(t.delay, ms);
    assert!(t.active.get());
    advance(ms);
    (t.call)();
    assert!(!t.active.get())
}
fn tl() -> Timeline {
    GROUP.get().unwrap()
}
fn read(events: Vec<Command>) -> Vec<Motion> {
    events
        .into_iter()
        .filter_map(|c| {
            if let Command::Configure(_, h) = c {
                h.get::<Motion>().copied()
            } else {
                None
            }
        })
        .collect()
}
fn motion(items: &[Motion], p: Property) -> Motion {
    *items.iter().find(|v| v.property == p).unwrap()
}

#[screen]
fn story() -> impl View {
    let mut marker = view().size(8);
    let h = marker.handle();
    let x = animatable(-10.);
    X.set(Some(x));
    let mut tools = button("Tools");
    let toolbar = tools.handle().motion();
    let t = Timeline::new()
        .together([
            x.from_to(-10., 30.)
                .using(Animation::linear().duration_ms(400)),
            h.motion().opacity(0., 1.).duration_ms(220).delay_ms(30),
        ])
        .then(toolbar.scale(0.5, 1.).duration_ms(100))
        .then(x.from_to(30., 50.).duration_ms(80))
        .on_finish(|| HITS.set(HITS.get() + 1));
    GROUP.set(Some(t));
    col! { marker.offset_x(x),tools,button("unrelated") }
}
fn open(c: &Connections) -> (u64, Vec<Motion>) {
    let (key, list) = c.open_with_clock(story(), None, Some(clock()), |_| {});
    (key, read(list))
}
fn changes(c: &Connections, key: u64) -> Vec<Motion> {
    read(c.flush(key).unwrap())
}

#[test]
fn only_boundary_callbacks_and_only_changed_fields() {
    let c = Connections::default();
    let (key, initial) = open(&c);
    assert_eq!(initial.len(), 3);
    assert_eq!(motion(&initial, Property::Scale).target, 0.5);
    assert_eq!(motion(&initial, Property::Opacity).target, 0.);
    assert!(initial.iter().all(|m| m.animation.is_instant()));
    assert_eq!(tl().duration_ms(), 580);
    tl().play();
    assert!(changes(&c, key).is_empty());
    fire(16);
    let first = changes(&c, key);
    assert_eq!(first.len(), 2);
    let x = motion(&first, Property::OffsetX);
    assert_eq!((x.target, x.animation.duration()), (30., 400));
    assert_eq!(motion(&first, Property::Opacity).animation.delay(), 30);
    assert!(tl().is_playing());
    fire(400);
    let second = changes(&c, key);
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].property, Property::Scale);
    fire(100);
    let third = changes(&c, key);
    assert_eq!(third.len(), 1);
    assert_eq!(third[0].target, 50.);
    assert_eq!(HITS.get(), 0);
    fire(80);
    assert_eq!(tl().position(), 1.);
    assert!(!tl().is_playing());
    assert_eq!(HITS.get(), 1);
    assert!(changes(&c, key).is_empty());
    assert!(TASK.take().is_none());
    c.close(key);
}

#[test]
fn pause_resume_seeking_and_reversing_preserve_the_right_stage() {
    let c = Connections::default();
    let (key, _) = open(&c);
    tl().play();
    changes(&c, key);
    fire(16);
    changes(&c, key);
    advance(150);
    let old = posted();
    tl().pause();
    assert!(!old.active.get());
    assert!((tl().position() - 150. / 580.).abs() < 0.0001);
    assert!(!tl().is_playing());
    assert!(changes(&c, key).iter().all(|v| v.animation.is_instant()));
    advance(700);
    (old.call)();
    assert!(changes(&c, key).is_empty());
    tl().progress(0.5);
    let seek = changes(&c, key);
    assert_eq!(motion(&seek, Property::OffsetX).target, 19.);
    assert_eq!(tl().position(), 0.5);
    tl().resume();
    let remaining = changes(&c, key);
    assert_eq!(
        motion(&remaining, Property::OffsetX).animation.duration(),
        110
    );
    fire(110);
    changes(&c, key);
    advance(25);
    tl().reverse();
    let reverse = changes(&c, key);
    let scale = motion(&reverse, Property::Scale);
    assert_eq!(scale.target, 0.5);
    assert_eq!(scale.animation.duration(), 25);
    fire(25);
    let back = changes(&c, key);
    let opacity = motion(&back, Property::Opacity);
    assert_eq!(
        (opacity.animation.duration(), opacity.animation.delay()),
        (220, 150)
    );
    assert_eq!(motion(&back, Property::OffsetX).target, -10.);
    fire(400);
    assert_eq!(tl().position(), 0.);
    assert_eq!(HITS.get(), 1);
    c.close(key);
}
#[test]
fn manual_drag_supersedes_a_lane_and_old_callbacks_cannot_move_a_new_view() {
    let c = Connections::default();
    let (key, _) = open(&c);
    tl().play();
    changes(&c, key);
    fire(16);
    changes(&c, key);
    let offset = X.get().unwrap();
    offset.snap_to(17.);
    changes(&c, key);
    fire(400);
    changes(&c, key);
    fire(100);
    assert!(changes(&c, key).is_empty());
    assert_eq!(offset.get(), 17.);
    let pending = posted();
    tl().cancel();
    assert!(!pending.active.get());
    (pending.call)();
    assert_eq!(HITS.get(), 0);
    assert_eq!(offset.get(), 17.);
    tl().play();
    let queued = posted();
    let stale = tl();
    c.close(key);
    assert!(!queued.active.get());
    let (key, _) = open(&c);
    (queued.call)();
    stale.play();
    stale.reverse();
    stale.progress(0.7);
    assert_eq!(HITS.get(), 0);
    assert!(changes(&c, key).is_empty());
    c.close(key);
}
#[test]
fn reduced_motion_flushes_every_stage_once_and_drops_the_timer() {
    let c = Connections::default();
    let tx = Rc::new(RefCell::new(None));
    let sink = tx.clone();
    let s = WindowSource::new(move |signal| {
        sink.replace(Some(signal));
    });
    let (key, _) = c.open_with_clock(story(), Some(s), Some(clock()), |_| {});
    tl().play();
    changes(&c, key);
    fire(16);
    changes(&c, key);
    let t = posted();
    tx.borrow().as_ref().unwrap()(WindowMetrics {
        reduce_motion: true,
        ..Default::default()
    });
    let end = changes(&c, key);
    assert_eq!(motion(&end, Property::OffsetX).target, 50.);
    assert_eq!(motion(&end, Property::Scale).target, 1.);
    assert!(end.iter().all(|m| m.animation.is_instant()));
    assert!(!t.active.get());
    (t.call)();
    assert_eq!(HITS.get(), 1);
    tl().reverse();
    assert_eq!(HITS.get(), 2);
    assert_eq!(motion(&changes(&c, key), Property::OffsetX).target, -10.);
    assert!(TASK.take().is_none());
    c.close(key);
}
#[test]
fn replay_and_zero_duration_stages_keep_the_first_frame() {
    #[screen]
    fn immediate() -> impl View {
        let x = animatable(0.);
        let tl = Timeline::new()
            .then(x.from_to(-5., 17.).duration_ms(0))
            .then(x.from_to(17., 30.).duration_ms(40))
            .then(x.from_to(30., 15.).duration_ms(0));
        GROUP.set(Some(tl));
        on_appear(move || tl.play());
        view().offset_x(x)
    }
    let c = Connections::default();
    let (key, commands) = c.open_with_clock(immediate(), None, Some(clock()), |_| {});
    assert_eq!(read(commands)[0].target, -5.);
    fire(16);
    assert_eq!(changes(&c, key).last().unwrap().target, 30.);
    fire(40);
    assert_eq!(changes(&c, key)[0].target, 15.);
    tl().play();
    assert_eq!(changes(&c, key)[0].target, -5.);
    fire(16);
    assert_eq!(changes(&c, key)[0].target, 30.);
    c.close(key);
}

#[test]
fn a_toast_stays_for_its_time_even_with_reduced_motion() {
    thread_local! { static TOASTS: Cell<Option<Toaster>> = const { Cell::new(None) }; }
    #[screen]
    fn page() -> impl View {
        let toasts = toaster().duration_ms(1200);
        TOASTS.set(Some(toasts));
        stack! { text("page"), toasts.layer(Alignment::Bottom) }
    }
    let tx = Rc::new(RefCell::new(None));
    let sink = tx.clone();
    let source = WindowSource::new(move |signal| {
        sink.replace(Some(signal));
    });
    let c = Connections::default();
    let (key, _) = c.open_with_clock(page(), Some(source), Some(clock()), |_| {});
    tx.borrow().as_ref().unwrap()(WindowMetrics {
        reduce_motion: true,
        ..Default::default()
    });
    let toasts = TOASTS.get().unwrap();
    toasts.show(|| text("saved"));
    assert!(toasts.is_shown());
    // A second toast starts the time again.
    toasts.show(|| text("saved again"));
    assert!(toasts.is_shown());
    let leave = posted();
    assert!(leave.active.get() && leave.delay == 1200);
    (leave.call)();
    assert!(!toasts.is_shown());
    // The content goes after it has faded.
    let clear = posted();
    assert!(clear.delay >= 300);
    (clear.call)();
    c.close(key);
}
