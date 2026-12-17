use crate::{
    components::{action, page, width},
    theme::*,
};
use rust_native::prelude::*;

#[screen]
pub fn details() -> impl View {
    let nav = state(navigation);
    page(
        col! {
            text("Details").font_size(28).bold().foreground(INK).heading(1),
            text("Home opened this screen with nav.push. It also has an address, listed in src/router/routes.rs.")
                .font_size(16)
                .foreground(SOFT)
                .lines(0)
                .bind_width(width()),
            view().height(4),
            action("Go back", move || nav.with(|nav| nav.back()).execute()),
        }
        .gap(16),
    )
}
