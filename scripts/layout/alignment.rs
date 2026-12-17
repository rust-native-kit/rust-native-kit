use rust_native::prelude::*;

#[screen]
pub fn app() -> impl View {
    let edge = state(|| Align::Start);
    let style = derived(move || TextStyle::new().vertical_align(edge.get()));
    col! {
        text("Alignment").test_id("sample.default").dimensions(192, 64),
        text("Alignment").text_style(style).test_id("sample.moving").dimensions(192, 64),
        text("첫 줄\n둘째 줄").text_style(style).font_size(16).lines(2)
            .test_id("sample.wrapped").dimensions(192, 74),
        text("Alignment").text_align(TextAlign::End).vertical_align(Align::End)
            .test_id("sample.explicit").dimensions(192, 64),
        row! {
            button("Middle").on_press(move || edge.set(Align::Center)),
            button("End").on_press(move || edge.set(Align::End)),
        }.gap(12),
        text(move || match edge.get() {
            Align::Start => "First", Align::Center => "Second", Align::End => "Third"
        }),
    }
    .gap(6)
    .padding(8)
}
