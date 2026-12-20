//! Replace just one part of a screen, preserving a draft outside it.
use rust_native::prelude::*;

#[screen]
pub fn regions() -> impl View {
    let editing = state(|| false);
    let draft = state(String::new);
    let next = state(|| false);
    col!{
        text("오늘의 장면"),
        when(move||editing.get(),move||text_field().placeholder("한 줄 쓰기").value(draft).width(218))
            .otherwise(move||text(move||draft.with(|s|if s.is_empty(){"하루 한 줄".to_owned()}else{s.clone()}))),
        switch_view(move||next.get(),|evening|{
            let likes=state(||0u32);
            let name=if evening{"저녁"}else{"아침"};
            button(move||format!("{name} · 공감 {}",likes.get()))
                .width(172).height(44).radius(14)
                .background(if evening{Color::rgb(44,53,106)}else{Color::rgb(32,103,93)})
                .foreground(Color::WHITE)
                .on_press(move||likes.inc())
        }),
        row!{
            button(move||if editing.get(){"완료"}else{"편집"}).on_press(move||editing.set(!editing.get())),
            button("예시").on_press(move||draft.set("봄날의 산책".into())),
            button("다른 장면").on_press(move||next.set(!next.get())),
        }.gap(8)
    }.gap(14)
}
