use rnkit_test::{Change, TestRenderer};
use rust_native::{Command, Connections, Edit, Host, Kind, Runtime, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[screen]
fn fields() -> impl View {
    let draft = state(String::new);
    col! {
        text_field().placeholder("메시지").value(draft),
        text(move || draft.get()),
        text_field().value(draft).on_change(move |next| {
            if next.chars().all(|c| c.is_ascii_digit()) { draft.set(next); }
        }),
        button("Reset").on_press(move || draft.set("42".into())),
    }
}

#[test]
fn composing_keeps_native_buffer_and_commit_does_not_echo() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(fields());
    let ids: Vec<_> = ui.renderer().controls().iter().map(|c| c.id).collect();
    let [_, first, label, second, reset] = ids[..] else {
        panic!()
    };
    ui.renderer_mut().take_changes();
    ui.take_stats();
    assert!(!ui.edit(reset, Edit::Commit("ghost".into())));
    ui.edit(first, Edit::Composing);
    ui.press(reset);
    let changes = ui.renderer_mut().take_changes();
    assert_eq!(changes.len(), 2);
    assert!(changes.contains(&Change::Text(label, "42".into())));
    assert!(changes.contains(&Change::Text(second, "42".into())));
    ui.edit(first, Edit::Commit("한🙂".into()));
    let changes = ui.renderer_mut().take_changes();
    assert_eq!(changes.len(), 2);
    assert!(changes.contains(&Change::Text(second, "한🙂".into())));
    assert!(changes.contains(&Change::Text(label, "한🙂".into())));
    assert_eq!(ui.renderer().controls()[1].text, "한🙂");
    let stats = ui.take_stats();
    assert_eq!(
        (stats.writes, stats.created, stats.screen_builds),
        (4, 0, 0)
    );
    ui.edit(second, Edit::Commit("7x".into()));
    assert_eq!(
        ui.renderer_mut().take_changes(),
        [Change::Text(second, "한🙂".into())]
    );
    ui.edit(second, Edit::Commit("73".into()));
    assert_eq!(ui.renderer().labels(), ["73"]);
    ui.mount(fields());
    assert!(!ui.edit(first, Edit::Commit("ghost".into())));
    ui.unmount();
    assert_eq!(ui.live_counts(), Default::default());
}

#[test]
fn cancellation_reconciles_deferred_model_and_never_calls_validator() {
    let mut ui = Runtime::new(TestRenderer::default());
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    ui.mount(rust_native::__private::component("test", move || {
        let draft = state(|| "before".to_string());
        col! {
            text_field().on_change(move |s| {count.set(count.get()+1);draft.set(s)}).value(draft),
            button("set").on_press(move ||draft.set("server".into()))
        }
    }));
    let id = ui.renderer().controls()[1].id;
    let set = ui.renderer().buttons("set").next().unwrap();
    ui.renderer_mut().take_changes();
    ui.edit(id, Edit::Composing);
    ui.press(set);
    assert!(ui.renderer_mut().take_changes().is_empty());
    ui.edit(id, Edit::Commit("before".into()));
    assert_eq!(
        ui.renderer_mut().take_changes(),
        [Change::Text(id, "server".into())]
    );
    for _ in 0..2 {
        ui.edit(id, Edit::Commit("안녕".into()));
    }
    assert_eq!(calls.get(), 1);
    assert!(ui.renderer_mut().take_changes().is_empty());
}

#[test]
fn unbound_input_and_reentrant_callbacks_do_not_outlive_their_host() {
    let sink = RefCell::new(None);
    let host = Host::new(|s| {
        sink.replace(Some(s));
        TestRenderer::default()
    });
    let sink = sink.into_inner().unwrap();
    let seen = Rc::new(RefCell::new(vec![]));
    let log = seen.clone();
    host.mount(text_field().on_change(move |next| log.borrow_mut().push(next)));
    let id = host.with_runtime(|ui| {
        let id = ui.renderer().controls()[0].id;
        sink.edit(id, Edit::Commit("하나".into()));
        sink.edit(id, Edit::Commit("둘".into()));
        id
    });
    host.close();
    sink.edit(id, Edit::Commit("셋".into()));
    assert_eq!(*seen.borrow(), ["하나", "둘"]);
}

