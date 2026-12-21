use crate::theme::{ORANGE, PAPER};
use rust_native::prelude::*;

/// A page that scrolls below the header.
pub fn page(body: impl SizeExt) -> ScrollView {
    let content = body.fill_width().max_width(480);
    scroll_view(col! { content }.fill_width().padding_edges(20, 24, 20, 40))
        .indicators(false)
        .fill()
        .background(PAPER)
}

/// The main button of a page.
pub fn action(title: &'static str, press: impl Fn() + 'static) -> Button {
    button(title)
        .fill_width()
        .height(52)
        .radius(16)
        .background(ORANGE)
        .foreground(Color::WHITE)
        .pressed(|s| s.scale(0.97))
        .animation(Animation::spring())
        .on_press(press)
}
