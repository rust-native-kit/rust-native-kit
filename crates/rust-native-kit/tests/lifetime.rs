use rnkit_test::{Change, TestRenderer};
use rust_native::{LiveCounts, Runtime, Stats, prelude::*};
use std::{
    cell::{Cell, RefCell},
    panic::{AssertUnwindSafe, catch_unwind},
    rc::Rc,
};

#[screen]
fn choose_label() -> impl View {
    let left = state(|| String::from("same"));
    let right = state(|| String::from("same"));
    let first = state(|| true);
    col! {
        button("swap").on_press(move || first.update(|f| *f = !*f)),
        button("left").on_press(move || left.update(|s|s.push('L'))),
        button("right").on_press(move || right.set("R".into())),
        text(move || if first.get() {left.get()} else {right.get()}),
    }
}

#[test]
fn equal_output_reconnects_dependencies_without_a_host_write() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(choose_label());
    let swap = ui.renderer().buttons("swap").next().unwrap();
    let left = ui.renderer().buttons("left").next().unwrap();
    let right = ui.renderer().buttons("right").next().unwrap();
    ui.take_stats();
    ui.renderer_mut().take_changes();
    assert!(ui.press(swap));
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1,
            ..Default::default()
        }
    );
    assert_eq!(ui.live_counts().subscriptions, 2);
    assert!(ui.press(left));
    assert_eq!(ui.take_stats(), Stats::default());
    assert!(ui.renderer_mut().take_changes().is_empty());
    assert!(ui.press(right));
    assert_eq!(ui.renderer().labels(), ["R"]);
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1,
            writes: 1,
            ..Default::default()
        }
    );
    assert!(ui.press(swap));
    assert_eq!(ui.renderer().labels(), ["sameL"]);
}

#[component]
fn detail(shared: State<String>, calls: Rc<Cell<usize>>) -> impl View {
    calls.set(calls.get() + 1);
    text(move || shared.with(|s| s.len().to_string()))
}

#[screen]
fn edit(calls: Rc<Cell<usize>>) -> impl View {
    calls.set(calls.get() + 1);
    let value = state(String::new);
    col! {
        detail(value,calls),
        button(move || if value.with(String::is_empty) {"write"} else {"done"})
            .enabled(move || value.with(String::is_empty))
            .disabled(|s| s)
            .on_press(move || value.set("abc".into())),
        button("reset").on_press(move || value.update(String::clear)),
    }
}

#[test]
fn non_copy_values_share_a_handle_and_disabled_buttons_ignore_input() {
    let mut ui = Runtime::new(TestRenderer::default());
    let calls = Rc::<Cell<usize>>::default();
    let view = edit(calls.clone());
    assert_eq!(calls.get(), 0);
    ui.mount(view);
    let write = ui.renderer().buttons("write").next().unwrap();
    let reset = ui.renderer().buttons("reset").next().unwrap();
    assert_eq!(ui.live_counts().states, 1);
    assert_eq!(ui.live_counts().subscriptions, 3);
    ui.renderer_mut().take_changes();
    assert!(ui.press(write));
    assert_eq!(ui.renderer().buttons("done").next(), Some(write));
    assert_eq!(ui.renderer().labels(), ["3"]);
    assert!(
        ui.renderer_mut()
            .take_changes()
            .contains(&Change::Enabled(write, false))
    );
    assert!(!ui.press(write));
    assert!(ui.press(reset));
    assert_eq!(ui.renderer().labels(), ["0"]);
    assert!(ui.press(write));
    assert_eq!(calls.get(), 2);
}

type Log = Rc<RefCell<Vec<&'static str>>>;

#[component]
fn child(log: Log, slot: Rc<Cell<Option<State<i32>>>>) -> impl View {
    let count = state(|| 1);
    slot.set(Some(count));
    let appeared = log.clone();
    on_appear(move || {
        appeared.borrow_mut().push("appear");
        count.inc();
    });
    let earlier = log.clone();
    on_dispose(move || earlier.borrow_mut().push("first"));
    on_dispose(move || {
        assert_eq!(count.get(), 2);
        log.borrow_mut().push("last");
    });
    text(move || count.get().to_string())
}

#[screen]
fn parent(log: Log, slot: Rc<Cell<Option<State<i32>>>>) -> impl View {
    let disposed = log.clone();
    on_dispose(move || disposed.borrow_mut().push("parent"));
    child(log, slot)
}

#[test]
fn disposal_runs_once_and_stale_state_cannot_write_to_a_reused_slot() {
    let log = Log::default();
    let slot = Rc::new(Cell::new(None));
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(parent(log.clone(), slot.clone()));
    let old = slot.get().unwrap();
    assert_eq!(ui.renderer().labels(), ["2"]);
    ui.unmount();
    ui.unmount();
    assert_eq!(
        log.borrow().as_slice(),
        ["appear", "last", "first", "parent"]
    );
    assert!(!old.is_alive());
    ui.mount(parent(log.clone(), slot.clone()));
    assert_eq!(old.try_set(99), Err(99));
    assert_eq!(old.try_with(|n| *n), None);
    let new = slot.get().unwrap();
    assert_eq!(new.get(), 2);
    drop(ui);
    assert!(!new.is_alive());
    assert_eq!(log.borrow().len(), 8);
}

#[component]
fn failing() -> impl View {
    let n = state(|| 0);
    text(move || {
        n.inc();
        String::new()
    })
}

#[test]
fn failed_build_rolls_back_partial_tree_and_restores_tracking() {
    let mut ui = Runtime::new(TestRenderer::default());
    let failed = catch_unwind(AssertUnwindSafe(|| {
        ui.mount(col! {text("before"),failing()})
    }));
    assert!(failed.is_err());
    assert!(ui.renderer().controls().is_empty());
    assert_eq!(ui.live_counts(), LiveCounts::default());
    ui.mount(choose_label());
    let left = ui.renderer().buttons("left").next().unwrap();
    assert!(ui.press(left));
    assert_eq!(ui.renderer().labels(), ["sameL"]);
}

#[test]
fn unwinding_a_batch_does_not_suppress_future_events() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(choose_label());
    let left = ui.renderer().buttons("left").next().unwrap();
    let result = catch_unwind(AssertUnwindSafe(|| {
        ui.batch(|ui| {
            ui.press(left);
            panic!("abort batch")
        })
    }));
    assert!(result.is_err());
    assert!(ui.press(left));
    assert_eq!(ui.renderer().labels(), ["sameLL"]);
}
