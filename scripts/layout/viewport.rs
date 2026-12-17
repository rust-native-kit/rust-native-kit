use rust_native::prelude::*;

#[screen]
pub fn app() -> impl View {
    let edge = state(|| 8u16);
    let selected = state(|| 0u64);
    let next = state(|| 100_000u64);
    let rows = list(0..100_000u64)
        .key(|id| *id)
        .row_height(32)
        .render(move |&id| {
            let name = format!("Row {id}");
            button(text(name)).label(name.clone())
                .test_id(format!("entry-{id}"))
                .fill_width()
                .height(32)
                .on_press(move || selected.set(id))
        })
        .follow_end(Follow::WhenAtEnd)
        .min_width(1)
        .min_height(1)
        .fill_width()
        .test_id("viewport");
    let end = rows.handle();
    let append = rows.handle();
    stack! {
        col! {
            text(move || format!("Picked {}",selected.get())).height(32),
            rows.grow(1),
            row! {
                button("Size").on_press(move || edge.set(if edge.get() == 8 {32} else {8})),
                button("End").on_press(move || end.scroll_to_end()),
                button("Add").on_press(move || {
                    let id = next.get();
                    append.append([id]).unwrap();
                    next.set(id+1);
                }),
            }.gap(4).height(44),
        }.dimensions(280,352).gap(6).padding(move || edge.get()),
    }
    .fill()
}