#[test]
fn reconnect_uses_committed_snapshot_and_invalidates_old_editor() {
    let host = Connections::default();
    let (key, commands) = host.open(fields());
    let id = commands
        .iter()
        .find_map(|op| match op {
            Command::Create(id, _, Kind::TextField(hint), _) if hint.as_ref() == "메시지" => {
                Some(*id)
            }
            _ => None,
        })
        .unwrap();
    let reset = commands
        .iter()
        .find(|op| matches!(op, Command::Create(_, _, Kind::Button, _)))
        .unwrap()
        .id();
    let delta = host.edit(key, id, Edit::Commit("한".into())).unwrap();
    assert!(delta.iter().all(|op| op.id() != id));
    let (next, commands) = host.reconnect(key).unwrap();
    assert!(commands.contains(&Command::Text(id, "한".into())));
    assert!(host.edit(key, id, Edit::Commit("stale".into())).is_none());
    host.edit(next, id, Edit::Composing).unwrap();
    host.press(next, reset).unwrap();
    let (next, commands) = host.reconnect(next).unwrap();
    assert!(commands.contains(&Command::Text(id, "42".into())));
    assert!(host.close(next));
}

#[screen]
fn note_editor() -> impl View {
    let value = state(|| "초안".to_owned());
    col! {
        text_area().placeholder("본문🙂").value(value).on_change(move|s| {
            if s.lines().count()<=2 { value.set(s); }
        }),
        button("save").on_press(move|| value.set("저장\n완료".into())),
    }
}

#[test]
fn multiline_placeholder_and_composition_round_trip_across_connections() {
    let host = Connections::default();
    let (key, commands) = host.open(note_editor());
    let area = commands
        .iter()
        .find(|op| matches!(op, Command::Create(_, _, Kind::TextArea(_), _)))
        .unwrap();
    let id = area.id();
    let packet = rust_native::encode(std::slice::from_ref(area));
    assert_eq!((packet[0], packet[9]), (15, 20));
    assert_eq!(packet[26] & 48, 48);
    assert_eq!(&packet[35..39], &10u32.to_le_bytes());
    assert_eq!(&packet[39..], "본문🙂".as_bytes());
    let save = commands
        .iter()
        .find(|op| matches!(op, Command::Create(_, _, Kind::Button, _)))
        .unwrap()
        .id();
    assert!(host.edit(key, id, Edit::Composing).unwrap().is_empty());
    assert!(host.press(key, save).unwrap().is_empty());
    let restore = Command::Text(id, "저장\n완료".into());
    assert_eq!(
        host.edit(key, id, Edit::Commit("초안".into())).unwrap(),
        std::slice::from_ref(&restore)
    );
    assert_eq!(
        host.edit(key, id, Edit::Commit("a\nb\nc".into())).unwrap(),
        [restore]
    );
    assert!(
        host.edit(key, id, Edit::Commit("가\n🙂".into()))
            .unwrap()
            .is_empty()
    );
    let (next, commands) = host.reconnect(key).unwrap();
    assert!(commands.contains(&Command::Text(id, "가\n🙂".into())));
    assert!(host.edit(key, id, Edit::Commit("stale".into())).is_none());
    assert!(host.close(next));
}

#[test]
fn submit_borrows_committed_text_and_never_sends_marked_input() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let seen = log.clone();
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(col! {
        text_field().on_submit(move |text| seen.borrow_mut().push(text.to_owned())),
        text_field(),
        text_area().on_submit(|_|panic!("a newline should stay in the native editor")),
    });
    let ids: Vec<_> = ui.renderer().controls().iter().map(|c| c.id).collect();
    let [_, first, second, note] = ids[..] else {
        panic!()
    };
    assert!(!ui.press(second));
    assert!(!ui.press(note));
    assert!(ui.edit(first, Edit::Commit("초안".into())));
    assert!(ui.edit(first, Edit::Composing));
    assert!(!ui.press(first));
    assert!(log.borrow().is_empty());
    assert!(ui.edit(first, Edit::Commit("초안 한🙂".into())));
    assert!(ui.press(first));
    assert_eq!(*log.borrow(), ["초안 한🙂"]);
}

#[screen]
fn submission_form() -> impl View {
    let draft = state(|| "초기".to_owned());
    let saved = state(String::new);
    col! {
        text_field().value(draft).on_change(move |value| {
            if !value.contains('!') {draft.set(value);}
        }).on_submit(move |value| { saved.set(value.to_owned());draft.set(String::new()); }),
        text(move||saved.get()),
    }
}

