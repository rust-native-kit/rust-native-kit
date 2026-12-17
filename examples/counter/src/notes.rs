use rust_native::prelude::*;

#[screen]
pub fn notes() -> impl View {
    let draft = state(String::new);
    col! {
        text_area().dimensions(252,124)
            .placeholder("오늘의 메모").value(draft)
            .background(Color::rgb(238,242,255))
            .foreground(Color::rgb(32,46,86)).radius(12),
        text(move||draft.with(|s|format!("{}줄 · {}자",s.split('\n').count(),s.chars().count()))),
        row! {
            button("예시").on_press(move||draft.set("오늘\n안녕🙂".into())),
            button("비우기").on_press(move||draft.set(String::new())),
        }.gap(10),
    }
    .gap(12)
}
