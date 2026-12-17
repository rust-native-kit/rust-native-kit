use rnkit_renderer::Motion;
use rnkit_test::{Change, TestRenderer};
use rust_native::{
    Command, Connections, PressChange, Runtime, WindowMetrics, WindowSource, prelude::*,
};
use std::{cell::RefCell, rc::Rc};

type Ui = Runtime<TestRenderer>;
fn collect(ui: &mut Ui) -> Vec<Motion> {
    ui.renderer_mut()
        .take_changes()
        .into_iter()
        .filter_map(|change| match change {
            Change::Configure(_, hook) => hook.get::<Motion>().copied(),
            _ => None,
        })
        .collect()
}
fn effect(items: &[Motion], p: Property) -> Motion {
    items
        .iter()
        .find(|a| a.property == p)
        .copied()
        .expect("missing channel")
}

#[screen]
fn demo() -> impl View {
    let on = state(|| false);
    let visible = state(|| true);
    col! {
        button("Card").opacity(move||if visible.get(){1.}else{0.3})
            .scale(move||if on.get(){1.15}else{1.})
            .rotation(move||if on.get(){15.}else{0.})
            .animation(Animation::linear().duration_ms(120))
            .animation(Animation::spring().only(Property::Scale))
            .pressed(|s|s.scale(0.92))
            .on_press(move||on.set(!on.get())),
        button("run").on_press(move||{
            animate(Animation::ease_out().duration_ms(500).only(Property::Rotation),||{
                on.set(!on.get());
                visible.set(!visible.get())
            })
        }),
        button("reset").on_press(move||animate(Animation::instant(),||{
            on.set(false);visible.set(true)
        })),
    }
}

#[test]
fn fields_have_independent_curves_and_updates_do_not_animate_the_first_mount() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(demo());
    let card = ui.renderer().buttons("Card").next().unwrap();
    let run = ui.renderer().buttons("run").next().unwrap();
    let reset = ui.renderer().buttons("reset").next().unwrap();
    let initial = collect(&mut ui);
    assert_eq!(initial.len(), 3);
    assert!(initial.iter().all(|m| m.animation.is_instant()));
    ui.take_stats();
    assert!(ui.press(run));
    let first = collect(&mut ui);
    assert_eq!(effect(&first, Property::Rotation).animation.duration(), 500);
    assert_eq!(
        effect(&first, Property::Scale).animation.curve(),
        Curve::Spring
    );
    assert_eq!(effect(&first, Property::Opacity).animation.duration(), 120);
    assert_eq!(ui.take_stats().writes, 3);
    assert!(ui.interaction(card, PressChange::Down));
    let pressed = collect(&mut ui);
    assert_eq!(pressed.len(), 1);
    assert_eq!(pressed[0].target, 0.92);
    assert!(ui.press(reset));
    let reset = collect(&mut ui);
    assert_eq!(reset.len(), 2);
    assert!(reset.iter().all(|m| m.animation.is_instant()));
    assert!(ui.interaction(card, PressChange::Up));
    let release = collect(&mut ui);
    assert_eq!(release.len(), 1);
    assert_eq!(release[0].target, 1.);
    assert_eq!(release[0].animation.curve(), Curve::Spring);
    assert_eq!(ui.take_stats().created, 0);
}

#[test]
fn reduce_motion_finishes_in_flight_fields_and_skips_future_transitions() {
    let mut ui = Runtime::new(TestRenderer::default());
    let receiver = Rc::new(RefCell::new(None));
    let dest = receiver.clone();
    ui.mount_in(
        demo(),
        Some(WindowSource::new(move |send| {
            dest.replace(Some(send));
        })),
    );
    let card = ui.renderer().buttons("Card").next().unwrap();
    collect(&mut ui);
    ui.press(card);
    assert!(collect(&mut ui).iter().all(|m| !m.animation.is_instant()));
    receiver.borrow().as_ref().unwrap()(WindowMetrics {
        reduce_motion: true,
        ..Default::default()
    });
    ui.flush();
    let cut = collect(&mut ui);
    assert_eq!(cut.len(), 2);
    assert!(cut.iter().all(|m| m.animation.is_instant()));
    ui.press(card);
    assert!(collect(&mut ui).iter().all(|m| m.animation.is_instant()));
    receiver.borrow().as_ref().unwrap()(WindowMetrics::default());
    ui.flush();
    assert!(collect(&mut ui).is_empty());
    ui.press(card);
    assert!(
        !effect(&collect(&mut ui), Property::Scale)
            .animation
            .is_instant()
    );
}

