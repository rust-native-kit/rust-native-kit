use crate::theme::{ORANGE, PAPER};
use rust_native::prelude::*;

/// The width of the content: the window without its margins, but never too wide.
pub fn width() -> impl Fn() -> u16 + Copy {
    let window = environment();
    move || match window.width() as u16 {
        0 => 340,
        width => width.saturating_sub(40).clamp(240, 480),
    }
}

/// A page that scrolls below the header.
pub fn page(body: impl View) -> ScrollView {
    let body = col! { body }.bind_width(width());
    scroll_view(col! { body }.fill_width().padding_edges(0, 24, 0, 40))
        .indicators(false)
        .fill()
        .background(PAPER)
}

/// The main button of a page.
pub fn action(title: &'static str, press: impl Fn() + 'static) -> Button {
    button(title)
        .bind_dimensions({
            let wide = width();
            move || (wide(), 52)
        })
        .radius(16)
        .background(ORANGE)
        .foreground(Color::WHITE)
        .pressed(|s| s.scale(0.97))
        .animation(Animation::spring())
        .on_press(press)
}
