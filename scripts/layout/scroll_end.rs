use rust_native::prelude::*;

/// Keep the scroll view mounted while its parent changes the available
/// height, just as a composer does when the software keyboard opens.
#[screen]
pub fn app() -> impl View {
    let inset = state(|| 0u16);
    let feed = scroll_view(
        col! {
            text("First").test_id("first").height(40),
            text("Middle").height(120),
            text("Last").test_id("last").height(40),
        }
        .fill_width(),
    );
    let position = feed.handle();
    col! {
        col! {
            text("Header").test_id("header").height(28),
            feed.fill_width().grow(1),
            text("Footer").test_id("footer").height(28),
        }.dimensions(280, 256).padding_edges(0, 0, 0, move || inset.get()),
        row! {
            button("End").on_press(move || position.scroll_to_end()),
            button("Top").on_press(move || position.scroll_to_start()),
        }.gap(8),
        row! {
            button("Short").on_press(move || inset.set(100)),
            button("Tall").on_press(move || inset.set(60)),
        }.gap(8),
    }
    .gap(12)
}