#[test]
fn repeated_changes_collapse_and_scalar_defaults_are_finite() {
    #[screen]
    fn panel() -> impl View {
        let size = state(|| 1.);
        col! {
            view().opacity(2.).rotation(f32::NAN).scale(move||size.get()),
            button("coalesce").on_press(move||{
                animate(Animation::spring(),||size.set(0.4));
                animate(Animation::ease_out(),||size.set(1.))
            }),
            button("two").on_press(move||{
                animate(Animation::linear(),||size.set(0.1));
                animate(Animation::ease_out(),||size.set(0.2))
            })
        }
    }
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(panel());
    let initial = collect(&mut ui);
    assert_eq!(effect(&initial, Property::Opacity).target, 1.);
    assert_eq!(effect(&initial, Property::Rotation).target, 0.);
    let coalesce = ui.renderer().buttons("coalesce").next().unwrap();
    let two = ui.renderer().buttons("two").next().unwrap();
    ui.take_stats();
    ui.press(coalesce);
    assert!(collect(&mut ui).is_empty());
    assert_eq!(ui.take_stats().calculations, 1);
    ui.press(two);
    let changes = collect(&mut ui);
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].animation.curve(), Curve::EaseOut);
    assert_eq!(changes[0].target, 0.2);
}

#[test]
fn reconnect_applies_only_settled_targets() {
    let host = Connections::default();
    let (key, items) = host.open(demo());
    let button = items
        .iter()
        .find_map(|c| match c {
            Command::Text(id, label) if label.as_ref() == "run" => Some(*id),
            _ => None,
        })
        .unwrap();
    let read = |commands: Vec<Command>| {
        commands
            .into_iter()
            .filter_map(|c| match c {
                Command::Configure(_, hook) => hook.get::<Motion>().copied(),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let active = read(host.press(key, button).unwrap());
    let (key, items) = host.reconnect(key).unwrap();
    let restored = read(items);
    assert_eq!(active.len(), 3);
    assert_eq!(restored.len(), 3);
    for a in active {
        assert!(!a.animation.is_instant());
        assert_eq!(effect(&restored, a.property), a.settled());
    }
    host.close(key);
}

#[test]
fn stop_reads_the_host_only_when_needed_and_can_cancel_a_repeated_target() {
    #[screen]
    fn panel() -> impl View {
        let x = animatable(-25.);
        col! {
            view().width(1).height(1).offset_x(x).animation(Animation::linear()),
            button("run").on_press(move||x.animate_to(25.).spring().velocity(72.).duration_ms(550).start()),
            button("stop").on_press(move||{x.stop();}),
            button("skip").on_press(move||x.snap_to(25.)),
            button("drag").on_press(move||{let at=x.stop(); x.snap_to(at+2.)})
        }
    }
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(panel());
    let probe = ui
        .renderer_mut()
        .take_changes()
        .into_iter()
        .find_map(|c| match c {
            Change::Configure(_, hook) => hook.get::<rnkit_renderer::MotionProbe>().copied(),
            _ => None,
        })
        .unwrap();
    let run = ui.renderer().buttons("run").next().unwrap();
    let stop = ui.renderer().buttons("stop").next().unwrap();
    let skip = ui.renderer().buttons("skip").next().unwrap();
    let drag = ui.renderer().buttons("drag").next().unwrap();
    let reads = Rc::new(std::cell::Cell::new(0));
    let count = reads.clone();
    let _lease = probe.attach(move || {
        count.set(count.get() + 1);
        Some(5.)
    });
    ui.press(run);
    let started = collect(&mut ui);
    assert_eq!(started[0].target, 25.);
    assert_eq!(started[0].animation.curve(), Curve::Spring);
    assert_eq!(started[0].animation.initial_velocity(), 72.);
    assert_eq!(started[0].animation.duration(), 550);
    assert_eq!(reads.get(), 0);
    ui.press(stop);
    let halted = collect(&mut ui);
    assert_eq!(halted[0].target, 5.);
    assert!(halted[0].animation.is_instant());
    assert_eq!(reads.get(), 1);
    ui.press(run);
    collect(&mut ui);
    ui.press(skip);
    let cancelled = collect(&mut ui);
    assert_eq!(cancelled[0].target, 25.);
    assert!(cancelled[0].animation.is_instant());
    ui.press(skip);
    assert!(collect(&mut ui).is_empty());
    ui.press(drag);
    let dragged = collect(&mut ui);
    assert_eq!(dragged.len(), 1);
    assert_eq!(dragged[0].target, 7.);
    assert_eq!(reads.get(), 2);
}
