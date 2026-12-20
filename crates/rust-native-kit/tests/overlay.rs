use rnkit_test::{Change, TestRenderer};
use rust_native::{
    Command, Connections, Kind, Layout, LiveCounts, Runtime, Stats, encode, prelude::*,
};

#[component]
fn corner(taps: State<u32>) -> impl View {
    row! { button("Tap").on_press(move || taps.inc()) }
}

#[screen]
fn layered() -> impl View {
    let taps = state(|| 0_u32);
    stack! {
        view().min_width(240).min_height(144),
        text(move || taps.get().to_string()).at(Alignment::Center),
        corner(taps).at(Alignment::TopEnd),
    }
    .align(Alignment::BottomStart)
    .padding(12)
    .radius(14)
    .background(Color::WHITE)
    .child(stack! { text("Inner") }.at(Alignment::End))
}

#[test]
fn placement_crosses_scopes_but_stops_at_the_first_real_control() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(layered());
    let nodes = ui.renderer().controls();
    assert_eq!(nodes.len(), 7);
    assert_eq!(nodes[0].kind, Kind::Overlay);
    assert_eq!(nodes[0].layout.padding, 12);
    assert_eq!(nodes[0].paint.unwrap().radius, 14);
    assert_eq!(nodes[1].layout.min_width, 240);
    let parents = [None, Some(0), Some(0), Some(0), Some(3), Some(0), Some(5)];
    let placements = [
        None,
        Some(Alignment::BottomStart),
        Some(Alignment::Center),
        Some(Alignment::TopEnd),
        None,
        Some(Alignment::End),
        Some(Alignment::Center),
    ];
    for (i, control) in nodes.iter().enumerate() {
        assert_eq!(control.parent, parents[i].map(|p: usize| nodes[p].id));
        assert_eq!(control.layout.placement, placements[i]);
    }
    let label = nodes[2].id;
    let button = nodes[4].id;
    ui.renderer_mut().take_changes();
    ui.take_stats();
    assert!(ui.press(button));
    assert_eq!(
        ui.renderer_mut().take_changes(),
        [Change::Text(label, "1".into())]
    );
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1,
            writes: 1,
            ..Default::default()
        }
    );
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[test]
fn reconnect_preserves_order_and_placement_including_nested_containers() {
    let hosts = Connections::default();
    let (first, changes) = hosts.open(layered());
    let (second, restored) = hosts.reconnect(first).unwrap();
    assert_eq!(restored, changes);
    let tags: Vec<_> = restored
        .iter()
        .filter(|c| matches!(c, Command::Create(..)))
        .map(Command::wire_tag)
        .collect();
    assert_eq!(tags, [0xfa, 0x71, 0x53, 0x32, 4, 0x6a, 0x53]);
    assert!(hosts.close(second));
}

#[test]
fn all_nine_placements_fit_in_the_tag_without_changing_length_fields() {
    use Alignment::*;
    for (index, position) in [
        TopStart,
        Top,
        TopEnd,
        Start,
        Center,
        End,
        BottomStart,
        Bottom,
        BottomEnd,
    ]
    .into_iter()
    .enumerate()
    {
        let layout = Layout {
            min_width: u16::MAX,
            min_height: u16::MAX,
            padding: u16::MAX,
            gap: u16::MAX,
            placement: Some(position),
            ..Default::default()
        };
        let bytes = encode(&[
            Command::Create(2, 1, Kind::TextField("hint".into()), layout),
            Command::Remove(2),
        ]);
        assert_eq!(bytes[0], (((index + 1) as u8) << 4) | 9);
        assert_eq!(&bytes[17..25], &[255; 8]);
        assert_eq!(&bytes[29..33], b"hint");
        assert_eq!(bytes[33], 7);
    }
}

#[component]
fn handle() -> impl View {
    row! { text("Handle") }
}

#[screen]
fn movable() -> impl View {
    let step = state(|| 0_u32);
    stack! {
        button("Move").on_press(move || step.inc())
            .at(Alignment::BottomEnd)
            .inset().start(1).top(2).end(3).bottom(4)
            .offset(-2, 1.5),
        handle().position_by(move || (step.get() / 2, 20.5)).offset(-0.25, 1),
    }
}

