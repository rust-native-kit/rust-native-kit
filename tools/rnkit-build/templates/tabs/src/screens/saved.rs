use crate::components::page;
use rust_native::prelude::*;

#[screen]
pub fn saved() -> impl View {
    let saved = state(|| false);
    page(
        "Reading list",
        col! {
            text(move || if saved.get() { "One saved story" } else { "No saved stories" }),
            switch("Save this story").value(saved),
        }
        .gap(12),
    )
}
