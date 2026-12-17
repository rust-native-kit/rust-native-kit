use rust_native::{Kind, LevelSpec, Runtime, ViewId, prelude::*};

type Ui = Runtime<rnkit_test::TestRenderer>;
fn find(ui: &Ui, spec: LevelSpec, text: &str) -> ViewId {
    ui.renderer()
        .controls()
        .iter()
        .find(|c| c.kind == Kind::Level(spec) && c.text.starts_with(text))
        .unwrap_or_else(|| panic!("no {text}"))
        .id
}
fn shows(ui: &Ui, text: &str) -> bool {
    ui.renderer().controls().iter().any(|c| c.text == text)
}

#[test]
fn native_choices_write_their_state() {
    #[screen]
    fn form() -> impl View {
        let agree = state(|| false);
        let size = state(|| 0_usize);
        let city = state(|| 1_usize);
        let day = state(|| device::Date::new(2026, 12, 17));
        let time = state(|| (9_u8, 5_u8));
        col! {
            checkbox("Agree").value(agree),
            radio("Small", 0, size),
            radio("Large", 1, size),
            select("City", ["Kyoto", "Paris"], city).border(1, Color::WHITE).padding_x(12),
            date_picker("Day", day),
            time_picker("At", time),
            text(move || {
                let (hour, minute) = time.get();
                format!("{} {} {} {} {hour}:{minute}", agree.get(), size.get(), city.get(), day.get())
            }),
        }
    }
    let mut ui = Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(form());
    assert!(shows(&ui, "false 0 1 2026-12-17 9:5"));
    let select = LevelSpec::Select { count: 2 };
    for (spec, text, value) in [
        (LevelSpec::Checkbox, "Agree", 1),
        (LevelSpec::Radio, "Large", 1),
        (select, "City", 0),
        // 1900-01-01 is day zero.
        (LevelSpec::Date, "Day", 1),
        (LevelSpec::Time, "At", 61),
    ] {
        let id = find(&ui, spec, text);
        assert!(ui.adjust(id, value), "{text}");
    }
    assert!(shows(&ui, "true 1 0 1900-01-02 1:1"));
    let id = find(&ui, select, "City");
    assert!(!ui.adjust(id, 2), "an item that does not exist");
}

#[test]
fn a_toast_shows_any_view_and_the_last_one_wins() {
    #[screen]
    fn page() -> impl View {
        let toasts = toaster();
        stack! {
            button("One").on_press(move || toasts.show(|| text("first"))),
            button("Two").on_press(move || toasts.show(|| row! { text("second") })),
            text(move || if toasts.is_shown() { "open" } else { "closed" }),
            toasts.layer(Alignment::Bottom),
        }
    }
    let mut ui = Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(page());
    assert!(shows(&ui, "closed"));
    let press = |ui: &mut Ui, title: &str| {
        let controls = ui.renderer().controls();
        let id = controls.iter().find(|c| c.text == title).unwrap().id;
        ui.press(id);
    };
    press(&mut ui, "One");
    assert!(shows(&ui, "first"));
    press(&mut ui, "Two");
    assert!(shows(&ui, "second") && !shows(&ui, "first"));
}
