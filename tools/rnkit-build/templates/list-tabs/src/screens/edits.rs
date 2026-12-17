use rust_native::prelude::*;
use std::cell::Cell;

// Exercise all 64 bits across the JNI and C boundaries, including on removal.
fn key(id: u64) -> u64 {
    (1 << 63) | id
}

#[screen]
pub fn app() -> impl View {
    let picked = state(|| (0u64, 0u32));
    let step = state(|| 0u8);
    let rows = list(0..100_000u64)
        .key(|id| key(*id))
        .row_height(48)
        .render(move |&id| {
            // Local to this mounted cell. A silent rebind resets the count.
            let hits = Cell::new(0);
            let name = format!("Row {id}");
            button(text(name)).label(name.clone())
                .test_id(format!("entry-{id}"))
                .fill_width()
                .height(48)
                .on_press(move || {
                    hits.set(hits.get() + 1);
                    picked.set((id, hits.get()));
                })
        })
        .min_width(1)
        .min_height(1)
        .fill_width()
        .height(272)
        .test_id("rows");
    let handle = rows.handle();
    col! {
        text(move || {
            let (id,n) = picked.get();
            format!("Picked {id} x{n}")
        }).height(32).test_id("result"),
        rows,
        row! {
            text(move || format!("Step {}",step.get())),
            button("Next").on_press(move || {
                match step.get() {
                    0 => handle.scroll_to_key(key(50_000)).unwrap(),
                    1 => {
                        handle.insert_before(key(50_000),[100_000]).unwrap();
                        handle.set_height(key(100_000),64).unwrap();
                        handle.insert_after(key(50_000),[100_001,100_002]).unwrap();
                    }
                    2 => handle.move_after(key(100_001),key(50_001)).unwrap(),
                    3 => handle.move_before(key(50_000),key(100_000)).unwrap(),
                    4 => { handle.remove(key(50_000)).unwrap(); }
                    5 => { handle.remove(key(100_000)).unwrap(); }
                    6 => { handle.remove(key(100_001)).unwrap(); }
                    7 => handle.clear().unwrap(),
                    8 => handle.append([100_001,55,56]).unwrap(),
                    _ => return,
                }
                step.set(step.get()+1);
            }),
        }.height(44).gap(16),
    }
    .width(280)
    .gap(8)
}
