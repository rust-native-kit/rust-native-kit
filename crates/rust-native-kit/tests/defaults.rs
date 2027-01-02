//! What a view does when the app says nothing about it.
use rnkit_renderer::{ContentLayout, Motion};
use rnkit_test::{Control, TestRenderer};
use rust_native::{Insets, Runtime, WindowMetrics, WindowSource, prelude::*};

fn phone() -> WindowSource {
    let mut metrics = WindowMetrics::default();
    metrics.safe_area.top = 62.;
    metrics.safe_area.bottom = 34.;
    WindowSource::new(move |send| {
        send(metrics);
    })
}

fn open(view: impl View) -> Runtime<TestRenderer> {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount_in(view, Some(phone()));
    ui
}

fn padding(control: &Control) -> Insets {
    control
        .hooks
        .iter()
        .find_map(|hook| hook.get::<ContentLayout>())
        .map_or(Insets::all(control.layout.padding), |c| c.padding)
}

fn edges(ui: &Runtime<TestRenderer>) -> Vec<(u16, u16)> {
    ui.renderer()
        .controls()
        .iter()
        .map(padding)
        .map(|p| (p.top, p.bottom))
        .collect()
}

#[test]
fn a_screen_keeps_its_words_clear_of_the_clock() {
    assert_eq!(edges(&open(col! { text("Hi") })), [(62, 34), (0, 0)]);
    // The larger of the two counts, as with safe_area.
    let ui = open(col! { text("Hi") }.padding(40).gap(8));
    assert_eq!(edges(&ui)[0], (62, 40));
    let content = ui.renderer().controls()[0].hooks[0]
        .get::<ContentLayout>()
        .copied()
        .unwrap();
    assert_eq!((content.gap, content.padding.start), (8, 40));
}

#[test]
fn a_screen_that_places_itself_is_left_alone() {
    #[component]
    fn bar() -> impl View {
        row! { text("Bar") }.safe_bottom()
    }
    assert_eq!(edges(&open(col! { text("Hi"), bar() }))[0], (0, 0));
    assert_eq!(edges(&open(col! { text("Hi") }.edge_to_edge()))[0], (0, 0));
    #[component]
    fn by_hand() -> impl View {
        let window = environment();
        text(move || format!("{}", window.safe_area().top))
    }
    assert_eq!(edges(&open(col! { by_hand() }))[0], (0, 0));
}

#[test]
fn layers_that_fill_the_screen_reach_its_edges() {
    let ui = open(stack! { col! { text("Back") }.fill(), col! { text("Front") }.fill() });
    assert_eq!(edges(&ui), [(0, 0), (62, 34), (0, 0), (62, 34), (0, 0)]);
    assert_eq!(edges(&open(stack! { text("Hi") }))[0], (62, 34));
    let ui = open(scroll_view(col! { text("Long") }));
    assert_eq!(edges(&ui), [(0, 0), (62, 34), (0, 0)]);
}

#[screen]
fn branches() -> impl View {
    let own = state(|| false);
    switch_view(
        move || own.get(),
        move |mine| {
            let view = col! { text("Hi"), button("turn").on_press(move || own.set(true)) };
            if mine { view.edge_to_edge() } else { view }
        },
    )
}

#[test]
fn the_branches_of_a_screen_decide_for_themselves() {
    let mut ui = open(branches());
    assert_eq!(edges(&ui)[1], (62, 34));
    let turn = ui.renderer().buttons("turn").next().unwrap();
    ui.press(turn);
    assert_eq!(edges(&ui)[1], (0, 0));
}

fn opacity(ui: &Runtime<TestRenderer>) -> Option<f32> {
    ui.renderer().controls().iter().find_map(|control| {
        control
            .hooks
            .iter()
            .find_map(|hook| hook.get::<Motion>().map(|motion| motion.target))
    })
}

#[test]
fn a_button_that_is_off_looks_faint() {
    assert_eq!(opacity(&open(button("Send"))), None);
    assert_eq!(opacity(&open(button("Send").enabled(false))), Some(0.4));
    assert_eq!(opacity(&open(button("Send").enabled(|| true))), Some(1.));
    // An app that says how it looks gets exactly that.
    let own = button("Send")
        .enabled(false)
        .disabled(|s| s.background(Color::WHITE));
    assert_eq!(opacity(&open(own)), None);
}

#[test]
fn words_take_a_background_of_their_own() {
    let ui = open(row! { text("New").background(Color::WHITE).padding(6).radius(8) });
    let controls = ui.renderer().controls();
    assert_eq!(controls.len(), 3);
    assert_eq!(padding(&controls[1]), Insets::all(6));
    assert_eq!(ui.renderer().labels(), ["New"]);
    // Without one there is no box around them.
    assert_eq!(open(row! { text("New") }).renderer().controls().len(), 2);
}

#[test]
fn words_wrap_until_the_app_counts_lines() {
    let style = TextStyle::new();
    assert_eq!(style.limit, 0);
    assert_eq!(style.lines(1).limit, 1);
    assert_eq!(style.ellipsis().limit, 1);
    assert_eq!(style.lines(0).ellipsis().most_lines(), 0);
    assert_eq!(style.ellipsis().lines(3).limit, 3);
}