#[test]
fn submission_after_reconnect_keeps_the_handler_and_uses_the_accepted_value() {
    use rnkit_core::FieldCommand::EnableSubmit;
    let host = Connections::default();
    let (key, commands) = host.open(submission_form());
    let command = commands
        .iter()
        .find(|x| matches!(x, Command::Field(_, EnableSubmit)))
        .unwrap();
    let id = command.id();
    let packet = rust_native::encode(std::slice::from_ref(command));
    assert_eq!(packet.last(), Some(&4));
    let title = commands
        .iter()
        .find(|c| matches!(c, Command::Create(_, _, Kind::Text, _)))
        .unwrap()
        .id();
    assert!(host.edit(key, id, Edit::Commit("새 값".into())).is_some());
    assert_eq!(
        host.edit(key, id, Edit::Commit("새 값!".into())).unwrap(),
        [Command::Text(id, "새 값".into())]
    );
    let (next, snapshot) = host.reconnect(key).unwrap();
    assert!(snapshot.contains(&Command::Field(id, EnableSubmit)));
    assert!(host.press(key, id).is_none());
    let commands = host.press(next, id).unwrap();
    assert!(commands.contains(&Command::Text(id, "".into())));
    assert!(commands.contains(&Command::Text(title, "새 값".into())));
    assert!(host.close(next));
    assert!(host.press(next, id).is_none());
}

thread_local! {
    static INPUT: Cell<Option<TextFieldHandle>> = const { Cell::new(None) };
    static SEEN: RefCell<Vec<Option<std::ops::Range<usize>>>> = RefCell::default();
}

#[screen]
fn templates() -> impl View {
    let text = state(|| "수식 ab".to_owned());
    let input = text_field().value(text).placeholder("equation");
    let field = input.handle();
    INPUT.set(Some(field));
    col! {
        input,
        text_field().placeholder("password").secret(),
        button("insert").on_press(move || field.selection(move |at| {
            SEEN.with_borrow_mut(|seen| seen.push(at.clone()));
            let at = at.unwrap_or_else(|| text.with(|text| text.len()..text.len()));
            text.update(|text| text.replace_range(at.clone(), "가🙂"));
            field.select(at.start + 3..at.start + 7);
        }))
    }
}

#[test]
fn a_selection_is_in_bytes_and_counts_what_was_just_typed() {
    use rnkit_core::FieldCommand::{Select, Tell};
    let host = Connections::default();
    let (key, first) = host.open(templates());
    let find = |wanted: &dyn Fn(&Kind) -> bool| {
        first
            .iter()
            .find_map(|c| match c {
                Command::Create(id, _, kind, _) if wanted(kind) => Some(*id),
                _ => None,
            })
            .unwrap()
    };
    let id = find(&|k| matches!(k, Kind::TextField(_)));
    find(&|k| matches!(k, Kind::SecretField(hint) if &**hint == "password"));
    let insert = find(&|k| matches!(k, Kind::Button | Kind::StyledButton { .. }));
    assert_eq!(host.press(key, insert).unwrap(), [Command::Field(id, Tell)]);
    // The host ends the composition before it answers.
    host.edit(key, id, Edit::Composing).unwrap();
    host.edit(key, id, Edit::Commit("수식 abc".into())).unwrap();
    assert_eq!(
        host.edit(key, id, Edit::Selected(Some((3, 5)))).unwrap(),
        [
            Command::Text(id, "수식 가🙂c".into()),
            Command::Field(id, Select(4, 6)),
        ]
    );
    assert_eq!(SEEN.take(), [Some(7..9)]);
    // Nobody was there, so it goes to the end.
    host.press(key, insert).unwrap();
    let written = host.edit(key, id, Edit::Selected(None)).unwrap();
    assert_eq!(written[0], Command::Text(id, "수식 가🙂c가🙂".into()));
    assert_eq!(SEEN.take(), [None]);
    // An answer that nobody waits for changes nothing.
    let late = host.edit(key, id, Edit::Selected(Some((0, 99)))).unwrap();
    assert!(late.is_empty() && SEEN.take().is_empty());
    // A caret never moves out of a word that is still put together.
    host.edit(key, id, Edit::Composing).unwrap();
    INPUT.get().unwrap().select(0..0);
    assert!(host.flush(key).unwrap().is_empty());
}
