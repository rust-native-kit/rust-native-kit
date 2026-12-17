use crate::theme::{GAP, INK};
use rust_native::prelude::*;

pub fn page(title: &'static str, body: impl View) -> impl View {
    col! {
        text(title).bold().font_size(23).foreground(INK).heading(1),
        body,
    }
    .gap(GAP)
    .padding(20)
    .fill()
}
