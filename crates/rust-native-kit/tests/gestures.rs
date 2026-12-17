use rnkit_gesture::{GestureTimer, PointerTarget};
use rust_native::{Command, Connections, PointerBatch, prelude::*};
use std::cell::Cell;
use std::rc::Rc;

fn pt(phase: PointerPhase, t: u32, x: f32) -> PointerEvent {
    PointerEvent::new(9, PointerKind::Touch, phase, x, 12., t as f64)
}
#[screen]
fn probe(raw: Rc<Cell<usize>>) -> impl View {
    let result = state(|| "no action");
    let nav = navigation();
    col! {
        view().dimensions(180,80)
            .on_pointers(move |events|raw.set(raw.get()+events.len()))
            .gesture(prefer!{
                double_tap().on_end(move |_|result.set("double")),
                tap().on_end(move |_|result.set("single")),
            }),
        button("cover").on_press(move||nav.present(modal(front()))),
        text(move||result.get()),
    }
}
#[screen]
fn front() -> impl View {
    text("cover")
}

fn due(commands: &[Command]) -> GestureTimer {
    *commands
        .iter()
        .find_map(|c| {
            if let Command::Configure(_, hook) = c {
                hook.get::<GestureTimer>()
            } else {
                None
            }
        })
        .unwrap()
}
fn target(commands: &[Command]) -> u64 {
    let mut bindings = commands.iter().filter_map(|c| match c {
        Command::Configure(id, h) if h.get::<PointerTarget>().is_some() => Some(*id),
        _ => None,
    });
    let id = bindings.next().unwrap();
    assert!(
        bindings.next().is_none(),
        "one native subscription per input surface"
    );
    id
}
#[test]
fn gesture_timers_never_enter_snapshots_or_raw_streams() {
    use PointerPhase::*;
    let ports = Connections::default();
    let raw = Rc::new(Cell::new(0));
    let (key, initial) = ports.open(probe(raw.clone()));
    let id = target(&initial);
    assert!(ports.pointer(key, id, pt(Down, 0, 5.)).unwrap().is_empty());
    let wait = due(&ports.pointer(key, id, pt(Up, 18, 5.)).unwrap());
    assert!(
        ports
            .pointer(key, id, PointerBatch::Timer(wait.token.wrapping_sub(1)))
            .is_none()
    );
    let result = ports
        .pointer(key, id, PointerBatch::Timer(wait.token))
        .unwrap();
    assert!(matches!(&result[..],[Command::Text(_,s)] if &**s=="single"));
    assert!(
        ports
            .pointer(key, id, PointerBatch::Timer(wait.token))
            .is_none()
    );
    assert_eq!(raw.get(), 2);
    let pending = due(&ports
        .pointer(key, id, vec![pt(Down, 600, 5.), pt(Up, 680, 5.)])
        .unwrap());
    let (next, fresh) = ports.reconnect(key).unwrap();
    assert_eq!(target(&fresh), id);
    assert!(
        !fresh
            .iter()
            .any(|c| matches!(c,Command::Configure(_,h) if h.get::<GestureTimer>().is_some()))
    );
    assert!(
        ports
            .pointer(next, id, PointerBatch::Timer(pending.token))
            .is_none()
    );
    assert_eq!(raw.get(), 4);
    let commands = ports
        .pointer(
            next,
            id,
            vec![
                pt(Down, 0, 5.),
                pt(Up, 20, 5.),
                pt(Down, 125, 5.),
                pt(Up, 135, 5.),
            ],
        )
        .unwrap();
    assert!(matches!(&commands[..],[Command::Text(_,s)] if &**s=="double"));
    assert_eq!(raw.get(), 8);
    assert!(ports.close(next));
}

