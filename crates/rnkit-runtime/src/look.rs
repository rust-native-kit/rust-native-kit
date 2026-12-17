//! Copies for the development tools of what the app writes to its views.
use rnkit_core::{Hook, ViewId};
use rnkit_renderer::{ContentLayout, Decoration, Layout, Paint, TextStyle};

pub(super) fn created(id: ViewId, layout: Layout) {
    if layout.padding > 0 || layout.gap > 0 {
        rnkit_inspect::look(id, |look| {
            look.padding = (layout.padding > 0).then_some([layout.padding; 4]);
            look.gap = layout.gap;
        });
    }
}
pub(super) fn text(id: ViewId, value: &str) {
    rnkit_inspect::look(id, |look| look.text = Some(value.to_owned()));
}
pub(super) fn level(id: ViewId, value: u16) {
    rnkit_inspect::look(id, |look| look.value = Some(value));
}
pub(super) fn enabled(id: ViewId, value: bool) {
    rnkit_inspect::look(id, |look| look.enabled = Some(value));
}
pub(super) fn paint(id: ViewId, paint: Paint) {
    rnkit_inspect::look(id, |look| {
        look.foreground = paint.foreground.map(|color| color.argb() & 0xffffff);
        look.background = paint.background.map(|color| color.argb() & 0xffffff);
        look.radius = paint.radius;
    });
}
pub(super) fn configure(id: ViewId, hook: &Hook) {
    if let Some(drawn) = hook.get::<Decoration>() {
        let rgb = |color: rnkit_renderer::Color| color.argb() & 0xffffff;
        rnkit_inspect::look(id, |look| {
            look.background = drawn.fill.map(rgb);
            look.gradient = drawn
                .gradient
                .map(|g| (rgb(g.from), rgb(g.to), g.direction as u8));
            look.border = drawn.border.map(|(width, color)| (width, rgb(color)));
            look.radius = drawn.radius;
            look.elevation = drawn.elevation;
        });
    } else if let Some(space) = hook.get::<ContentLayout>() {
        let p = space.padding;
        rnkit_inspect::look(id, |look| {
            look.padding = Some([p.top, p.end, p.bottom, p.start]);
            look.gap = space.gap;
        });
    } else if let Some(style) = hook.get::<TextStyle>() {
        rnkit_inspect::look(id, |look| {
            look.font_size = Some(style.size);
            look.font_weight = Some(style.weight as u16);
        });
    } else {
        rnkit_inspect::configured(id, hook);
    }
}
