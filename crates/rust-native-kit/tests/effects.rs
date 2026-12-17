use rnkit_test::TestRenderer;
use rust_native::{Runtime, ViewId, prelude::*};
use std::{
    cell::{Cell, RefCell},
    panic::{AssertUnwindSafe, catch_unwind},
    rc::Rc,
};

type Ui = Runtime<TestRenderer>;
type Logs = Rc<RefCell<Vec<String>>>;
fn button_id(ui: &Ui, name: &str) -> ViewId {
    ui.renderer().buttons(name).next().unwrap()
}

#[screen]
fn example(log: Logs) -> impl View {
    let left = state(|| 1);
    let right = state(|| 2);
    let choice = state(|| true);
    let note = state(|| 0);
    let appear = log.clone();
    on_appear(move || {
        appear.borrow_mut().push("attached".to_owned());
        left.inc();
    });
    let dispose = log.clone();
    on_dispose(move || dispose.borrow_mut().push(format!("dispose {}", left.get())));
    let trace = log.clone();
    effect(move || {
        assert!(updater().is_alive());
        let active = if choice.get() {
            left.get()
        } else {
            right.get()
        };
        let hidden = untracked(move || note.get());
        trace.borrow_mut().push(format!("effect {active} {hidden}"));
        let cleanup = trace.clone();
        move || {
            cleanup
                .borrow_mut()
                .push(format!("clean {active} {}", note.get()))
        }
    });
    col! {
        text(move||{
            let value=left.get();
            log.borrow_mut().push(format!("render {value}"));
            value.to_string()
        }),
        button("increment").on_press(move||{left.inc();left.inc();}),
        button("right").on_press(move||right.inc()),
        button("switch").on_press(move||choice.set(false)),
        button("note").on_press(move||note.inc())
    }
}

#[test]
fn commit_then_evaluate_once_and_clean_up_before_rerun_or_disposal() {
    let log = Logs::default();
    let mut ui = Ui::new(TestRenderer::default());
    ui.mount(example(log.clone()));
    assert_eq!(
        log.take(),
        ["render 1", "attached", "render 2", "effect 2 0"]
    );
    assert_eq!(ui.live_counts().subscriptions, 3);
    let next = button_id(&ui, "increment");
    let note = button_id(&ui, "note");
    let switch = button_id(&ui, "switch");
    let other = button_id(&ui, "right");
    ui.batch(|ui| {
        ui.press(next);
        ui.press(note);
        ui.press(next);
        ui.press(other);
    });
    assert_eq!(log.take(), ["render 6", "clean 2 1", "effect 6 1"]);
    ui.press(note);
    ui.press(other);
    assert!(log.take().is_empty());
    ui.press(switch);
    assert_eq!(log.take(), ["clean 6 2", "effect 4 2"]);
    ui.press(next);
    assert_eq!(log.take(), ["render 8"]);
    ui.press(other);
    assert_eq!(log.take(), ["clean 4 2", "effect 5 2"]);
    ui.unmount();
    ui.unmount();
    assert_eq!(log.take(), ["clean 5 2", "dispose 8"]);
    assert_eq!(ui.live_counts(), Default::default());
}

#[test]
fn a_queued_effect_of_an_outgoing_scope_is_discarded() {
    #[screen]
    fn screen(log: Logs) -> impl View {
        let enabled = state(|| true);
        let value = state(|| 0u32);
        col! {
            button("replace").on_press(move||{value.inc();enabled.set(false);}),
            when(move||enabled.get(),move||{
                let local=state(||"active");
                let calls=log.clone();
                effect(move||{
                    let before=value.get();
                    let calls=calls.clone();
                    calls.borrow_mut().push(format!("observe {before}"));
                    move||calls.borrow_mut().push(format!("{} {before}",local.get()))
                });
                text("inside")
            })
        }
    }
    let log = Logs::default();
    let mut ui = Ui::new(TestRenderer::default());
    ui.mount(screen(log.clone()));
    let button = button_id(&ui, "replace");
    ui.press(button);
    assert_eq!(log.take(), ["observe 0", "active 0"]);
    assert_eq!(ui.live_counts().subscriptions, 1);
    assert_eq!(ui.live_counts().pending, 0);
    ui.unmount();
    assert!(log.take().is_empty());
}

#[test]
fn writes_from_effects_settle_and_an_equal_value_does_not_subscribe() {
    #[screen]
    fn screen(runs: Rc<Cell<u32>>) -> impl View {
        let active = state(|| 0);
        let output = state(|| 0);
        effect(move || {
            runs.set(runs.get() + 1);
            let next = active.get();
            active.set_if_changed(next.clamp(3, 5));
            output.set_if_changed(next * 2);
        });
        col! {
            text(move||output.get().to_string()),
            button("increment").on_press(move||active.set(11)),
            button("manual").on_press(move||output.set(99))
        }
    }
    let mut ui = Ui::new(TestRenderer::default());
    let runs = Rc::new(Cell::new(0));
    ui.mount(screen(runs.clone()));
    assert_eq!(runs.get(), 2);
    assert_eq!(ui.renderer().labels(), ["6"]);
    let button = button_id(&ui, "increment");
    ui.press(button);
    assert_eq!(runs.get(), 4);
    assert_eq!(ui.renderer().labels(), ["10"]);
    let button = button_id(&ui, "manual");
    ui.press(button);
    assert_eq!(ui.renderer().labels(), ["99"]);
    assert_eq!(runs.get(), 4);
}

#[test]
fn cycle_is_diagnosed_without_hanging_or_leaking_the_failed_mount() {
    #[screen]
    fn cycle() -> impl View {
        let a = state(|| 0);
        let b = state(|| 0);
        effect(move || b.set(a.get()));
        effect(move || a.set(b.get()));
        text("bad")
    }
    let mut ui = Ui::new(TestRenderer::default());
    let error = catch_unwind(AssertUnwindSafe(|| ui.mount(cycle()))).unwrap_err();
    let message = error.downcast::<String>().unwrap();
    assert!(
        message.contains("reactive cycle")
            && message.contains("effects.rs:")
            && message.contains("cycle"),
        "{message}"
    );
    assert_eq!(ui.live_counts(), Default::default());
    ui.mount(text("recovered"));
    assert_eq!(ui.renderer().labels(), ["recovered"]);
}

#[test]
fn untracked_does_not_let_a_property_write() {
    #[screen]
    fn invalid() -> impl View {
        let value = state(|| 0);
        text(move || {
            untracked(|| {
                value.inc();
                "invalid"
            })
        })
    }
    let mut ui = Ui::new(TestRenderer::default());
    assert!(catch_unwind(AssertUnwindSafe(|| ui.mount(invalid()))).is_err());
    assert_eq!(ui.live_counts(), Default::default());
}