#[test]
fn presenting_a_screen_cancels_a_pending_single_tap() {
    use PointerPhase::*;
    let ports = Connections::default();
    let (key, initial) = ports.open(probe(Rc::default()));
    let id = target(&initial);
    let button = initial
        .iter()
        .find(|c| matches!(c,Command::Text(_,s) if &**s=="cover"))
        .unwrap()
        .id();
    let timer = due(&ports
        .pointer(key, id, vec![pt(Down, 1, 1.), pt(Up, 51, 1.)])
        .unwrap());
    let commands = ports.press(key, button).unwrap();
    let modal = commands
        .iter()
        .find(|c| matches!(c, Command::Show(_)))
        .unwrap()
        .id();
    assert!(
        ports
            .pointer(key, id, PointerBatch::Timer(timer.token))
            .is_none()
    );
    ports.press(key, modal).unwrap();
    assert!(
        ports
            .pointer(key, id, PointerBatch::Timer(timer.token))
            .is_none()
    );
    assert!(ports.close(key));
}

#[test]
fn ordinary_groups_can_listen_without_adding_platform_views_or_suppressing_scroll() {
    let ports = Connections::default();
    let (key, commands) = ports.open(view().on_tap(|| {}));
    assert!(
        matches!(&commands[..],[Command::Create(..),Command::Configure(_,h)] if !h.get::<PointerTarget>().unwrap().capture)
    );
    assert!(ports.close(key));
    let (key, commands) = ports.open(stack! {text("drag")}.on_drag(|_| {}));
    assert!(
        commands.iter().any(
            |c| matches!(c,Command::Configure(_,h) if h.get::<PointerTarget>().unwrap().capture)
        )
    );
    assert!(ports.close(key));
}

#[test]
fn chained_actions_arbitrate_short_drags_single_and_double_taps() {
    use PointerPhase::*;
    let single = Rc::new(Cell::new(0));
    let double = Rc::new(Cell::new(0));
    let drags = Rc::new(Cell::new(0));
    let (s, d, m) = (single.clone(), double.clone(), drags.clone());
    let ports = Connections::default();
    let (k, initial) = ports.open(
        view()
            .on_tap(move || s.set(s.get() + 1))
            .on_double_tap(move || d.set(d.get() + 1))
            .on_drag(move |e| {
                if e.phase == GesturePhase::End {
                    m.set(m.get() + 1)
                }
            }),
    );
    let i = target(&initial);
    let click = |time| {
        ports
            .pointer(k, i, vec![pt(Down, time, 5.), pt(Up, time + 32, 5.)])
            .unwrap()
    };
    let first = due(&click(100));
    click(200);
    assert!(
        ports
            .pointer(k, i, PointerBatch::Timer(first.token))
            .is_none()
    );
    ports
        .pointer(
            k,
            i,
            vec![pt(Down, 520, 0.), pt(Move, 540, 6.), pt(Up, 550, 6.)],
        )
        .unwrap();
    let last = due(&click(800));
    ports
        .pointer(k, i, PointerBatch::Timer(last.token))
        .unwrap();
    assert_eq!((single.get(), double.get(), drags.get()), (1, 1, 1));
    assert!(ports.close(k));
}

#[test]
fn a_pen_observes_the_document_transform_at_its_sample_time() {
    use PointerPhase::*;
    let ports = Connections::default();
    let x = Rc::new(Cell::new(0.));
    let tx = x.clone();
    let positions = Rc::new(std::cell::RefCell::new(Vec::new()));
    let points = positions.clone();
    let (k, initial) = ports.open(
        view()
            .gesture(
                drag()
                    .input(Touch)
                    .minimum_distance(0.)
                    .on_change(move |e| tx.set(e.translation.0)),
            )
            .on_pointer(move |p| {
                if p.kind == Pen {
                    points.borrow_mut().push(p.x - x.get())
                }
            }),
    );
    let i = target(&initial);
    let pen = |phase, t| PointerEvent::new(1, Pen, phase, 64., 8., t);
    ports
        .pointer(
            k,
            i,
            vec![
                pt(Down, 0, 0.),
                pen(Down, 1.),
                pt(Move, 2, 12.),
                pen(Move, 3.),
                pt(Move, 4, 20.),
                pen(Up, 5.),
                pt(Up, 6, 20.),
            ],
        )
        .unwrap();
    assert_eq!(&*positions.borrow(), &[64., 52., 44.]);
    assert!(ports.close(k));
}
