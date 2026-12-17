use rust_native::prelude::*;

#[screen]
pub fn app() -> impl View {
    let edge = state(|| 8u16);
    col! {
        stack! {
            text("Cover").test_id("cover").fill(),
        }.dimensions(272, 100)
            .padding(edge)
            .border(2, Color::rgb(54, 72, 122)),
        stack! {
            text("Title").test_id("title").height(28).fill_width().at(Alignment::TopStart),
            text("Summary").test_id("summary").fill().inset().top(32),
        }.dimensions(272, 142)
            .padding_edges(edge, 6, move || edge.get() + 4, 10),
        row! {
            text("Tags").test_id("tags").fill_height().grow(1),
        }.dimensions(272, 76)
            .padding_x(edge)
            .padding_y(move || edge.get() / 2),
        row! {
            button("More").on_press(move || edge.set(24)),
            button("None").on_press(move || edge.set(0)),
            button("Reset").on_press(move || edge.set(8)),
        }.height(44).gap(8),
    }
    .gap(8)
}
