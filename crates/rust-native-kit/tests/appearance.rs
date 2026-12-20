use rnkit_test::{Change, TestRenderer};
use rust_native::{
    Command, Connections, Kind, Layout, LiveCounts, Paint, Runtime, Stats, encode, prelude::*,
};

const BLUE: Color = Color::rgb(47, 85, 230);
const DARK: Color = Color::rgb(22, 30, 85);

#[screen]
fn panel() -> impl View {
    let selected = state(|| false);
    view()
        .padding(7)
        .gap(11)
        .background(move || if selected.get() { DARK } else { BLUE })
        .radius(13)
        .child(text("설정").min_width(62).foreground(Color::WHITE))
        .child(
            button("변경")
                .min_height(47)
                .on_press(move || selected.set(!selected.get())),
        )
}

#[test]
fn paint_only_preserves_layout_and_identity() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(panel());
    let controls = ui.renderer().controls();
    assert_eq!(controls.len(), 3);
    assert_eq!(
        controls[0].layout,
        Layout {
            gap: 11,
            padding: 7,
            fill_width: true,
            fill_height: true,
            ..Default::default()
        }
    );
    assert_eq!(controls[1].layout.min_width, 62);
    assert_eq!(controls[1].paint.unwrap().foreground, Some(Color::WHITE));
    assert_eq!(controls[2].layout.min_height, 47);
    let container = controls[0].id;
    let button = controls[2].id;
    let original = controls.to_vec();
    let mut paint = controls[0].paint.unwrap();
    assert_eq!(paint.background, Some(BLUE));
    assert_eq!(paint.radius, 13);
    ui.renderer_mut().take_changes();
    ui.take_stats();
    assert!(ui.press(button));
    paint.background = Some(DARK);
    assert_eq!(
        ui.renderer_mut().take_changes(),
        [Change::Paint(container, paint)]
    );
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1,
            writes: 1,
            ..Default::default()
        }
    );
    ui.batch(|ui| {
        assert!(ui.press(button));
        assert!(ui.press(button));
    });
    assert!(ui.renderer_mut().take_changes().is_empty());
    assert!(ui.press(button));
    assert_eq!(ui.renderer().controls(), original);
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[test]
fn restoration_uses_current_paint_and_original_constraints() {
    let hosts = Connections::default();
    let (first, mut initial) = hosts.open(panel());
    let button = initial
        .iter()
        .find(|op| matches!(op, Command::Create(_, _, Kind::Button, _)))
        .unwrap()
        .id();
    let changed = hosts.press(first, button).unwrap();
    let expected = Command::Paint(
        initial[0].id(),
        Paint {
            background: Some(DARK),
            foreground: None,
            radius: 13,
        },
    );
    assert_eq!(changed, std::slice::from_ref(&expected));
    initial[1] = expected;
    let (new, restored) = hosts.reconnect(first).unwrap();
    assert_eq!(restored, initial);
    assert!(hosts.press(first, button).is_none());
    assert!(hosts.close(new));
}

#[test]
fn packed_layout_and_color_preserve_unsigned_fields() {
    let bytes = encode(&[
        Command::Create(
            4,
            2,
            Kind::Button,
            Layout {
                min_width: 0x1234,
                min_height: 0x5678,
                gap: 0x8000,
                padding: 0xffff,
                ..Default::default()
            },
        ),
        Command::Paint(
            4,
            Paint {
                background: Some(BLUE),
                foreground: None,
                radius: 256,
            },
        ),
    ]);
    assert_eq!(bytes[0], 4);
    assert_eq!(&bytes[17..25], &[0x34, 0x12, 0x78, 0x56, 0, 128, 255, 255]);
    assert_eq!(bytes[25], 8);
    assert_eq!(&bytes[34..], &[230, 85, 47, 255, 0, 0, 0, 0, 0, 1]);
}

#[screen]
fn themed_button() -> impl View {
    let active = state(|| false);
    scroll_view(
        button("Save")
            .background(move || if active.get() { DARK } else { BLUE })
            .foreground(move || if active.get() { BLUE } else { Color::WHITE })
            .radius(move || if active.get() { 24 } else { 8 })
            .on_press(move || active.set(!active.get())),
    )
}

#[test]
fn a_theme_change_updates_all_three_properties_in_one_write() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(themed_button());
    assert_eq!(ui.live_counts().subscriptions, 1);
    let id = ui.renderer().controls()[1].id;
    ui.renderer_mut().take_changes();
    ui.take_stats();
    assert!(ui.press(id));
    assert_eq!(
        ui.renderer_mut().take_changes(),
        [Change::Paint(
            id,
            Paint {
                foreground: Some(BLUE),
                background: Some(DARK),
                radius: 24,
            }
        )]
    );
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1,
            writes: 1,
            ..Default::default()
        }
    );
    ui.batch(|ui| {
        assert!(ui.press(id));
        assert!(ui.press(id));
    });
    assert!(ui.renderer_mut().take_changes().is_empty());
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
}
