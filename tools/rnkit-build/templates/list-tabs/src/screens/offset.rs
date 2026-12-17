use rust_native::prelude::*;

#[screen]
pub fn app() -> impl View {
    let step = state(|| 0u8);
    let rows = list(0..100_000u64)
        .key(|id| *id)
        .row_height(48)
        .render(|&id| {
            let name = format!("Row {id}");
            button(text(name)).label(name.clone())
                .test_id(format!("entry-{id}"))
                .height(48)
                .fill_width()
                .on_press(|| {})
        })
        .preserve_scroll_position(false)
        .min_width(1)
        .min_height(1)
        .fill_width()
        .height(272);
    let handle = rows.handle();
    col! {
        text(move || format!("Step {}",step.get())).height(32).test_id("result"),
        rows,
        button("Next").on_press(move || {
            match step.get() {
                0 => handle.scroll_to_key(50_000).unwrap(),
                1 => handle.set_height(49_997,80).unwrap(),
                2 => handle.insert_before(49_999,[100_000]).unwrap(),
                3 => { handle.remove(49_997).unwrap(); }
                4 => {
                    handle.set_height(50_001,80).unwrap();
                    handle.move_before(50_001,49_999).unwrap();
                }
                5 => handle.move_after(50_001,50_002).unwrap(),
                6 => handle.prepend([100_001]).unwrap(),
                _ => return,
            }
            step.set(step.get()+1);
        }),
    }
    .width(280)
    .gap(8)
}