#[screen]
fn second() -> impl View {
    col! { text("Second") }
}
#[screen]
fn first() -> impl View {
    let nav = navigation();
    col! { text("First"), button("go").on_press(move || nav.push(second())) }.edge_to_edge()
}

#[test]
fn every_page_decides_for_itself() {
    let mut ui = open(navigation_stack(first()));
    let of = |ui: &Runtime<TestRenderer>, words: &str| {
        let all = ui.renderer().controls();
        let label = all.iter().find(|c| c.text == words).unwrap();
        padding(all.iter().find(|c| Some(c.id) == label.parent).unwrap()).top
    };
    assert_eq!(of(&ui, "First"), 0);
    let go = ui.renderer().buttons("go").next().unwrap();
    ui.press(go);
    ui.flush();
    assert_eq!(of(&ui, "Second"), 62);
}

/// Every padding at the top that the words lie in, from the window inwards.
fn above(ui: &Runtime<TestRenderer>, words: &str) -> u16 {
    let all = ui.renderer().controls();
    let mut at = all.iter().find(|c| c.text == words);
    let mut sum = 0;
    while let Some(control) = at {
        sum += padding(control).top;
        at = all.iter().find(|c| Some(c.id) == control.parent);
    }
    sum
}

#[component]
fn chapter(page: State<u8>) -> impl View {
    switch_view(
        move || page.get(),
        |n| col! { text(format!("Page {n}")) }.fill(),
    )
    .fill()
}
#[screen]
fn placed_around(before: bool) -> impl View {
    let page = state(|| 0_u8);
    let turn = button("turn").on_press(move || page.inc());
    if before {
        // The container around the branch takes the edges.
        stack! { stack! { chapter(page) }.fill().safe_area(), turn }.fill()
    } else {
        // Here a layer after the branch does.
        #[component]
        fn bar() -> impl View {
            row! { text("Bar") }.safe_bottom()
        }
        stack! { chapter(page), bar(), turn }.fill()
    }
}

#[test]
fn a_branch_never_gets_the_safe_area_twice() {
    for (before, top) in [(true, 62), (false, 0)] {
        let mut ui = open(placed_around(before));
        assert_eq!(above(&ui, "Page 0"), top);
        let turn = ui.renderer().buttons("turn").next().unwrap();
        ui.press(turn);
        ui.flush();
        assert_eq!(above(&ui, "Page 1"), top);
    }
}

#[test]
fn padding_around_layers_holds_the_safe_area_once() {
    let ui = open(stack! { col! { text("In") }.fill() }.padding(8));
    assert_eq!(above(&ui, "In"), 62);
}

#[test]
fn a_list_alone_on_the_screen_keeps_clear_of_the_clock() {
    #[screen]
    fn rows() -> impl View {
        list(0..3)
            .key(|n| *n)
            .render(|n| text(n.to_string()))
            .fill()
    }
    let ui = open(rows());
    assert_eq!(edges(&ui), [(62, 34), (0, 0)]);
}

#[test]
fn a_select_with_a_border_has_room_around_its_words() {
    #[component]
    fn city(boxed: bool) -> impl View {
        let at = state(|| 0_usize);
        let plain = || select("City", ["Kyoto", "Paris"], at);
        if boxed {
            plain().border(1, Color::WHITE).width(200).into_node()
        } else {
            plain().into_node()
        }
    }
    let ui = open(row! { city(true) });
    let p = padding(&ui.renderer().controls()[1]);
    // The border itself is a part of it.
    assert_eq!((p.start, p.top), (13, 11));
    assert_eq!(open(row! { city(false) }).renderer().controls().len(), 2);
}

#[test]
fn a_background_can_be_translucent_everywhere() {
    use rnkit_renderer::Decoration;
    let glass = || Color::WHITE.opacity(0.5);
    let fill = |ui: &Runtime<TestRenderer>| {
        ui.renderer().controls().iter().find_map(|control| {
            control
                .hooks
                .iter()
                .find_map(|hook| hook.get::<Decoration>()?.gradient)
                .map(|gradient| gradient.stops())
        })
    };
    let expected = Some([0x80ff_ffff; 2]);
    macro_rules! all {
        ($($view:expr),* $(,)?) => {$(
            assert_eq!(fill(&open(row! { $view })), expected, "{}", stringify!($view));
        )*};
    }
    all![
        text("a").background(glass()),
        button("a").background(glass()),
        button(text("a")).background(glass()),
        col! { text("a") }.background(glass()),
        stack! { text("a") }.background(glass()),
        when(|| true, || text("a")).background(glass()),
        switch_view(|| 0, |_| text("a")).background(glass()),
        text_field().background(glass()),
        image("a.png").size(20).background(glass()),
    ];
    #[cfg(feature = "canvas")]
    all![canvas().dimensions(20, 20).background(glass())];
}
