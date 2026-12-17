use rnkit_renderer::Accessibility;
use rnkit_test::{Change, TestRenderer};
use rust_native::{Command, Connections, Runtime, encode, prelude::*};

#[screen]
fn reading() -> impl View {
    let edits = state(|| 0u32);
    col! {
        text("책장").heading(2).bold().test_id("title"),
        button("보관").test_id("book")
            .accessibility_label("overridden")
            .accessibility_hint(move||if edits.get()>0{"읽을 책에 넣기"}else{"담기"})
            .accessibility_label(move||if edits.get()>0{"보관 · 여름"}else{"보관 · 겨울"})
            .on_press(move||edits.inc()),
        text_field().accessibility_label("책 제목").test_id("editor"),
        button("no overrides"),
    }
}
#[test]
fn updates_only_spoken_values_without_replacing_the_control() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(reading());
    let find = |key| ui.renderer().with_test_id(key).next().unwrap();
    assert_eq!(find("title").accessibility().unwrap().heading, 2);
    assert_eq!(
        find("editor").accessibility().unwrap().label.as_deref(),
        Some("책 제목")
    );
    assert!(ui.renderer().controls().last().unwrap().hooks.is_empty());
    let action = find("book");
    assert_eq!(action.hooks.len(), 1);
    assert_eq!(
        action.accessibility().unwrap().label.as_deref(),
        Some("보관 · 겨울")
    );
    assert_eq!(ui.live_counts().subscriptions, 1);
    let id = action.id;
    ui.renderer_mut().take_changes();
    assert!(ui.press(id));
    let changes = ui.renderer_mut().take_changes();
    let [Change::Configure(target, hook)] = changes.as_slice() else {
        panic!("{changes:?}")
    };
    assert_eq!(*target, id);
    let current = hook.get::<Accessibility>().unwrap();
    assert_eq!(current.label.as_deref(), Some("보관 · 여름"));
    assert_eq!(current.hint.as_deref(), Some("읽을 책에 넣기"));
    assert_eq!(current.identifier.as_deref(), Some("book"));
    assert_eq!(
        ui.renderer().with_test_id("book").next().unwrap().text,
        "보관"
    );
    assert!(ui.press(id));
    assert!(ui.renderer_mut().take_changes().is_empty());
    ui.unmount();
    assert_eq!(ui.live_counts(), Default::default());
}

#[test]
fn wire_and_reconnect_preserve_unicode_and_the_latest_values() {
    let host = Connections::default();
    let (key, init) = host.open(reading());
    let id = init
        .iter()
        .find_map(|op| match op {
            Command::Accessibility(id, s) if s.identifier.as_deref() == Some("book") => Some(*id),
            _ => None,
        })
        .unwrap();
    let changes = host.press(key, id).unwrap();
    assert!(matches!(changes.as_slice(), [Command::Accessibility(..)]));
    let data = encode(&changes);
    let mut expected = vec![15];
    expected.extend(id.to_le_bytes());
    expected.extend([28, 7]);
    for s in ["보관 · 여름", "읽을 책에 넣기", "book"] {
        expected.extend((s.len() as u32).to_le_bytes());
        expected.extend(s.as_bytes());
    }
    assert_eq!(data, expected);
    let (next, restored) = host.reconnect(key).unwrap();
    let copies: Vec<_> = restored
        .into_iter()
        .filter(|op| matches!(op,Command::Accessibility(k,_) if *k==id))
        .collect();
    assert_eq!(copies, changes);
    assert!(host.close(next));
}

#[test]
fn native_names_do_not_compete_with_a_dynamic_label() {
    #[screen]
    fn sample() -> impl View {
        let first = state(|| true);
        let name = move || if first.get() { "내일" } else { "오늘" };
        col! {
            button(text("달력")).label(name).accessibility_label("일정").on_press(move||first.set(false)),
            switch(name).accessibility_label("알림"),
            progress(name).accessibility_label("진행률"),
            slider(name).accessibility_label("크기"),
        }
    }
    let mut app = Runtime::new(TestRenderer::default());
    app.mount(sample());
    let id = app.renderer().buttons("일정").next().unwrap();
    let levels = app
        .renderer()
        .controls()
        .iter()
        .filter(|c| matches!(c.kind, rust_native::Kind::Level(_)))
        .map(|c| c.text.as_str())
        .collect::<Vec<_>>();
    assert_eq!(levels, ["알림", "진행률", "크기"]);
    app.renderer_mut().take_changes();
    assert!(app.press(id));
    assert!(app.renderer_mut().take_changes().is_empty());
}

#[test]
#[should_panic(expected = "heading level")]
fn invalid_heading_fails_at_declaration() {
    let _ = text("x").heading(0);
}
