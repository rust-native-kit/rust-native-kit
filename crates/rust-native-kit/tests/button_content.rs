use rust_native::{Kind, PressChange, Runtime, ViewId, prelude::*};

type Ui = Runtime<rnkit_test::TestRenderer>;
const RED: Color = Color::rgb(200, 0, 0);
const BLUE: Color = Color::rgb(0, 0, 200);

fn count(ui: &Ui, test: fn(&Kind) -> bool) -> usize {
    let controls = ui.renderer().controls();
    controls.iter().filter(|c| test(&c.kind)).count()
}
fn pressable(ui: &Ui) -> (ViewId, String) {
    let controls = ui.renderer().controls();
    let button = controls
        .iter()
        .find(|c| matches!(c.kind, Kind::Pressable { .. }))
        .expect("a button with content");
    (button.id, button.text.to_string())
}
fn colors(ui: &Ui) -> Vec<Option<Color>> {
    let controls = ui.renderer().controls();
    controls
        .iter()
        .filter(|c| matches!(c.kind, Kind::Text | Kind::Native(_)))
        .map(|c| c.paint.and_then(|paint| paint.foreground))
        .collect()
}

#[test]
fn one_button_takes_text_an_icon_or_both() {
    #[screen]
    fn page() -> impl View {
        let presses = state(|| 0);
        col! {
            button("Plain").on_press(move || presses.inc()),
            button(icon("assets/save.png")).label("Save").on_press(move || presses.inc()),
            button(move || format!("{} presses", presses.get())),
        }
    }
    let mut ui = Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(page());
    // Text alone stays the platform's own titled button.
    assert_eq!(count(&ui, |k| matches!(k, Kind::Button)), 2);
    let (save, name) = pressable(&ui);
    assert_eq!(name, "Save");
    ui.press(save);
    assert!(
        ui.renderer()
            .controls()
            .iter()
            .any(|c| c.text == "1 presses")
    );
}

#[test]
fn the_text_inside_names_the_button_and_follows_its_color() {
    #[screen]
    fn page() -> impl View {
        button(row! {
            icon("assets/save.png"),
            text("Save"),
            text("now").foreground(BLUE),
        })
        .foreground(RED)
        .pressed(|s| s.foreground(Color::WHITE).background(BLUE))
        .padding(8)
    }
    let mut ui = Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(page());
    let (id, name) = pressable(&ui);
    assert_eq!(name, "Save now");
    // Its own color wins over the one of the button.
    assert_eq!(colors(&ui), [Some(RED), Some(RED), Some(BLUE)]);
    ui.interaction(id, PressChange::Down);
    assert_eq!(
        colors(&ui),
        [Some(Color::WHITE), Some(Color::WHITE), Some(BLUE)]
    );
    ui.interaction(id, PressChange::Up);
    assert_eq!(colors(&ui), [Some(RED), Some(RED), Some(BLUE)]);
}

#[test]
#[should_panic(expected = "button")]
fn a_button_cannot_hold_another_button() {
    let mut ui = Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(button(row! { button("Inner") }));
}

#[test]
fn a_border_without_a_background_follows_the_corners() {
    #[screen]
    fn page() -> impl View {
        let corner = state(|| 12);
        button(row! { text("Save") })
            .border(2, RED)
            .radius(move || corner.get())
            .pressed(|s| s.scale(0.9))
            .on_press(move || corner.set(20))
    }
    let mut ui = Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(page());
    let corners = |ui: &Ui| {
        let controls = ui.renderer().controls();
        let mut hooks = controls.iter().flat_map(|c| &c.hooks);
        hooks.find_map(|hook| Some(hook.get::<rnkit_renderer::Decoration>()?.radius))
    };
    assert_eq!(corners(&ui), Some(12));
    let (id, _) = pressable(&ui);
    ui.press(id);
    assert_eq!(corners(&ui), Some(20));
}
