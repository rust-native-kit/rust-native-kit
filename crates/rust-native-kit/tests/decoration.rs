use rnkit_renderer::Decoration;
use rnkit_test::TestRenderer;
use rust_native::{Command, Connections, Kind, LiveCounts, Runtime, encode, prelude::*};

const SEA: Color = Color::rgb(20, 70, 150);
const SKY: Color = Color::rgb(103, 183, 253);
const LEAF: Color = Color::rgb(25, 139, 95);
const INK: Color = Color::rgb(8, 26, 72);

#[screen]
fn sample() -> impl View {
    let enabled = state(|| true);
    let color = state(|| SEA);
    col! {
        view().child(text("card")).padding(10).radius(18)
            .background(move||color.get())
            .border(2,move||if enabled.get(){INK}else{LEAF})
            .gradient(move||enabled.get().then(||LinearGradient::new(SEA,SKY).diagonal()))
            .elevation(move||if enabled.get(){4}else{0}),
        button("toggle").on_press(move||enabled.set(!enabled.get())),
        button("change").on_press(move||color.set(LEAF))
    }
}
fn id(commands: &[Command], label: &str) -> u64 {
    commands
        .iter()
        .find_map(|c| match c {
            Command::Text(id, s) if &**s == label => Some(*id),
            _ => None,
        })
        .unwrap()
}
fn read(commands: &[Command]) -> (u64, Decoration) {
    let mut all = commands.iter().filter_map(|c| match c {
        Command::Decoration(id, s) => Some((*id, *s)),
        _ => None,
    });
    let found = all.next().expect("missing surface");
    assert!(all.next().is_none());
    found
}

#[test]
fn content_reserves_stroke_once_and_reconnect_keeps_exactly_one_fill() {
    let host = Connections::default();
    let (key, init) = host.open(sample());
    let (target, style) = read(&init);
    assert!(init.iter().any(|c|matches!(c,Command::Create(v,_,Kind::Stack(_),layout) if *v==target && layout.padding==12)));
    assert!(
        init.iter()
            .all(|c| !matches!(c,Command::Paint(v,_) if *v==target))
    );
    assert_eq!(style.border, Some((2, INK)));
    assert_eq!(style.fill, None);
    let data = encode(&[Command::Decoration(target, style)]);
    assert_eq!(data.len(), 34);
    assert_eq!(data[9], 26);
    assert_eq!(&data[10..14], &SEA.argb().to_le_bytes());
    assert_eq!(&data[14..18], &SKY.argb().to_le_bytes());
    assert_eq!(&data[18..22], &INK.argb().to_le_bytes());
    assert_eq!(&data[22..], &[2, 0, 18, 0, 3, 4, 0, 0, 0, 0, 0, 0]);
    assert!(host.press(key, id(&init, "change")).unwrap().is_empty());
    let commands = host.press(key, id(&init, "toggle")).unwrap();
    assert_eq!(commands.len(), 1);
    let (same, flat) = read(&commands);
    assert_eq!(same, target);
    assert_eq!(
        flat,
        Decoration {
            fill: Some(LEAF),
            gradient: None,
            border: Some((2, LEAF)),
            radius: 18,
            elevation: 0,
            clip: false,
        }
    );
    let (next, commands) = host.reconnect(key).unwrap();
    assert_eq!(read(&commands), (target, flat));
    assert!(host.close(next));
}

#[test]
fn coalesces_all_changes_and_tracks_the_solid_fallback_only_when_visible() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(sample());
    let change = ui.renderer().buttons("change").next().unwrap();
    let toggle = ui.renderer().buttons("toggle").next().unwrap();
    ui.take_stats();
    ui.press(change);
    assert_eq!(ui.take_stats().calculations, 0);
    ui.press(toggle);
    let stats = ui.take_stats();
    assert_eq!((stats.calculations, stats.writes, stats.created), (1, 1, 0));
    ui.press(change);
    let stats = ui.take_stats();
    assert_eq!((stats.calculations, stats.writes), (1, 0));
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[test]
fn static_overlay_uses_no_states_or_subscriptions() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(
        stack! {text("title")}
            .gradient(LinearGradient::new(SEA, LEAF))
            .radius(8),
    );
    let counts = ui.live_counts();
    assert_eq!(
        (counts.states, counts.bindings, counts.subscriptions),
        (0, 0, 0)
    );
}

#[test]
fn clipping_alone_makes_a_decoration_and_keeps_the_radius() {
    #[screen]
    fn page() -> impl View {
        col! { text("inside") }.radius(20).clip()
    }
    let host = Connections::default();
    let (key, commands) = host.open(page());
    let (_, found) = read(&commands);
    assert!(found.clip && found.radius == 20);
    assert_eq!(found.wire()[2] >> 24, 1);
    assert!(host.close(key));
}
