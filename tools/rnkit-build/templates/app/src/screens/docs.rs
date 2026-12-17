use crate::{
    components::{page, width},
    theme::*,
};
use rust_native::prelude::*;

const SITE: &str = "https://rust-native-kit.github.io/rust-native-kit";
const PAGES: [(&str, &str, &str); 6] = [
    (
        "First app",
        "Build a small app step by step",
        "start/first-app",
    ),
    ("Layout", "Rows, columns and sizes", "guide/layout"),
    (
        "Controls",
        "Buttons, fields, switches and pickers",
        "guide/controls",
    ),
    (
        "Navigation",
        "Tabs, screens and transitions",
        "guide/navigation",
    ),
    (
        "Animation",
        "Springs, timelines and gestures",
        "guide/animation",
    ),
    (
        "Device features",
        "Clipboard, storage, camera and more",
        "guide/device",
    ),
];

#[screen]
pub fn docs() -> impl View {
    page(
        col! {}
            .children(PAGES.map(|(title, words, path)| link(title, words, path)))
            .gap(12),
    )
}

/// Opens a page of the documentation in the browser.
fn link(title: &'static str, words: &'static str, path: &'static str) -> Pressable {
    let face = row! {
        col! {
            text(title).font_size(17).bold().foreground(INK),
            text(words).font_size(14).foreground(SOFT),
        }
        .align(Align::Start)
        .gap(3),
        spacer(),
        text("→").font_size(18).foreground(ORANGE),
    }
    .padding(18)
    .bind_width(width())
    .radius(18)
    .background(CARD)
    .border(1, EDGE);
    press_feedback(button(face).label(title), 0.97)
        .on_press(move || device::open_link(format!("{SITE}/{path}")))
}
