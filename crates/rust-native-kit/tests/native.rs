//! What every platform adapter can rely on when it opens a hook.
use rnkit_test::{Change, TestRenderer};
use rust_native::{Command, Connections, Hook, Kind, Native, NativeHook, Runtime, prelude::*};

/// Stands in for the closure types that an adapter puts in a hook.
struct Label(&'static str);

fn names(hooks: &[Hook]) -> Vec<&'static str> {
    hooks
        .iter()
        .map(|hook| hook.get::<Label>().expect("a label").0)
        .collect()
}

fn with(mut view: impl SizeExt, name: &'static str) -> impl SizeExt {
    let hook = NativeHook::Once(Hook::new(Label(name)));
    view.attributes().native.push(hook);
    view
}

#[screen]
fn home() -> impl View {
    let count = state(|| 0);
    let column = col! {
        with(with(text(move || count.get().to_string()), "first"), "second").min_width(20),
        with(button("Add").on_press(move || count.inc()).enabled(true), "button"),
        with(Native::new(Hook::new(Label("create"))), "native").min_height(30),
    };
    with(column, "column")
}

#[test]
fn a_hook_follows_the_first_properties_and_precedes_the_children() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(home());
    let order: Vec<_> = ui
        .renderer_mut()
        .take_changes()
        .into_iter()
        .map(|change| match change {
            Change::Create(_, _, Kind::Native(create), layout) => {
                assert_eq!(layout.min_height, 30);
                format!("create {}", create.get::<Label>().unwrap().0)
            }
            Change::Create(_, _, kind, _) => format!("create {kind:?}"),
            Change::Configure(_, hook) => format!("hook {}", hook.get::<Label>().unwrap().0),
            Change::Text(_, value) => format!("text {value}"),
            Change::Enabled(_, value) => format!("enabled {value}"),
            other => format!("{other:?}"),
        })
        .collect();
    assert_eq!(
        order,
        [
            "create Stack(Vertical)",
            "hook column",
            "create Text",
            "text 0",
            "hook first",
            "hook second",
            "create Button",
            "text Add",
            "enabled true",
            "hook button",
            "create create",
            "hook native",
        ]
    );
    let controls = ui.renderer().controls();
    assert_eq!(names(&controls[1].hooks), ["first", "second"]);
    // A hook of another adapter does not open.
    assert!(controls[0].hooks[0].get::<String>().is_none());
}

#[test]
fn a_hook_runs_once_and_not_again_when_state_changes() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(home());
    ui.renderer_mut().take_changes();
    let add = ui.renderer().buttons("Add").next().unwrap();
    assert!(ui.press(add));
    let changes = ui.renderer_mut().take_changes();
    assert_eq!(changes.len(), 1);
    assert!(matches!(&changes[0], Change::Text(_, value) if value == "1"));
}

#[test]
fn a_new_set_of_platform_objects_gets_the_hooks_again() {
    let windows = Connections::default();
    let (key, first) = windows.open(home());
    let hooks = |commands: &[Command]| -> Vec<(u64, &'static str)> {
        commands
            .iter()
            .filter_map(|command| match command {
                Command::Configure(id, hook) => Some((*id, hook.get::<Label>()?.0)),
                Command::Create(id, _, Kind::Native(create), _) => {
                    Some((*id, create.get::<Label>()?.0))
                }
                _ => None,
            })
            .collect()
    };
    let expected = [
        (2, "column"),
        (3, "first"),
        (3, "second"),
        // The text binding of view 3 took generation 4.
        (5, "button"),
        (6, "create"),
        (6, "native"),
    ];
    assert_eq!(hooks(&first), expected);
    assert_eq!(windows.press(key, 5).map(|c| hooks(&c)), Some(Vec::new()));
    // As after a rotation on Android: the same closures, for new views.
    let (_, again) = windows.reconnect(key).unwrap();
    assert_eq!(hooks(&again), expected);
    // The new label has the current text before a closure sees it.
    let text = again
        .iter()
        .position(|c| *c == Command::Text(3, "1".into()));
    let configure = again
        .iter()
        .position(|c| matches!(c, Command::Configure(3, _)));
    assert!(text.unwrap() < configure.unwrap());
}

#[test]
#[should_panic(expected = "needs a host that creates views in Rust")]
fn a_hook_cannot_be_sent_to_another_language() {
    let windows = Connections::default();
    let (_, commands) = windows.open(home());
    rust_native::encode(&commands);
}