#[test]
fn moving_a_component_writes_only_the_changed_point() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(movable());
    let controls = ui.renderer().controls();
    assert_eq!(controls.len(), 4);
    assert_eq!(
        controls[1].layout.insets,
        rust_native::Insets {
            start: 1,
            top: 2,
            end: 3,
            bottom: 4
        }
    );
    assert_eq!(controls[1].translation, Point::new(-2, 1.5));
    assert_eq!(controls[2].layout.placement, Some(Alignment::TopLeft));
    assert_eq!(controls[2].translation, Point::new(-0.25, 21.5));
    assert_eq!(controls[3].translation, Point::default());
    let (button, handle) = (controls[1].id, controls[2].id);
    ui.renderer_mut().take_changes();
    ui.take_stats();
    for i in 1..=1000 {
        assert!(ui.press(button));
        let changes = ui.renderer_mut().take_changes();
        if i % 2 == 0 {
            assert_eq!(
                changes,
                [Change::Translate(
                    handle,
                    Point::new(f64::from(i / 2) - 0.25, 21.5)
                )]
            );
        } else {
            assert!(changes.is_empty());
        }
    }
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1000,
            writes: 500,
            ..Default::default()
        }
    );
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[test]
fn restored_hosts_receive_only_the_latest_translation() {
    let hosts = Connections::default();
    let (token, initial) = hosts.open(movable());
    let id = initial.iter().find(|c| c.opcode() == 4).unwrap().id();
    let (token, restored) = hosts.reconnect(token).unwrap();
    assert_eq!(initial, restored);
    assert!(hosts.press(token, id).unwrap().is_empty());
    let changes = hosts.press(token, id).unwrap();
    assert!(matches!(changes.as_slice(),[Command::Translate(_, p)] if *p == Point::new(0.75,21.5)));
    let (next, restored) = hosts.reconnect(token).unwrap();
    assert_eq!(restored.len(), initial.len());
    assert!(restored.contains(&changes[0]));
    assert!(hosts.close(next));
}

#[test]
fn extended_tag_preserves_the_placeholder_and_signed_fractional_values() {
    let layout = Layout {
        placement: Some(Alignment::TopLeft),
        insets: rust_native::Insets {
            start: 65535,
            top: 0x8000,
            end: 0x1234,
            bottom: 0x5678,
        },
        ..Default::default()
    };
    let bytes = encode(&[
        Command::Create(2, 1, Kind::TextField("글".into()), layout),
        Command::Translate(2, Point::new(-0.25, 195.5)),
        Command::Remove(2),
    ]);
    assert_eq!(bytes[0], 0xf9);
    assert_eq!(
        &bytes[25..34],
        &[10, 255, 255, 0, 128, 0x34, 0x12, 0x78, 0x56]
    );
    assert_eq!(&bytes[34..38], &3_u32.to_le_bytes());
    assert_eq!(&bytes[38..41], "글".as_bytes());
    assert_eq!(bytes[41], 11);
    assert_eq!(&bytes[50..54], &(-0.25_f32).to_le_bytes());
    assert_eq!(&bytes[54..58], &195.5_f32.to_le_bytes());
    assert_eq!(bytes[58], 7);
}

#[test]
fn fixed_and_bound_offsets_add_in_physical_space() {
    #[screen]
    fn sample() -> impl View {
        let delta = state(|| Point::new(-1.25, 3));
        stack! {
            button("Reset").on_press(move || delta.set(Point::default())),
            text("a").position(1.25,-3).offset_by(move || delta.get()),
            text("b").at(Alignment::End).inset().end(3).offset_by(move || delta.get()),
            text("c").offset_by(move || delta.get()).offset_by(move || delta.get()),
        }
    }
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(sample());
    let nodes = ui.renderer().controls();
    let button = nodes[1].id;
    assert_eq!(nodes[2].translation, Point::default());
    assert_eq!(nodes[3].translation, Point::new(-1.25, 3));
    assert_eq!(nodes[4].translation, Point::new(-2.5, 6));
    assert!(ui.press(button));
    let nodes = ui.renderer().controls();
    assert_eq!(nodes[2].translation, Point::new(1.25, -3));
    assert_eq!(nodes[3].translation, Point::default());
    assert_eq!(nodes[4].translation, Point::default());
}

#[test]
fn invalid_coordinates_never_reach_native_setters() {
    for invalid in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN, f64::MAX] {
        assert!(std::panic::catch_unwind(|| Point::new(invalid, 0)).is_err());
        assert!(std::panic::catch_unwind(|| Point::new(0, invalid)).is_err());
    }
}
