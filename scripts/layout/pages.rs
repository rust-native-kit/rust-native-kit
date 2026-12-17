use rust_native::prelude::*;

fn screen_body(title: &'static str, action: impl View) -> impl View {
    stack! {
        text(title).test_id("caption").fill_width().height(40).at(Alignment::TopStart),
        text("Body").test_id("paper").fill().inset().top(40).bottom(56),
        action.at(Alignment::BottomEnd),
    }
    .fill()
}

#[screen]
fn detail() -> impl View {
    let nav = navigation();
    screen_body("Detail", button("Close").on_press(move || nav.back()))
}

#[screen]
fn chapter(title: &'static str) -> impl View {
    let nav = navigation();
    screen_body(title, button("Open").on_press(move || nav.push(detail())))
}

#[screen]
pub fn app() -> impl View {
    let margin = state(|| 0u16);
    let pages = tabs().tab(0, chapter("First")).tab(1, chapter("Second"));
    let bar = pages.handle();
    col! {
        row! {
            button("One").on_press(move || bar.select(0)),
            button("Two").on_press(move || bar.select(1)),
            button("Inset").on_press(move || margin.set(12)),
            button("Full").on_press(move || margin.set(0)),
        }.gap(4).height(44),
        col! { pages.fill_width().grow(1) }.dimensions(284, 376).padding(move || margin.get()),
    }
    .gap(4)
}
