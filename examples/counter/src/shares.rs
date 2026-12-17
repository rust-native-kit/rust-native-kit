//! Fixed edges with flexible space and proportional tracks on both axes.
use rust_native::prelude::*;

#[component]
fn tile(label: &'static str, chosen: State<&'static str>) -> impl View {
    let blue = Color::rgb(47, 85, 230);
    let soft = Color::rgb(231, 237, 255);
    let title = text(label).foreground(move || {
        if chosen.get() == label {
            Color::WHITE
        } else {
            blue
        }
    });
    button(title)
        .label(label)
        .background(move || if chosen.get() == label { blue } else { soft })
        .radius(10)
        .on_press(move || chosen.set(label))
}

#[screen]
pub fn shares() -> impl View {
    let chosen = state(|| "둘");
    col! {
        row! {
            text("시작").dimensions(52,32),
            spacer(),
            text("끝").dimensions(52,32),
        }.width(264),
        row! {
            tile("하나",chosen).height(48).grow(1),
            tile("둘",chosen).height(48).grow(2),
        }.gap(6).width(264),
        col! {
            tile("상단",chosen).width(264).grow(1),
            tile("하단",chosen).width(264).grow(2),
        }.gap(6).height(150),
    }
    .gap(18)
}
