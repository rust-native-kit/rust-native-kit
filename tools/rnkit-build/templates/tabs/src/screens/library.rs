use crate::components::page;
use rust_native::prelude::*;

#[screen]
pub fn library() -> impl View {
    let current = state(|| 1_u32);
    page(
        "A walk along the river",
        col! {
            text(move || format!("Page {}", current.get())),
            button("Next page").on_press(move || current.inc()),
        }
        .gap(12),
    )
}
