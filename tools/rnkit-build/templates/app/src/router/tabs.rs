use crate::{components::width, theme::ORANGE};
use rust_native::prelude::*;

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Tab {
    Home,
    Docs,
}

/// The header and the tab bar.
pub fn shell(pages: Tabs<Tab>) -> TabScaffold<Tab> {
    tab_scaffold(pages, |tab| {
        let (title, icon, symbol) = match tab {
            Tab::Home => ("Home", "house", "house"),
            Tab::Docs => ("Docs", "compass", "safari"),
        };
        let icon = BarIcon::new(format!("assets/{icon}-muted.png"), symbol)
            .selected(format!("assets/{icon}-on.png"));
        TabItem::new(title, title, icon)
    })
    .content_width(width())
    .back_button("Back", "assets/arrow-left.png")
    .tint(ORANGE)
}
