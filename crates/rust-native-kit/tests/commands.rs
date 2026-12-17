use rnkit_core::FieldCommand::{Blur, Focus, SelectAll};
use rnkit_test::{Change, TestRenderer};
use rust_native::{
    Command, Connections, Edit, Kind, LiveCounts, Runtime, command_handle, encode, prelude::*,
};
use std::cell::Cell;

thread_local! {
    static HANDLE: Cell<Option<TextFieldHandle>> = const { Cell::new(None) };
    static TABS: Cell<Option<TabsHandle<bool>>> = const { Cell::new(None) };
}
fn field() -> TextFieldHandle {
    HANDLE.get().unwrap()
}
fn id(commands: &[Command], label: &str) -> u64 {
    commands
        .iter()
        .find_map(|c| match c {
            Command::Text(id, title) if title.as_ref() == label => Some(*id),
            _ => None,
        })
        .expect("label")
}

#[screen]
fn editor() -> impl View {
    let draft = state(|| "value".to_owned());
    let first = text_field().value(draft);
    let second = text_area();
    let a = first.handle();
    let copy = first.handle();
    let b = second.handle();
    assert!(!a.is_attached());
    a.focus();
    HANDLE.set(Some(a));
    col! {
        first,
        second,
        button("edit").on_press(move || {
            a.focus();
            b.focus();
            copy.select_all();
            b.blur();
            draft.set("new 글🙂".into());
        })
    }
}
#[test]
fn actions_are_ordered_across_controls_after_the_last_property_and_never_replayed() {
    let host = Connections::default();
    let (key, initial) = host.open(editor());
    assert!(field().is_attached());
    let a = id(&initial, "value");
    let b = initial
        .iter()
        .find_map(|c| match c {
            Command::Create(id, _, Kind::TextArea(_), _) => Some(*id),
            _ => None,
        })
        .unwrap();
    assert!(!initial.iter().any(|c| matches!(c, Command::Field(..))));
    let written = host.press(key, id(&initial, "edit")).unwrap();
    assert_eq!(
        written,
        [
            Command::Text(a, "new 글🙂".into()),
            Command::Field(a, Focus),
            Command::Field(b, Focus),
            Command::Field(a, SelectAll),
            Command::Field(b, Blur)
        ]
    );
    assert_eq!(
        encode(&written[1..2]),
        [&[15][..], &a.to_le_bytes(), &[24, 1]].concat()
    );
    assert!(host.flush(key).unwrap().is_empty());
    field().focus();
    let (next, snapshot) = host.reconnect(key).unwrap();
    assert!(!snapshot.iter().any(|c| matches!(c, Command::Field(..))));
    field().focus();
    assert_eq!(host.flush(next).unwrap(), [Command::Field(a, Focus)]);
    assert!(host.close(next));
    let old = field();
    assert!(!old.is_attached());
    let (other, _) = host.open(editor());
    old.select_all();
    assert!(host.flush(other).unwrap().is_empty());
    assert!(host.close(other));
}

#[test]
fn select_all_during_composition_is_dropped_not_deferred() {
    let host = Connections::default();
    let (key, initial) = host.open(editor());
    let a = id(&initial, "value");
    host.edit(key, a, Edit::Composing).unwrap();
    field().select_all();
    assert!(host.flush(key).unwrap().is_empty());
    let commit = host.edit(key, a, Edit::Commit("글".into())).unwrap();
    assert!(!commit.iter().any(|c| matches!(c, Command::Field(..))));
    field().select_all();
    assert_eq!(host.flush(key).unwrap(), [Command::Field(a, SelectAll)]);
    assert!(host.close(key));
}

#[screen]
fn blank() -> impl View {
    text("blank")
}
#[screen]
fn pages() -> impl View {
    let pages = tabs().tab(false, editor()).tab(true, blank());
    TABS.set(Some(pages.handle()));
    pages
}
#[test]
fn background_pages_do_not_steal_focus() {
    let host = Connections::default();
    let (key, initial) = host.open(pages());
    let tabs = TABS.get().unwrap();
    field().focus();
    tabs.select(true);
    let changes = host.flush(key).unwrap();
    assert!(!changes.iter().any(|c| matches!(c, Command::Field(..))));
    assert!(field().is_attached());
    field().focus();
    assert!(host.flush(key).unwrap().is_empty());
    tabs.select(false);
    assert!(
        !host
            .flush(key)
            .unwrap()
            .iter()
            .any(|c| matches!(c, Command::Field(..)))
    );
    field().focus();
    assert_eq!(
        host.flush(key).unwrap(),
        [Command::Field(id(&initial, "value"), Focus)]
    );
    assert!(host.close(key));
}

#[screen]
fn replaceable() -> impl View {
    let shown = state(|| true);
    col! {
        when(move||shown.get(), ||{
            let input = text_area();
            let h = input.handle();
            HANDLE.set(Some(h));
            on_appear(move||h.focus());
            input
        }),
        button("hide").on_press(move||shown.set(!shown.get()))
    }
}

#[test]
fn removing_a_region_revokes_its_pending_actions_before_reuse() {
    let host = Connections::default();
    let (key, initial) = host.open(replaceable());
    assert!(matches!(initial.last(), Some(Command::Field(_, Focus))));
    let old = field();
    old.focus();
    let hide = id(&initial, "hide");
    let changes = host.press(key, hide).unwrap();
    assert!(!changes.iter().any(|c| matches!(c, Command::Field(..))));
    assert!(!old.is_attached());
    let changes = host.press(key, hide).unwrap();
    assert!(matches!(changes.last(), Some(Command::Field(_, Focus))));
    old.focus();
    assert!(host.flush(key).unwrap().is_empty());
    assert!(host.close(key));
}

#[derive(PartialEq, Eq)]
struct Seek(u64);
#[screen]
fn custom() -> impl View {
    let (sender, receiver) = command_handle::<Seek>();
    let mut surface = view();
    receiver.attach(surface.attributes());
    col! {
        surface,
        button("jump").on_press(move||sender.send(Seek(42)))
    }
}
#[test]
fn external_components_can_dispatch_typed_commands_without_rebuilding() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(custom());
    let jump = ui.renderer().buttons("jump").next().unwrap();
    ui.renderer_mut().take_changes();
    ui.take_stats();
    assert!(ui.press(jump));
    let stats = ui.take_stats();
    assert_eq!(stats.created + stats.calculations + stats.screen_builds, 0);
    assert_eq!(stats.writes, 1);
    assert!(
        matches!(ui.renderer_mut().take_changes().as_slice(), [Change::Configure(_,h)] if h.get::<Seek>() == Some(&Seek(42)))
    );
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
}
