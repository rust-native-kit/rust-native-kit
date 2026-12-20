use rnkit_test::TestRenderer;
use rust_native::{Runtime, ViewId, prelude::*};
use std::{cell::Cell, rc::Rc};

type App = Runtime<TestRenderer>;

#[cfg(any(target_os = "macos", windows))]
#[test]
fn platform_sidebar_uses_system_width_and_tracks_native_dismissal() {
    use rnkit_platform::DrawerInput;

    #[screen]
    fn home() -> impl View {
        let open = state(|| false);
        let menu = button("Menu item").on_press(move || open.set(false));
        let page = button("Show").on_press(move || open.set(true));
        drawer(open, menu, page)
    }

    fn sidebar(ui: &App) -> (ViewId, DrawerInput) {
        ui.renderer()
            .controls()
            .iter()
            .find_map(|c| {
                c.hooks
                    .iter()
                    .find_map(|hook| hook.get::<DrawerInput>().map(|value| (c.id, *value)))
            })
            .unwrap()
    }

    let mut ui = App::new(TestRenderer::default());
    ui.mount(home());
    let (root, initial) = sidebar(&ui);
    let children = [id(&ui, "Menu item"), id(&ui, "Show")];
    let state = |open| DrawerInput::Sidebar { open, width: None };
    assert_eq!(initial, state(false));
    assert!(ui.press(children[1]));
    assert_eq!(sidebar(&ui), (root, state(true)));
    assert!(ui.press(root));
    assert_eq!(sidebar(&ui), (root, state(false)));
    assert!(ui.press(children[1]));
    assert!(ui.press(children[0]));
    assert_eq!(sidebar(&ui), (root, state(false)));
    assert_eq!(children, [id(&ui, "Menu item"), id(&ui, "Show")]);
}

#[screen]
fn sample(rail: u16, edge: u16, swipe: bool, changes: Rc<Cell<i32>>) -> impl View {
    let open = state(|| false);
    let menu = button("Menu item").on_press(move || open.set(false));
    let page = button("Show").on_press(move || open.set(true));
    drawer(open, menu, page)
        .mode(DrawerMode::Reveal)
        .rail_width(rail)
        .width(200)
        .duration_ms(0)
        .edge_width(edge)
        .swipe_enabled(swipe)
        .dismiss_label("Dismiss")
        .on_open_change(move |value| changes.set(changes.get() + if value { 1 } else { -1 }))
}

fn id(ui: &App, label: &str) -> ViewId {
    ui.renderer().buttons(label).next().unwrap()
}
fn is_open(ui: &App) -> bool {
    ui.renderer().buttons("Dismiss").next().is_some()
}
fn input(ui: &mut App, phase: PointerPhase, ms: u32, x: f32, y: f32) {
    let root = ui.renderer().controls()[0].id;
    assert!(ui.pointer(
        root,
        PointerEvent::new(1, PointerKind::Touch, phase, x, y, ms.into())
    ));
}

#[test]
fn toggling_keeps_both_children_and_back_closes_once() {
    for rail in [0, 78] {
        let changes = Rc::new(Cell::new(0));
        let mut ui = App::new(TestRenderer::default());
        ui.mount(sample(rail, 0, false, changes.clone()));
        let ids = [id(&ui, "Menu item"), id(&ui, "Show")];
        assert!(!is_open(&ui));
        assert!(!ui.system_back());
        assert!(ui.press(ids[1]));
        assert!(is_open(&ui));
        assert_eq!(changes.get(), 0);
        assert!(ui.system_back());
        assert!(!ui.system_back());
        assert_eq!(changes.get(), -1);
        assert!(ui.press(ids[1]));
        assert!(ui.press(id(&ui, "Dismiss")));
        assert!(!is_open(&ui));
        assert_eq!(changes.get(), -2);
        assert_eq!(ids, [id(&ui, "Menu item"), id(&ui, "Show")]);
    }
}

#[test]
fn a_pan_tracks_the_finger_and_commits_only_after_release() {
    use PointerPhase::*;
    {
        let changes = Rc::new(Cell::new(0));
        let mut ui = App::new(TestRenderer::default());
        ui.mount(sample(0, 0, true, changes.clone()));
        input(&mut ui, Down, 0, 180., 8.);
        input(&mut ui, Move, 400, 180. + 125., 10.);
        assert!(!is_open(&ui));
        assert!(
            ui.renderer()
                .controls()
                .iter()
                .flat_map(|c| &c.hooks)
                .filter_map(|h| h.get::<rnkit_renderer::Motion>())
                .any(|m| m.property == Property::OffsetX && m.target == 125.)
        );
        input(&mut ui, Up, 600, 180. + 125., 10.);
        assert!(is_open(&ui));
        assert_eq!(changes.get(), 1);
        input(&mut ui, Down, 650, 260., 8.);
        input(&mut ui, Move, 680, 260. - 40., 8.);
        input(&mut ui, Up, 690, 260. - 40., 8.);
        assert!(!is_open(&ui));
        assert_eq!(changes.get(), 0);
    }
}

#[test]
fn ignores_vertical_and_out_of_edge_motion_and_restores_on_cancel() {
    use PointerPhase::*;
    let mut ui = App::new(TestRenderer::default());
    ui.mount(sample(0, 24, true, Default::default()));
    for (x, dy, end) in [
        (80., 0., Up),
        (10., 250., Up),
        (10., 0., Cancel),
        (10., 0., Up),
    ] {
        input(&mut ui, Down, 0, x, 10.);
        input(&mut ui, Move, 130, x + 165., 10. + dy);
        input(&mut ui, end, 160, x + 165., 10. + dy);
        assert_eq!(is_open(&ui), x == 10. && dy == 0. && end == Up);
    }
}
