use rust_native::prelude::*;

#[component]
fn heading() -> impl View {
    text("Chapter").test_id("paper.heading").dimensions(72, 32)
}

#[screen]
pub fn app() -> impl View {
    let edge = state(|| 14u16);
    stack! {
        col! {
            heading().fill_width(),
            stack! {
                text("Inside").test_id("paper.inner")
                    .fill().at(Alignment::TopStart)
                    .inset().start(12).end(4).top(4).bottom(4),
            }.dimensions(216,48).padding(4),
            row! {
                text("Side").test_id("paper.side").width(80).fill_height(),
                text("Fixed").test_id("paper.fixed").fill().dimensions(80,32),
            }.dimensions(190,68).gap(8).padding(8),
            row! {
                button("Tight").on_press(move || edge.set(24)),
                button("Reset").on_press(move || edge.set(14)),
            }.gap(10),
            // Neither group has intrinsic metrics of its own. Only the
            // second group should take the height left after the heading.
            col! {
                col! {
                    text("Upcoming").height(20).test_id("paper.upcoming"),
                    stack! {text("Date").height(28).fill_width().test_id("paper.date")}.fill_width(),
                }.fill_width(),
                stack! {
                    col! {spacer(), text("Empty").height(20).test_id("paper.empty"), spacer()}.fill(),
                }.fill_width().grow(1),
            }.height(196).fill_width(),
        }.width(276).gap(6).padding(move || edge.get()),
    }
    .fill()
}
