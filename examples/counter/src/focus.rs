use rust_native::prelude::*;

#[screen]
pub fn focus() -> impl View {
    let title = state(String::new);
    let note = state(String::new);
    let line = text_field().placeholder("글 제목").width(244).value(title);
    let area = text_area()
        .placeholder("내용")
        .dimensions(244, 94)
        .value(note);
    let heading = line.handle();
    let body = area.handle();
    col! {
        row! {
            button("제목").on_press(move || heading.focus()),
            button("본문").on_press(move || {
                if note.with(String::is_empty) {
                    note.set("오늘의 기록🙂".into());
                }
                body.select_all();
            }),
            button("완료").on_press(move || {
                heading.blur();
                body.blur();
            }),
        }.gap(8),
        line,
        area,
        text(move || format!("제목 {}자 · 본문 {}자",
            title.with(|s|s.chars().count()),note.with(|s|s.chars().count()))),
    }
    .gap(10)
}
