use PressChange::*;
use rnkit_test::{Change, TestRenderer};
use rust_native::{
    Command, Connections, Kind, LiveCounts, PressChange, Runtime, Stats, encode, prelude::*,
};
use std::{cell::RefCell, rc::Rc};

#[component]
fn body() -> impl View {
    row! {text("01"), col! {text("Title"),text("Caption")}}
}

#[screen]
fn cards(reports: Rc<RefCell<Vec<PressState>>>) -> impl View {
    let enabled = state(|| true);
    let clicks = state(|| 0_u32);
    let interaction = state(PressState::default);
    let action = button(body())
        .label(move || format!("Open {}", clicks.get()))
        .on_interaction(move |next| {
            reports.borrow_mut().push(next);
            interaction.set(next);
        })
        .background(move || {
            if interaction.get().pressed {
                Color::rgb(1, 2, 3)
            } else {
                Color::WHITE
            }
        })
        .enabled(move || enabled.get())
        .on_press(move || clicks.inc());
    col! {action,button("Toggle").on_press(move ||enabled.set(!enabled.get()))}
}

#[test]
fn idle_action_adds_no_bindings_and_keeps_its_child() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(button(body()).label("Open").on_press(|| {}));
    let action = ui.renderer().buttons("Open").next().unwrap();
    let controls = ui.renderer().controls();
    assert_eq!(controls[0].kind, Kind::Pressable { observe: false });
    assert_eq!(controls[1].parent, Some(action));
    assert_eq!(ui.live_counts().bindings, 0);
    assert_eq!(ui.live_counts().states, 0);
    assert!(!ui.interaction(action, Down));
    assert!(ui.press(action));
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

fn changes_on(tree: &[rnkit_test::Control], button: rust_native::ViewId) -> rust_native::ViewId {
    tree.iter().find(|c| c.parent == Some(button)).unwrap().id
}

#[test]
fn cancellation_changes_appearance_without_activation_and_updates_preserve_identity() {
    let reports = Rc::new(RefCell::new(vec![]));
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(cards(reports.clone()));
    let action = ui.renderer().buttons("Open 0").next().unwrap();
    let toggle = ui.renderer().buttons("Toggle").next().unwrap();
    let tree = ui.renderer().controls().to_vec();
    ui.renderer_mut().take_changes();
    for event in [Enter, Enter, Focus, Down, Down, Up, Leave, Blur] {
        assert!(ui.interaction(action, event));
    }
    assert_eq!(reports.borrow().len(), 6);
    assert_eq!(
        reports.borrow()[2],
        PressState {
            pressed: true,
            hovered: true,
            focused: true
        }
    );
    assert_eq!(reports.borrow()[5], PressState::default());
    assert_eq!(ui.renderer().controls(), tree);
    let changes = ui.renderer_mut().take_changes();
    assert_eq!(changes.len(), 2);
    assert!(
        changes
            .iter()
            // The background lies on a surface inside the button.
            .all(|m| matches!(m, Change::Paint(id, _) if *id == changes_on(&tree, action)))
    );
    ui.take_stats();
    assert!(ui.press(action));
    assert_eq!(
        ui.renderer_mut().take_changes(),
        [Change::Text(action, "Open 1".into())]
    );
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1,
            writes: 1,
            ..Default::default()
        }
    );
    assert_eq!(ui.renderer().labels(), ["01", "Title", "Caption"]);
    assert!(ui.interaction(action, Down));
    assert!(ui.press(toggle));
    assert_eq!(reports.borrow().last(), Some(&PressState::default()));
    assert!(!ui.press(action) && !ui.interaction(action, Focus));
    assert!(ui.press(toggle) && ui.press(action));
    assert_eq!(ui.renderer().buttons("Open 2").next(), Some(action));
    ui.unmount();
    assert!(!ui.press(action) && !ui.interaction(action, Down));
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[test]
fn reconnect_drops_transient_state_and_rejects_the_previous_host() {
    let hosts = Connections::default();
    let reports = Rc::new(RefCell::new(vec![]));
    let (first, initial) = hosts.open(cards(reports.clone()));
    let create = initial
        .iter()
        .find(|op| {
            matches!(
                op,
                Command::Create(_, _, Kind::Pressable { observe: true }, _)
            )
        })
        .unwrap();
    let id = create.id();
    let bytes = encode(std::slice::from_ref(create));
    assert_eq!(bytes.len(), 25);
    assert_eq!((bytes[0], bytes[21]), (14, 1));
    assert_eq!(hosts.interaction(first, id, Down).unwrap().len(), 1);
    let (second, snapshot) = hosts.reconnect(first).unwrap();
    // Hooks are equal only to themselves, and the faint look is one.
    assert_eq!(format!("{snapshot:?}"), format!("{initial:?}"));
    assert_eq!(reports.borrow().last(), Some(&PressState::default()));
    assert!(hosts.interaction(first, id, Down).is_none());
    assert!(hosts.press(first, id).is_none());
    assert_eq!(
        hosts.press(second, id).unwrap(),
        [Command::Text(id, "Open 1".into())]
    );
    assert!(hosts.close(second));
}

#[component]
fn editor() -> impl View {
    col! {text_field()}
}

#[test]
fn nested_input_is_rejected_even_through_component_scopes() {
    let mut ui = Runtime::new(TestRenderer::default());
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        ui.mount(button(stack! {editor()}).label("Parent"));
    }));
    assert!(result.is_err());
    assert_eq!(ui.live_counts(), LiveCounts::default());
    assert!(ui.renderer().controls().is_empty());
}

#[screen]
fn timed_button(hits: Rc<std::cell::Cell<u32>>) -> impl View {
    rust_native::press_motion(button("run"), 0.94, 30, move || hits.set(hits.get() + 1))
}

#[test]
fn timed_activation_coalesces_short_taps_and_respects_motion_settings() {
    use rust_native::{WindowMetrics, WindowSource, dispatch};
    use std::{
        cell::Cell,
        thread,
        time::{Duration, Instant},
    };
    let wake = thread::current();
    dispatch::install(move || {
        wake.unpark();
        true
    });
    let hits = Rc::new(Cell::new(0));
    let mount = |reduced| {
        let mut ui = Runtime::new(TestRenderer::default());
        ui.mount_in(
            timed_button(hits.clone()),
            Some(WindowSource::new(move |send| {
                send(WindowMetrics {
                    reduce_motion: reduced,
                    ..Default::default()
                });
            })),
        );
        let id = ui.renderer().buttons("run").next().unwrap();
        (ui, id)
    };
    let (mut ui, id) = mount(false);
    let settle = |ui: &mut Runtime<TestRenderer>| {
        let stop = Instant::now() + Duration::from_millis(90);
        while Instant::now() < stop {
            dispatch::drain();
            ui.flush();
            thread::park_timeout(Duration::from_millis(2));
        }
    };
    for _ in 0..2 {
        assert!(ui.interaction(id, Down));
        assert!(ui.interaction(id, Up));
        assert!(ui.press(id));
    }
    assert_eq!(hits.get(), 0);
    settle(&mut ui);
    assert_eq!(hits.get(), 1);
    ui.interaction(id, Down);
    settle(&mut ui);
    ui.interaction(id, Up);
    ui.press(id);
    assert_eq!(hits.get(), 2);
    ui.interaction(id, Down);
    ui.interaction(id, Up);
    settle(&mut ui);
    assert_eq!(hits.get(), 2);
    let (mut quiet, key) = mount(true);
    quiet.interaction(key, Down);
    quiet.interaction(key, Up);
    quiet.press(key);
    assert_eq!(hits.get(), 3);
}