type Slot = std::rc::Rc<std::cell::RefCell<Option<(Updater, State<i32>)>>>;

#[screen]
fn outside(slot: Slot) -> impl View {
    let count = state(|| 0);
    slot.replace(Some((updater(), count)));
    text(move || count.get().to_string())
}

#[test]
fn a_change_from_outside_an_event_reaches_the_screen() {
    let slot = Slot::default();
    let host = rust_native::Host::new(|_| TestRenderer::default());
    host.mount(outside(slot.clone()));
    let (update, count) = slot.take().unwrap();
    let labels = || host.with_runtime(|ui| ui.renderer().labels().join(","));
    // A bare write waits for the next event of the window.
    count.set(1);
    assert_eq!(labels(), "0");
    assert_eq!(update.run(|| count.set(2)), Some(()));
    assert_eq!(labels(), "2");
    // Inside an event the screen follows when the event ends.
    host.with_runtime(|ui| {
        update.run(|| count.set(3));
        assert_eq!(ui.renderer().labels(), ["2"]);
        ui.flush();
    });
    assert_eq!(labels(), "3");
    assert_eq!(update.run(|| 7), Some(7));
    // A listener that fires after its screen is gone changes nothing.
    host.close();
    assert_eq!(update.run(|| count.set(4)), None);
}

#[test]
fn a_host_behind_commands_is_told_which_window_changed() {
    use std::{cell::RefCell, rc::Rc};
    let slot = Slot::default();
    let woken = Rc::new(RefCell::new(Vec::new()));
    let windows = Connections::default();
    let log = woken.clone();
    let (key, _) = windows.open_waking(outside(slot.clone()), move |key| {
        log.borrow_mut().push(key);
    });
    let (update, count) = slot.take().unwrap();
    update.run(|| count.set(5));
    assert_eq!(*woken.borrow(), [key]);
    let changed = windows.flush(key).unwrap();
    assert!(matches!(&changed[..], [Command::Text(_, value)] if &**value == "5"));
    assert_eq!(windows.flush(key), Some(Vec::new()));
    // The window keeps its updater under a new key.
    let (next, _) = windows.reconnect(key).unwrap();
    update.run(|| count.set(6));
    assert_eq!(*woken.borrow(), [key, next]);
    assert_eq!(windows.flush(key), None);
    assert_eq!(windows.flush(next).map(|c| c.len()), Some(1));
    assert!(windows.close(next));
    assert_eq!(update.run(|| count.set(7)), None);
    assert_eq!(woken.borrow().len(), 2);
}

/// What an adapter puts in a hook that follows state: the value to write.
struct Level(u32);

#[screen]
fn follows() -> impl View {
    let level = state(|| 1u32);
    let other = state(|| 0);
    let mut label = text("level");
    let hooks = &mut label.attributes().native;
    hooks.push(NativeHook::Once(Hook::new(Level(0))));
    // Halves, so that two states give one value.
    hooks.push(NativeHook::bound(
        move || level.get() / 2,
        |value| Hook::new(Level(*value)),
    ));
    col! {
        label,
        button("Up").on_press(move || level.inc()),
        button("Other").on_press(move || other.inc()),
    }
}

#[test]
fn a_bound_hook_follows_state_in_its_own_slot() {
    let windows = Connections::default();
    let (key, first) = windows.open(follows());
    let levels = |commands: &[Command]| -> Vec<u32> {
        commands
            .iter()
            .filter_map(|command| match command {
                Command::Configure(3, hook) => Some(hook.get::<Level>()?.0),
                _ => None,
            })
            .collect()
    };
    assert_eq!(levels(&first), [0, 0]);
    let up = first
        .iter()
        .find_map(|command| match command {
            Command::Text(id, value) if &**value == "Up" => Some(*id),
            _ => None,
        })
        .unwrap();
    // 1 to 2: the value becomes 1, and the hook is applied again.
    assert_eq!(levels(&windows.press(key, up).unwrap()), [1]);
    // 2 to 3: the same value, nothing to apply. Another state: nothing either.
    assert_eq!(windows.press(key, up).unwrap(), []);
    assert_eq!(windows.press(key, up + 1).unwrap(), []);
    assert_eq!(levels(&windows.press(key, up).unwrap()), [2]);
    // New views get the hook of each slot as it is now, not its history.
    let (_, again) = windows.reconnect(key).unwrap();
    assert_eq!(levels(&again), [0, 2]);
}
