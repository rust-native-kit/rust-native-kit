use rust_native::{Kind, Runtime, prelude::*};

#[test]
fn a_shaped_field_and_button_keep_one_native_control_inside() {
    let mut ui = Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(col! {
        text_field().padding_x(12).border(1, Color::WHITE).radius(8),
        button("Save").padding_x(16).background(Color::WHITE).border(1, Color::WHITE),
        text_field(),
        button("Plain"),
    });
    let kinds = |test: fn(&Kind) -> bool| {
        ui.renderer()
            .controls()
            .iter()
            .filter(|c| test(&c.kind))
            .count()
    };
    assert_eq!(kinds(|k| matches!(k, Kind::TextField(_))), 2);
    assert_eq!(kinds(|k| matches!(k, Kind::Button)), 2);
    // Only the two that draw something have a frame.
    assert_eq!(kinds(|k| matches!(k, Kind::Overlay)), 2);
}

#[test]
fn a_drawn_button_has_room_around_its_title_unless_the_app_says_otherwise() {
    use rnkit_layout::ContentLayout;
    use rust_native::{Insets, NativeHook, Node};
    let padding = |button: Button| {
        let Node::Button { attributes, .. } = button.into_node() else {
            panic!("a background alone needs no frame");
        };
        attributes
            .native
            .iter()
            .find_map(|hook| match hook {
                NativeHook::Once(hook) => hook.get::<ContentLayout>().map(|c| c.padding),
                _ => None,
            })
            .unwrap_or_default()
    };
    let sides = |x, y| Insets {
        start: x,
        top: y,
        end: x,
        bottom: y,
    };
    let filled = || button("Save").background(Color::WHITE);
    assert_eq!(padding(button("Save")), sides(0, 0));
    assert_eq!(padding(filled().radius(10)), sides(16, 10));
    assert_eq!(padding(filled().padding(0)), sides(0, 0));
    assert_eq!(padding(filled().padding_x(30)), sides(30, 10));
    // An exact size leaves no room to add.
    assert_eq!(padding(filled().size(32)), sides(0, 0));
}

#[test]
fn a_changing_border_keeps_every_control_in_place() {
    #[screen]
    fn page() -> impl View {
        let width = state(|| 1_u16);
        col! {
            button("Save").border(move || width.get(), Color::WHITE).radius(10),
            text_field().border(move || width.get(), Color::WHITE).padding_x(move || width.get()),
            col! { text("Box") }.border(move || width.get(), Color::WHITE).padding(4),
            button("More").on_press(move || width.set(width.get() + 1)),
        }
    }
    let mut ui = Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(page());
    let ids = |ui: &Runtime<rnkit_test::TestRenderer>| -> Vec<_> {
        ui.renderer().controls().iter().map(|c| c.id).collect()
    };
    let before = ids(&ui);
    let more = ui
        .renderer()
        .controls()
        .iter()
        .find(|c| c.text == "More")
        .unwrap()
        .id;
    for _ in 0..3 {
        ui.press(more);
    }
    assert_eq!(ids(&ui), before);
}
