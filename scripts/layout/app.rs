use rust_native::prelude::*;

#[screen]
pub fn app() -> impl View {
    let spacing = state(|| 12_u16);
    col! {
        text("Layout").test_id("note.header").dimensions(196, 32),
        row! {
            text("Cover").test_id("note.cover").dimensions(88, 36),
            text("Title").test_id("note.title").dimensions(96, 36),
        }
        .gap(spacing),
        button("Expand").on_press(move || spacing.set(24)),
        button("Reset").on_press(move || spacing.set(12)),
    }
    .gap(10)
    .padding(12)
}
