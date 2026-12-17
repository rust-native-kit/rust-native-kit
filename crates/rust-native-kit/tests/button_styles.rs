use rnkit_test::{Change, TestRenderer};
use rust_native::{Kind, LiveCounts, Paint, PressChange, Runtime, Stats, prelude::*};
use std::{cell::Cell, rc::Rc};

const BASE: Color = Color::rgb(47, 85, 230);
const HOVER: Color = Color::rgb(32, 64, 212);
const DOWN: Color = Color::rgb(20, 43, 174);
const OFF: Color = Color::rgb(220, 222, 229);
const FOCUS: Color = Color::rgb(248, 202, 68);

fn primary(style: ButtonStyle) -> ButtonStyle {
    style
        .background(BASE)
        .foreground(Color::WHITE)
        .min_width(116)
        .radius(14)
        .pressed(|s| s.background(DOWN))
        .disabled(|s| s.background(OFF).foreground(BASE))
        .hovered(|s| s.background(HOVER))
        .focused(|s| s.foreground(FOCUS))
}

#[screen]
fn palette() -> impl View {
    let enabled = state(|| true);
    col! {
        button("Save").style(primary).style(|s|s.hovered(|v|v.radius(20)))
            .background(FOCUS).enabled(move||enabled.get()),
        button("Toggle").on_press(move||enabled.set(!enabled.get())),
    }
}

#[test]
fn state_overrides_are_per_property_and_restore_after_disable() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(palette());
    let save = ui.renderer().buttons("Save").next().unwrap();
    let toggle = ui.renderer().buttons("Toggle").next().unwrap();
    assert_eq!(
        ui.renderer().controls()[1].kind,
        Kind::StyledButton { observe: true }
    );
    assert_eq!(ui.renderer().controls()[2].kind, Kind::Button);
    let layout = ui.renderer().controls()[1].layout;
    let read = |ui: &Runtime<TestRenderer>| {
        let c = &ui.renderer().controls()[1];
        assert_eq!(c.layout, layout);
        let paint = c.paint.unwrap();
        (
            paint.background.unwrap(),
            paint.foreground.unwrap(),
            paint.radius,
        )
    };
    assert_eq!(read(&ui), (FOCUS, Color::WHITE, 14));
    assert!(ui.interaction(save, PressChange::Focus));
    assert_eq!(read(&ui), (FOCUS, FOCUS, 14));
    assert!(ui.interaction(save, PressChange::Enter));
    assert_eq!(read(&ui), (HOVER, FOCUS, 20));
    assert!(ui.interaction(save, PressChange::Down));
    assert_eq!(read(&ui), (DOWN, FOCUS, 20));
    assert!(ui.press(toggle));
    assert_eq!(read(&ui), (OFF, BASE, 14));
    assert!(!ui.interaction(save, PressChange::Up));
    assert!(!ui.interaction(save, PressChange::Enter));
    assert!(ui.press(toggle));
    assert_eq!(read(&ui), (FOCUS, Color::WHITE, 14));
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[test]
fn changing_one_of_a_thousand_buttons_does_not_run_another_style_or_rebuild() {
    let mut ui = Runtime::new(TestRenderer::default());
    let builds = Rc::new(Cell::new(0));
    let branches = Rc::new(Cell::new(0));
    let mut actions = view();
    for _ in 0..1000 {
        let button = button("Open").style(|s| {
            builds.set(builds.get() + 1);
            s.style(primary).pressed(|p| {
                branches.set(branches.get() + 1);
                p.radius(8)
            })
        });
        actions = actions.child(button);
    }
    ui.mount(actions);
    assert_eq!(ui.renderer().controls().len(), 1001);
    let one = ui.renderer().buttons("Open").nth(542).unwrap();
    ui.take_stats();
    ui.renderer_mut().take_changes();
    assert!(ui.interaction(one, PressChange::Down));
    assert!(ui.interaction(one, PressChange::Down));
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1,
            writes: 1,
            ..Default::default()
        }
    );
    let paint = Paint {
        background: Some(DOWN),
        foreground: Some(Color::WHITE),
        radius: 8,
    };
    assert_eq!(
        ui.renderer_mut().take_changes(),
        [Change::Paint(one, paint)]
    );
    assert_eq!(builds.get(), 1000);
    assert_eq!(branches.get(), 1000);
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[screen]
fn tokens() -> impl View {
    let dark = state(|| false);
    col! {
        button("Dynamic").style(|s|s.background(move||if dark.get(){HOVER}else{BASE})
            .pressed(|v|v.background(DOWN))),
        button("System").style(|s|s.hovered(|v|v.background(BASE))),
        button("Dark").on_press(move||dark.set(!dark.get())),
        text("Label").style(|t|t.foreground(FOCUS)),
        button("Disabled").style(|s|s.disabled(|v|v.foreground(OFF))).enabled(false),
    }
}

#[test]
fn inactive_paint_does_not_subscribe_and_system_values_return_after_hover() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(tokens());
    let dynamic = ui.renderer().buttons("Dynamic").next().unwrap();
    let dark = ui.renderer().buttons("Dark").next().unwrap();
    let system = ui.renderer().buttons("System").next().unwrap();
    ui.interaction(dynamic, PressChange::Down);
    ui.take_stats();
    ui.press(dark);
    assert_eq!(ui.take_stats(), Stats::default());
    ui.interaction(dynamic, PressChange::Up);
    assert_eq!(
        ui.renderer().controls()[1].paint.unwrap().background,
        Some(HOVER)
    );
    ui.interaction(system, PressChange::Enter);
    assert_eq!(
        ui.renderer().controls()[2].paint.unwrap().background,
        Some(BASE)
    );
    ui.interaction(system, PressChange::Leave);
    assert_eq!(ui.renderer().controls()[2].paint, Some(Paint::default()));
    assert_eq!(
        ui.renderer().controls()[4].paint.unwrap().foreground,
        Some(FOCUS)
    );
    assert_eq!(
        ui.renderer().controls()[5].kind,
        Kind::StyledButton { observe: false }
    );
    assert_eq!(
        ui.renderer().controls()[5].paint.unwrap().foreground,
        Some(OFF)
    );
}
