use rnkit_test::TestRenderer;
use rust_native::{LiveCounts, Runtime, Stats, prelude::*};
use std::{cell::Cell, rc::Rc};

#[model]
struct Room {
    draft: String,
    // Each message is observed separately, without cloning the history.
    messages: Vec<State<String>>,
}

#[component]
fn composer(room_id: u32) -> impl View {
    let room = model_by::<Room>(room_id);
    let first = room.messages.with(|rows| rows[0]);
    row! {
        button("edit").on_press(move || first.update(|s| s.push('!'))),
        button("type").on_press(move || room.draft.set("abc".into())),
        text(move || room.draft.get()),
    }
}

#[screen]
fn history(room_id: u32) -> impl View {
    let room = model_by::<Room>(room_id);
    let first = room.messages.with(|rows| rows[0]);
    let second = room.messages.with(|rows| rows[1]);
    col! {
        text(move || first.get()),
        text(move || second.get()),
        text(move || room.draft.with(|s| s.len().to_string())),
    }
}

#[screen]
fn rooms(saved: Rc<Cell<Option<Room>>>) -> impl View {
    for id in [1u32, 2] {
        let room = model_by::<Room>(id);
        room.messages.set(vec![
            state(|| "hello".to_owned()),
            state(|| "world".to_owned()),
        ]);
    }
    saved.set(Some(model_by::<Room>(1u32)));
    col! { composer(1), history(1), composer(2), history(2) }
}

#[test]
fn only_the_edited_message_or_field_updates_in_its_room_and_window() {
    let slot = Rc::new(Cell::new(None));
    let mut a = Runtime::new(TestRenderer::default());
    let mut b = Runtime::new(TestRenderer::default());
    a.mount(rooms(slot.clone()));
    b.mount(rooms(Rc::new(Cell::new(None))));
    assert_eq!(a.live_counts().states, 8);
    assert_eq!(a.live_counts().bindings, 8);
    a.take_stats();
    b.take_stats();
    let edit = a.renderer().buttons("edit").next().unwrap();
    assert!(a.press(edit));
    assert_eq!(
        a.take_stats(),
        Stats {
            calculations: 1,
            writes: 1,
            ..Default::default()
        }
    );
    let type_in = a.renderer().buttons("type").next().unwrap();
    assert!(a.press(type_in));
    assert_eq!(
        a.take_stats(),
        Stats {
            calculations: 2,
            writes: 2,
            ..Default::default()
        }
    );
    assert_eq!(
        a.renderer().labels(),
        ["abc", "hello!", "world", "3", "", "hello", "world", "0"]
    );
    b.flush();
    assert_eq!(b.take_stats(), Stats::default());
    assert_eq!(
        b.renderer().labels(),
        ["", "hello", "world", "0", "", "hello", "world", "0"]
    );

    let previous = slot.get().unwrap();
    a.mount(rooms(slot));
    assert!(!previous.messages.is_alive());
    assert_eq!(previous.draft.try_set("late".into()), Err("late".into()));
    assert_eq!(a.renderer().labels(), b.renderer().labels());
    a.unmount();
    assert_eq!(a.live_counts(), LiveCounts::default());
}

#[component]
fn shared_title() -> impl View {
    let room = model::<Room>();
    text(move || room.draft.get())
}

#[screen]
fn defaults() -> impl View {
    model::<Room>().draft.set("shared".into());
    model_by::<Room>(()).draft.set("independent".into());
    col! {shared_title(),shared_title()}
}

#[test]
fn the_default_is_shared_and_distinct_from_an_explicit_key() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(defaults());
    assert_eq!(ui.renderer().labels(), ["shared", "shared"]);
    assert_eq!(ui.live_counts().states, 4);
    assert_eq!(ui.live_counts().subscriptions, 2);
}

#[component]
fn temporary_room(id: u32, saved: Rc<Cell<Option<Room>>>) -> impl View {
    let room = scoped_model_by::<Room>(id);
    if let Some(previous) = saved.get() {
        assert_eq!(previous.draft.get(), "persist while shared");
    } else {
        room.draft.set("persist while shared".into());
        saved.set(Some(room));
    }
    text(move || room.draft.get())
}

#[screen]
fn temporary_rooms(saved: Rc<Cell<Option<Room>>>, pin: bool) -> impl View {
    if pin {
        model_by::<Room>(8_u32);
    }
    col! {temporary_room(8,saved.clone()),temporary_room(8,saved)}
}

#[test]
fn a_scoped_model_survives_its_first_consumer_and_releases_with_its_last() {
    for pin in [false, true] {
        let mut ui = Runtime::new(TestRenderer::default());
        let saved = Rc::new(Cell::new(None));
        ui.mount(temporary_rooms(saved.clone(), pin));
        let children: Vec<_> = ui
            .scopes()
            .filter(|s| s.parent.is_some())
            .map(|s| s.id)
            .collect();
        assert_eq!(children.len(), 2);
        assert_eq!(
            ui.renderer().labels(),
            ["persist while shared", "persist while shared"]
        );
        let draft = saved.get().unwrap().draft;
        ui.unmount_scope(children[0]);
        draft.set("updated".to_owned());
        ui.flush();
        assert_eq!(ui.renderer().labels(), ["updated"]);
        ui.unmount_scope(children[1]);
        assert_eq!(draft.is_alive(), pin);
        assert_eq!(ui.live_counts().states, if pin { 2 } else { 0 });
        ui.unmount();
        assert!(!draft.is_alive());
    }
}

#[screen]
fn lookup_on_demand(label: &'static str) -> impl View {
    on_appear(move || model::<Room>().draft.set(label.into()));
    col! {
        text(|| model::<Room>().draft.get()),
        button("change").on_press(|| {
            model::<Room>().draft.update(|d| d.push('!'));
            task(async {
                model::<Room>().draft.update(|d| d.push('?'));
            });
        })
    }
}

#[test]
fn callbacks_bindings_and_tasks_restore_their_original_window() {
    rust_native::dispatch::install(|| true);
    let mut a = Runtime::new(TestRenderer::default());
    let mut b = Runtime::new(TestRenderer::default());
    a.mount(lookup_on_demand("first"));
    b.mount(lookup_on_demand("second"));
    let press = a.renderer().buttons("change").next().unwrap();
    assert!(a.press(press));
    rust_native::dispatch::drain();
    a.flush();
    b.flush();
    assert_eq!(a.renderer().labels(), ["first!?"]);
    assert_eq!(b.renderer().labels(), ["second"]);
    let press = b.renderer().buttons("change").next().unwrap();
    assert!(b.press(press));
    b.mount(lookup_on_demand("third"));
    rust_native::dispatch::drain();
    b.flush();
    assert_eq!(b.renderer().labels(), ["third"]);
    a.unmount();
    b.unmount();
    assert_eq!(a.live_counts(), LiveCounts::default());
    assert_eq!(b.live_counts(), LiveCounts::default());
}

#[test]
fn invalid_scoped_lookup_in_a_callback_never_allocates_model_state() {
    #[screen]
    fn sample() -> impl View {
        button("late").on_press(|| {
            let late = std::panic::catch_unwind(|| scoped_model_by::<Room>(5u32));
            assert!(late.is_err());
        })
    }
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(sample());
    let original = ui.live_counts();
    let press = ui.renderer().buttons("late").next().unwrap();
    assert!(ui.press(press));
    assert_eq!(ui.live_counts(), original);
}
