use rust_native::prelude::*;

#[screen]
pub fn app() -> impl View {
    let picked = state(|| 0u64);
    col! {
        text(move || format!("Choice {}", picked.get())).test_id("choice").height(32),
        list(1..=6u64)
            .key(|id| *id)
            .row_height(48)
            .render(move |&id| {
                let name = format!("Cell {id}");
                button(text(name)).label(name.clone())
                    .fill_width()
                    .height(48)
                    .test_id(format!("cell-{id}"))
                    .on_press(move || picked.set(id))
            })
            .min_width(1)
            .min_height(1)
            .height(240)
            .width(232)
            .test_id("cells"),
    }
    .gap(8)
}
