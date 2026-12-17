use rust_native::{Kind, Runtime, prelude::*};

fn press(ui: &mut Runtime<rnkit_test::TestRenderer>, title: &str) {
    let id = ui
        .renderer()
        .controls()
        .iter()
        .find(|c| matches!(c.kind, Kind::Pressable { .. }) && c.text == title)
        .unwrap_or_else(|| panic!("no {title}"))
        .id;
    ui.press(id);
}

#[test]
fn choices_follow_their_state_and_write_it() {
    #[screen]
    fn form() -> impl View {
        let agree = state(|| false);
        let size = state(|| 0_usize);
        let view = state(|| 1_usize);
        col! {
            checkbox("Agree", agree),
            radio_group(["Small", "Large"], size),
            segmented(["Day", "Week"], view),
            select("Size", ["Small", "Large"], size).padding_x(12).border(1, Color::WHITE),
            date_field("Start", state(|| device::Date::new(2026, 12, 17))),
            time_field("At", state(|| (9, 5))),
            search_field("Search", "Clear", state(String::new)),
            badge(text("Inbox"), move || size.get() as u32),
            text(move || format!("{} {} {}", agree.get(), size.get(), view.get())),
        }
    }
    let mut ui = Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(form());
    let shows = |ui: &Runtime<rnkit_test::TestRenderer>, text: &str| {
        ui.renderer().controls().iter().any(|c| c.text == text)
    };
    assert!(shows(&ui, "false 0 1") && shows(&ui, "2026-12-17") && shows(&ui, "09:05"));
    for title in ["Agree", "Large", "Day"] {
        press(&mut ui, title);
    }
    assert!(shows(&ui, "true 1 0"));
    // The checkbox shows its mark and the badge its count.
    assert!(shows(&ui, "✓") && shows(&ui, "1"));
    press(&mut ui, "Agree");
    assert!(shows(&ui, "false 1 0") && !shows(&ui, "✓"));
}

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
fn a_pull_loads_again_once_and_shows_it() {
    #[screen]
    fn feed() -> impl View {
        let loading = state(|| false);
        let loads = state(|| 0);
        col! {
            refreshable("Loading", loading, text(move || format!("{} loads", loads.get())), move || {
                loads.inc()
            }),
            button("Done").on_press(move || loading.set(false)),
        }
    }
    let mut ui = Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(feed());
    let find = |ui: &Runtime<rnkit_test::TestRenderer>, test: &dyn Fn(&Kind, &str) -> bool| {
        ui.renderer()
            .controls()
            .iter()
            .find(|c| test(&c.kind, &c.text))
            .map(|c| c.id)
    };
    let view = find(&ui, &|kind, _| matches!(kind, Kind::Scroll(s) if s.refresh)).unwrap();
    ui.scrolled(view, 0, 100);
    assert!(find(&ui, &|_, text| text == "0 loads").is_some());
    for _ in 0..2 {
        ui.scrolled(view, u32::MAX, 0);
    }
    assert!(find(&ui, &|_, text| text == "1 loads").is_some());
    assert!(find(&ui, &|_, text| text == "Loading").is_some());
    let done = find(&ui, &|_, text| text == "Done").unwrap();
    ui.press(done);
    assert!(find(&ui, &|_, text| text == "Loading").is_none());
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
