//! A dozen in-flow choices and an independently virtualized gallery.
use rust_native::prelude::*;

const BLUE: Color = Color::rgb(47, 85, 230);
const INK: Color = Color::rgb(32, 46, 86);
const PALE: Color = Color::rgb(237, 241, 254);

#[component]
fn tile(n: u64, selected: State<u64>) -> impl View {
    let label = format!("기록 {n}");
    let body = text(n.to_string()).foreground(move || {
        if selected.get() == n {
            Color::WHITE
        } else {
            INK
        }
    });
    button(body)
        .label(label)
        .radius(14)
        .background(move || if selected.get() == n { BLUE } else { PALE })
        .on_press(move || selected.set(n))
}

#[screen]
pub fn calendar_grid() -> impl View {
    let selected = state(|| 3_u64);
    col! {
        text(move || format!("선택 {}",selected.get())),
        grid(1..=11_u64).columns(4).cell_size(62,48).column_gap(8).row_gap(6)
            .render(move |&n| tile(n, selected)),
    }
    .gap(14)
}

#[screen]
pub fn gallery() -> impl View {
    let selected = state(|| 1_u64);
    let cells = grid(1..=100_000_u64)
        .key(|n| *n)
        .columns(3)
        .cell_size(84, 60)
        .gap(8)
        .render(move |&n| tile(n, selected))
        .height(272);
    let start = cells.handle();
    let end = start.clone();
    let add = start.clone();
    let next = state(|| 100_001u64);
    col! {
        text(move ||format!("선택 {}",selected.get())),
        cells,
        row! {
            button("처음").on_press(move ||start.scroll_to_start()),
            button("끝").on_press(move ||end.scroll_to_end()),
            button("추가").on_press(move ||{
                let n=next.get();
                add.append(n..n+3).unwrap();
                next.set(n+3);
                add.scroll_to_end();
            })
        }.gap(12),
    }
    .gap(14)
}
