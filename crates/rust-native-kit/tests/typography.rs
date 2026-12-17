use rnkit_test::TestRenderer;
use rust_native::{Command, Connections, Runtime, encode, prelude::*};

#[screen]
fn profile() -> impl View {
    let expanded = state(|| false);
    col! {
        text("plain"),
        text("caption").bold().font_size(13).text_align(TextAlign::End),
        text("profile").text_style(move||{
            if expanded.get() { TextStyle::new().font_size(20).lines(0) }
            else { TextStyle::new().font_size(15).lines(2).font_weight(FontWeight::Medium) }
        }).ellipsis().text_align(TextAlign::Start),
        button("expand").on_press(move || expanded.set(true)),
    }
}

#[test]
fn typography_is_opt_in_and_reconnect_uses_the_last_style_without_touching_the_value() {
    let host = Connections::default();
    let (key, items) = host.open(profile());
    let read = |list: &[Command]| {
        list.iter()
            .filter_map(|c| match c {
                Command::Typography(id, s) => Some((*id, *s)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let id = |label: &str| {
        items
            .iter()
            .find_map(|c| match c {
                Command::Text(id, t) if t.as_ref() == label => Some(*id),
                _ => None,
            })
            .unwrap()
    };
    let title = id("profile");
    let caption = TextStyle::new()
        .font_size(13)
        .bold()
        .text_align(TextAlign::End);
    let compact = TextStyle::new()
        .font_size(15)
        .font_weight(FontWeight::Medium)
        .lines(2)
        .ellipsis()
        .text_align(TextAlign::Start);
    assert_eq!(read(&items), [(id("caption"), caption), (title, compact)]);
    let data = encode(&[Command::Typography(title, compact)]);
    assert_eq!(
        data,
        [
            &[15][..],
            &title.to_le_bytes(),
            &[25, 15, 0, 244, 1, 2, 0, 5, 0]
        ]
        .concat()
    );
    let expanded = TextStyle::new()
        .font_size(20)
        .lines(0)
        .ellipsis()
        .text_align(TextAlign::Start);
    assert_eq!(
        host.press(key, id("expand")).unwrap(),
        [Command::Typography(title, expanded)]
    );
    assert!(host.press(key, id("expand")).unwrap().is_empty());
    let (key, snapshot) = host.reconnect(key).unwrap();
    assert_eq!(
        read(&snapshot),
        [(id("caption"), caption), (title, expanded)]
    );
    assert_eq!(expanded.wire() >> 48, 1);
    assert!(host.close(key));
}

#[test]
fn only_dynamic_labels_subscribe() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(profile());
    assert_eq!(ui.live_counts().subscriptions, 1);
    ui.take_stats();
    let button = ui.renderer().buttons("expand").next().unwrap();
    ui.press(button);
    let stats = ui.take_stats();
    assert_eq!(stats.writes, 1);
    assert_eq!(
        stats.created + stats.component_builds + stats.screen_builds,
        0
    );
    ui.unmount();
    assert_eq!(ui.live_counts().subscriptions, 0);
}

#[screen]
fn alignment() -> impl View {
    let edge = state(|| Align::Start);
    let style = derived(move || TextStyle::new().vertical_align(edge.get()));
    col! {
        text("one").text_style(style).dimensions(80, 50),
        text("two").text_style(style).lines(2).ellipsis().dimensions(80, 64),
        button("end").on_press(move || edge.set(Align::End)),
        button("center").on_press(move || edge.set(Align::Center)),
    }
}

#[test]
fn alignment_changes_only_write_the_two_styles_and_survive_reconnection() {
    let host = Connections::default();
    let (key, initial) = host.open(alignment());
    let id = |name: &str| {
        initial
            .iter()
            .find_map(|update| match update {
                Command::Text(id, text) if text.as_ref() == name => Some(*id),
                _ => None,
            })
            .unwrap()
    };
    let expected = |edge| {
        let base = TextStyle::new().vertical_align(edge);
        [
            Command::Typography(id("one"), base),
            Command::Typography(id("two"), base.lines(2).ellipsis()),
        ]
    };
    let styles = |commands: Vec<Command>| {
        commands
            .into_iter()
            .filter(|update| matches!(update, Command::Typography(..)))
            .collect::<Vec<_>>()
    };
    assert_eq!(styles(initial.clone()), expected(Align::Start));
    assert_eq!(host.press(key, id("end")).unwrap(), expected(Align::End));
    assert!(host.press(key, id("end")).unwrap().is_empty());
    let (key, snapshot) = host.reconnect(key).unwrap();
    assert_eq!(styles(snapshot), expected(Align::End));
    assert_eq!(
        host.press(key, id("center")).unwrap(),
        expected(Align::Center)
    );
    assert!(host.close(key));
    for (edge, bits) in [(Align::Start, 1), (Align::Center, 0), (Align::End, 3)] {
        assert_eq!(
            TextStyle::new()
                .vertical_align(edge)
                .lines(2)
                .ellipsis()
                .wire()
                >> 48,
            6 | (bits << 3)
        );
    }
}
