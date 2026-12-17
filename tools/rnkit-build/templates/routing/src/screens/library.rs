use crate::{components::page, router::routes};
use rust_native::prelude::*;

#[screen]
pub fn library() -> impl View {
    let nav = navigation();
    let read = button("Read story").on_press(move || {
        nav.push(super::story())
            .title("River walk")
            .path(routes::FEATURED)
    });
    page("Weekend reading", read)
}
