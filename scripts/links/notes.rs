use crate::components::page;
use rust_native::prelude::*;

#[screen]
fn note_options() -> impl View {
    let nav = navigation();
    col! {
        text("Reading options"),
        button("Done").on_press(move || nav.back()),
    }
    .gap(16)
}

#[screen]
pub fn story() -> impl View {
    let nav = navigation();
    let show = nav.clone();
    let draft = state(String::new);
    page(
        "A walk along the river",
        col! {
            text("The path starts at the old bridge."),
            text_field()
                .placeholder("Reading note")
                .test_id("reading-note")
                .value(draft)
                .width(210)
                .min_height(44),
            button("Options").on_press(move || show.present(modal(note_options())).on_result(|_| {})),
            button("Finish reading").on_press(move || nav.back()),
            scroll_view(col! {
                text("Part one").height(112),
                text("Part two").height(112),
                text("Part three").height(112),
                text("End of story").height(112),
            }).viewport(228, 135),
        }
        .gap(12),
    )
}
