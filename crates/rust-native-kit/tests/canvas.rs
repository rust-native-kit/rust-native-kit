#![cfg(feature = "canvas")]
use rnkit_test::TestRenderer;
use rust_native::{Command, Connections, Kind, Runtime, prelude::*};
use std::{cell::Cell, rc::Rc};

fn point(phase: PointerPhase, x: f32) -> PointerEvent {
    PointerEvent::new(1, PointerKind::Pen, phase, x, 42., x as f64)
}

#[screen]
fn scribble(inputs: Rc<Cell<usize>>, paints: Rc<Cell<usize>>) -> impl View {
    let sum = state(|| 0_u32);
    let nav = navigation();
    col! {
        canvas().dimensions(128,70).alt("Ink")
            .draw(move|ctx|{
                paints.set(paints.get()+1);
                ctx.fill_circle(sum.get() as f32,10.,6.,Color::WHITE)
            })
            .on_pointer(move|event|{
                inputs.set(inputs.get()+1);
                if event.phase==PointerPhase::Cancel{sum.set(0)}else{sum.inc()}
            }),
        text(move||sum.get().to_string()),
        button("open").on_press(move||nav.present(sheet(overlay()))),
    }
}

#[screen]
fn overlay() -> impl View {
    text("front")
}

#[test]
fn coalesced_input_draws_once_and_obscured_controls_cannot_receive_pointer_samples() {
    let count = Rc::new(Cell::new(0));
    let paints = Rc::new(Cell::new(0));
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(scribble(count.clone(), paints.clone()));
    let control = ui
        .renderer()
        .controls()
        .iter()
        .find(|c| matches!(&c.kind, Kind::Native(_)))
        .unwrap();
    let canvas = control.id;
    let Kind::Native(hook) = &control.kind else {
        unreachable!()
    };
    let surface = hook.get::<rnkit_canvas::Surface>().unwrap();
    assert!(surface.interactive);
    assert_eq!((surface.width, surface.height), (128, 70));
    assert_eq!(paints.get(), 1);
    let batch = (0..1024)
        .map(|i| {
            point(
                if i == 0 {
                    PointerPhase::Down
                } else {
                    PointerPhase::Move
                },
                i as f32,
            )
        })
        .collect::<Vec<_>>();
    assert!(ui.pointer(canvas, batch));
    assert_eq!(count.get(), 1024);
    assert_eq!(paints.get(), 2);
    assert_eq!(ui.renderer().labels(), ["1024"]);
    let open = ui.renderer().buttons("open").next().unwrap();
    assert!(ui.press(open));
    assert_eq!(count.get(), 1025);
    assert!(!ui.pointer(canvas, point(PointerPhase::Down, 0.)));
    assert!(ui.dismiss(ui.active_presentation().unwrap()));
    assert!(!ui.pointer(canvas, point(PointerPhase::Up, 1025.)));
    assert_eq!(ui.renderer().labels(), ["0"]);
    ui.unmount();
    assert!(!ui.pointer(canvas, point(PointerPhase::Down, 1.)));
    assert_eq!(count.get(), 1025);
}
#[test]
fn reconnect_drops_contacts_and_replays_only_the_current_scene() {
    let ports = Connections::default();
    let count = Rc::new(Cell::new(0));
    let (key, commands) = ports.open(scribble(count.clone(), Rc::default()));
    let id = commands
        .iter()
        .find(|item| matches!(item, Command::Create(_, _, Kind::Native(_), _)))
        .unwrap()
        .id();
    assert!(
        ports
            .pointer(key, id, point(PointerPhase::Down, 0.))
            .is_some()
    );
    let (next, snapshot) = ports.reconnect(key).unwrap();
    assert_eq!(snapshot.iter().filter(|c|matches!(c,Command::Configure(_,hook) if hook.get::<rnkit_canvas::Scene>().is_some())).count(),1);
    assert_eq!(count.get(), 2);
    assert!(
        ports
            .pointer(key, id, point(PointerPhase::Down, 1.))
            .is_none()
    );
    assert!(
        ports
            .pointer(next, id, point(PointerPhase::Move, 1.))
            .is_none()
    );
    assert!(
        ports
            .pointer(next, id, point(PointerPhase::Down, 2.))
            .is_some()
    );
    assert_eq!(count.get(), 3);
    assert!(ports.close(next));
    assert_eq!(
        count.get(),
        4,
        "one cancellation for the last active stroke"
    );
    assert!(!ports.close(next));
    assert_eq!(count.get(), 4);
}

#[test]
fn equivalent_drawings_produce_no_native_commands() {
    let ports = Connections::default();
    let (key, commands) = ports.open(static_drawing());
    let id = commands
        .iter()
        .find(|item| matches!(item, Command::Create(_, _, Kind::Native(_), _)))
        .unwrap()
        .id();
    assert!(
        ports
            .pointer(key, id, point(PointerPhase::Down, 0.))
            .unwrap()
            .is_empty()
    );
    assert!(ports.close(key));
}
#[screen]
fn static_drawing() -> impl View {
    let flag = state(|| false);
    canvas()
        .draw(move |d| {
            let _ = flag.get();
            d.stroke(Color::WHITE, 2., |p| {
                p.move_to(4., 4.);
                p.cubic_to(1., 2., 3., 4., 5., 6.);
            });
        })
        .on_pointer(move |_| flag.set(true))
}
