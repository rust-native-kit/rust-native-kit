//! Native editing and accessible controls in a small reading list.
use rust_native::prelude::*;

#[screen]
pub fn reading() -> impl View {
    let saved = state(|| false);
    let book = state(|| "여름의 책".to_owned());
    let change = move || saved.set(!saved.get());
    col! {
        text("읽고 싶은 책").heading(1).bold().font_size(21).test_id("reading-title"),
        text_field().placeholder("제목을 입력하세요").value(book).width(240)
            .accessibility_label("책 제목").test_id("book-title"),
        button(move||if saved.get(){"삭제"}else{"저장"})
            .accessibility_label(move||book.with(|s|format!("{} {}",s,if saved.get(){"삭제"}else{"저장"})))
            .accessibility_hint(move||if saved.get(){"읽기 목록에서 뺍니다"}else{"읽기 목록에 추가합니다"})
            .test_id("book-action").enabled(move||book.with(|s|!s.trim().is_empty()))
            .on_press(change).min_width(120).min_height(44),
        text(move||if saved.get(){"목록에 저장됨"}else{"목록에 없음"}).font_size(14)
            .accessibility_label(move||if saved.get(){
                book.with(|title|format!("{title}, 목록에 저장됨"))
            }else{String::new()})
            .test_id("book-status"),
    }
    .gap(14).padding(18)
}
