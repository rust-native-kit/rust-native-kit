use crate::components::page;
use rust_native::prelude::*;

#[screen]
pub fn saved() -> impl View {
    page(
        "The reading list is empty",
        text("Open the featured story from the toolbar."),
    )
}
