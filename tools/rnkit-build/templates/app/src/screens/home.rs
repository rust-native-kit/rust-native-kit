use crate::{
    components::{action, page, width},
    router::routes,
    theme::*,
};
use rust_native::prelude::*;

#[screen]
pub fn home() -> impl View {
    let nav = state(navigation);
    let open = move || {
        nav.with(|nav| {
            nav.push(super::details())
                .title("Details")
                .path(routes::DETAILS)
                .send()
        });
    };
    page(
        col! {
            image("assets/logo.png").size(112).alt("Rust Native Kit"),
            text("__NAME__").font_size(30).bold().foreground(INK).heading(1),
            text("Native apps, written in Rust. One codebase for iOS, Android, macOS, Windows and the web.")
                .font_size(16)
                .foreground(SOFT)
                .lines(0)
                .bind_width(width()),
            text("Edit src/screens/home.rs and save. This screen follows.")
                .font_size(16)
                .foreground(SOFT)
                .lines(0)
                .bind_width(width()),
            view().height(4),
            action("Open details", open),
        }
        .gap(16),
    )
}
