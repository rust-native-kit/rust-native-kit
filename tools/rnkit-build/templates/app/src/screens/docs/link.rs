use crate::theme::*;
use rust_native::prelude::*;

const SITE: &str = "https://rust-native-kit.github.io/rust-native-kit";

/// Opens a page of the documentation in the browser.
#[component]
pub(super) fn link(title: &'static str, words: &'static str, path: &'static str) -> impl View {
    let face = row! {
        col! {
            text(title).font_size(17).bold().foreground(INK),
            text(words).font_size(14).foreground(SOFT).lines(0).fill_width(),
        }
        .align(Align::Start)
        .gap(3)
        .grow(1),
        text("→").font_size(18).foreground(ORANGE),
    }
    .padding(18)
    .fill_width()
    .radius(18)
    .background(CARD)
    .border(1, EDGE);
    press_feedback(button(face).fill_width().label(title), 0.97)
        .on_press(move || device::open_link(format!("{SITE}/{path}")))
}
