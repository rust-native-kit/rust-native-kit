use crate::components::page;
use rust_native::prelude::*;

#[screen]
pub fn story() -> impl View {
    let nav = navigation();
    page(
        "A walk along the river",
        col! {
            text("The path starts at the old bridge."),
            button("Finish reading").on_press(move || nav.back()),
        }
        .gap(12),
    )
}
