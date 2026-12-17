//! A native animation experiment with independent channels and live interruption.
use rust_native::prelude::*;

#[screen]
pub fn motion() -> impl View {
    let right = state(|| false);
    let count = state(|| 0u32);
    col!{
        text(move||if right.get(){"오른쪽"}else{"왼쪽"}),
        button(move||format!("추억 {}",count.get()))
            .width(120).height(50).radius(15)
            .background(Color::rgb(33,90,187))
            .foreground(Color::WHITE)
            .scale(move||if right.get(){0.88}else{1.0})
            .pressed(|s|s.scale(0.82))
            .opacity(move||if right.get(){0.62}else{1.0})
            .rotation(move||if right.get(){9.0}else{0.0})
            .offset_x(move||if right.get(){34.0}else{-34.0})
            .animation(Animation::ease_in_out().duration_ms(620))
            .animation(Animation::spring().only(Property::Scale))
            .on_press(move||count.inc()),
        row!{
            button("이동").on_press(move||right.set(true)),
            button("돌아오기").on_press(move||animate(Animation::ease_out().duration_ms(360),||right.set(false))),
            button("처음").on_press(move||animate(Animation::instant(),||right.set(false))),
        }.gap(8)
    }.gap(24).width(244)
}
