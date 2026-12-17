use rnkit_gesture::{
    Arena, Direction, Gesture, GestureEvent, GestureInput,
    GesturePhase::{self, End, Start},
    GestureSignal, PointerEvent,
    PointerKind::{Pen, Touch},
    PointerPhase::{self as P, *},
    Recognition, double_tap, drag, long_press, pinch, prefer, race, rotation, sequence, swipe, tap,
    together,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

fn point(id: u64, phase: P, ms: u32, x: f32, y: f32) -> PointerEvent {
    PointerEvent::new(id, Touch, phase, x, y, ms.into())
}
fn stream() -> (Rc<RefCell<Vec<GestureEvent>>>, impl FnMut(GestureEvent)) {
    let events = Rc::new(RefCell::new(Vec::new()));
    let log = events.clone();
    (events, move |e| log.borrow_mut().push(e))
}

#[test]
fn contact_count_changes_preserve_pan_scale_and_angle() {
    let (moves, record) = stream();
    let mut arena = Arena::new(drag().minimum_distance(0.).on_event(record));
    arena.feed(&[
        point(1, Down, 1, 10., 10.),
        point(1, Move, 2, 20., 10.),
        point(2, Down, 3, 120., 10.),
        point(1, Move, 4, 30., 10.),
        point(2, Move, 4, 130., 10.),
        point(2, Move, 5, 30., 210.),
    ]);
    let before = *moves.borrow().last().unwrap();
    assert_eq!(before.translation, (-30., 100.));
    assert_eq!(before.scale, 2.);
    assert!((before.rotation - std::f32::consts::FRAC_PI_2).abs() < 0.0001);
    let len = moves.borrow().len();
    arena.feed(&[
        point(2, Up, 6, 30., 210.),
        point(3, Down, 7, 230., 10.),
        point(1, Up, 8, 30., 10.),
    ]);
    assert_eq!(moves.borrow().len(), len);
    arena.feed(&[point(3, Move, 9, 235., 12.), point(3, Up, 10, 235., 12.)]);
    let end = *moves.borrow().last().unwrap();
    assert_eq!(end.phase, End);
    assert_eq!(end.translation, (-25., 102.));
    assert_eq!(end.scale, before.scale);
    assert_eq!(end.rotation, before.rotation);
}

#[test]
fn translation_does_not_trigger_scale_or_rotation_and_pen_is_independent() {
    let (zoom, z) = stream();
    let (angle, a) = stream();
    let (pan, p) = stream();
    let (ink, i) = stream();
    let mut arena = Arena::new(together! {
        pinch().input(Touch).on_event(z),rotation().input(Touch).on_event(a),
        drag().input(Touch).fingers(2).on_event(p),drag().input(Pen).minimum_distance(0.).on_event(i),
    });
    let pen = |phase, t, x| PointerEvent::new(5, Pen, phase, x, 8., t);
    arena.feed(&[
        point(1, Down, 1, 10., 20.),
        pen(Down, 2., 44.),
        point(2, Down, 3, 70., 20.),
        point(1, Move, 4, 50., 40.),
        point(2, Move, 4, 110., 40.),
        pen(Move, 5., 45.),
    ]);
    assert!(zoom.borrow().is_empty() && angle.borrow().is_empty());
    assert_eq!(pan.borrow()[0].translation, (40., 20.));
    assert_eq!(ink.borrow()[1].translation, (1., 0.));
    arena.feed(&[
        point(2, Move, 6, 50., 160.),
        pen(P::Cancel, 7., 45.),
        point(1, Move, 8, 51., 40.),
        point(2, Move, 8, 51., 160.),
        point(2, Up, 9, 51., 160.),
    ]);
    assert_eq!(ink.borrow().last().unwrap().phase, GesturePhase::Cancel);
    assert_eq!(zoom.borrow()[0].scale, 2.);
    assert_eq!(angle.borrow()[0].rotation, std::f32::consts::FRAC_PI_2);
    assert_eq!(pan.borrow().last().unwrap().phase, End);
    assert_eq!(zoom.borrow().last().unwrap().phase, End);
}

#[test]
fn higher_priority_tap_holds_lower_priority_without_leaking_callbacks() {
    let (single, s) = stream();
    let (double, d) = stream();
    let mut arena = Arena::new(prefer! {double_tap().on_end(d),tap().on_end(s)});
    let one = |t| [point(1, Down, t, 5., 5.), point(1, Up, t + 10, 5., 6.)];
    arena.feed(&one(0));
    assert!(single.borrow().is_empty());
    assert_eq!(arena.deadline(), Some(310.));
    arena.advance(309.);
    assert!(single.borrow().is_empty());
    arena.advance(310.);
    assert_eq!(single.borrow().len(), 1);
    assert_eq!(single.borrow()[0].timestamp_ms, 10.);
    arena.feed(&one(500));
    arena.feed(&one(690));
    arena.advance(1200.);
    assert_eq!(double.borrow().len(), 1);
    assert_eq!(single.borrow().len(), 1);
    arena.feed(&one(1400));
    arena.cancel();
    arena.advance(2000.);
    assert_eq!(single.borrow().len(), 1);
    arena.feed(&one(2200));
    arena.feed(&[
        point(2, Down, 2300, 6., 6.),
        point(2, P::Cancel, 2310, 6., 6.),
    ]);
    arena.advance(3000.);
    assert_eq!(single.borrow().len(), 1);
    assert_eq!(double.borrow().len(), 1);
}

#[test]
fn race_commits_first_recognized_alternative_and_cancels_exactly_once() {
    let (drags, d) = stream();
    let (holds, h) = stream();
    let mut arena =
        Arena::new(race! {long_press().duration_ms(450).on_event(h),drag().on_event(d)});
    arena.feed(&[point(1, Down, 1, 5., 5.), point(1, Move, 60, 12., 5.)]);
    assert_eq!(arena.deadline(), None);
    arena.advance(520.);
    arena.feed(&[point(1, Up, 600, 15., 5.)]);
    assert!(holds.borrow().is_empty());
    assert_eq!(
        drags.borrow().iter().map(|e| e.phase).collect::<Vec<_>>(),
        [Start, End]
    );
    arena.feed(&[point(1, Down, 800, 5., 5.)]);
    arena.advance(1250.);
    assert_eq!(holds.borrow().len(), 1);
    arena.cancel();
    arena.cancel();
    assert_eq!(
        holds.borrow().iter().map(|e| e.phase).collect::<Vec<_>>(),
        [Start, GesturePhase::Cancel]
    );
    assert_eq!(arena.deadline(), None);
}

#[test]
fn sequence_rebases_a_drag_at_long_press_recognition() {
    let (moves, m) = stream();
    let (holds, h) = stream();
    let mut arena =
        Arena::new(sequence! {long_press().duration_ms(200).on_event(h),drag().on_event(m)});
    arena.feed(&[
        point(1, Down, 0, 1., 1.),
        point(1, Move, 40, 45., 1.),
        point(1, Up, 90, 45., 1.),
    ]);
    assert!(moves.borrow().is_empty());
    arena.feed(&[
        point(1, Down, 300, 0., 0.),
        point(1, Move, 490, 3., 0.),
        point(1, Move, 550, 14., 0.),
        point(1, Up, 580, 14., 0.),
    ]);
    assert_eq!(moves.borrow()[0].translation, (11., 0.));
    assert_eq!(holds.borrow()[0].timestamp_ms, 500.);
    assert_eq!(moves.borrow().last().unwrap().phase, End);
    assert_eq!(holds.borrow().last().unwrap().phase, End);
}

#[test]
fn nested_composition_direction_and_timeout() {
    let (hits, t) = stream();
    let (swipes, s) = stream();
    let (zooms, z) = stream();
    let mut arena = Arena::new(race! {
        together!{swipe().direction(Direction::Left).on_event(s),pinch().on_event(z)},
        sequence!{tap(),tap().on_event(t)},
    });
    arena.feed(&[
        point(1, Down, 1, 40., 5.),
        point(1, Move, 30, 0., 5.),
        point(1, Up, 100, 0., 5.),
    ]);
    assert_eq!(swipes.borrow().len(), 1);
    assert!(zooms.borrow().is_empty());
    arena.feed(&[point(1, Down, 200, 40., 5.), point(1, Up, 210, 40., 5.)]);
    arena.advance(650.);
    arena.feed(&[point(1, Down, 690, 40., 5.), point(1, Up, 700, 40., 5.)]);
    assert!(hits.borrow().is_empty());
    arena.feed(&[point(1, Down, 790, 40., 5.), point(1, Up, 800, 40., 5.)]);
    assert_eq!(hits.borrow().len(), 1);
}

#[test]
fn user_recognizer_cannot_commit_while_waiting_behind_a_higher_priority_one() {
    struct Custom(Rc<Cell<u32>>);
    impl Gesture for Custom {
        fn observe(&mut self, f: GestureInput<'_>) -> Recognition {
            if f.signal == GestureSignal::Up {
                Recognition::Emit(GestureEvent::new(End, f.changed[0]))
            } else {
                Recognition::Possible
            }
        }
        fn deliver(&mut self, _: GestureEvent) {
            self.0.set(self.0.get() + 1)
        }
        fn reset(&mut self) {}
    }
    let n = Rc::new(Cell::new(0));
    let mut a = Arena::new(prefer! {double_tap(),Custom(n.clone())});
    a.feed(&[point(1, Down, 0, 0., 0.), point(1, Up, 1, 0., 0.)]);
    assert_eq!(n.get(), 0);
    a.advance(301.);
    assert_eq!(n.get(), 1);
}
