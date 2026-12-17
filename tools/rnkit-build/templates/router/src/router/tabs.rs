use crate::theme::ACCENT;
use rust_native::prelude::*;

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Tab {
    Library,
    Saved,
}

pub fn shell(pages: Tabs<Tab>) -> TabScaffold<Tab> {
    tab_scaffold(pages, |tab| match tab {
        Tab::Library => TabItem::new(
            "Library",
            "Library",
            BarIcon::new("assets/house-muted.png", "house").selected("assets/house-on.png"),
        ),
        Tab::Saved => TabItem::new(
            "Saved",
            "Reading list",
            BarIcon::new("assets/bookmark-muted.png", "bookmark")
                .selected("assets/bookmark-on.png"),
        ),
    })
    .appearance(ColorScheme::Light)
    .back_button("Back", "assets/arrow-left.png")
    .tint(ACCENT)
}
