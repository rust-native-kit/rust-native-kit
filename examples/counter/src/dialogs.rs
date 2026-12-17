//! One typed picker presented as a dialog or as a sheet. Neither recreates the caller.
use rust_native::prelude::*;

#[screen(result = &'static str)]
fn palette() -> impl View {
    let blue = navigation();
    let mint = blue.clone();
    let cancel = blue.clone();
    col! {
        text("표지 색을 골라 주세요"),
        row! {
            button("코발트").on_press(move||blue.finish("코발트")),
            button("민트").on_press(move||mint.finish("민트")),
        }.gap(12),
        button("취소").on_press(move||cancel.back()),
    }
    .gap(16)
}

#[screen]
pub fn dialogs() -> impl View {
    let selected = state(|| "기본");
    let count = state(|| 0u32);
    let nav = navigation();
    let other = nav.clone();
    let accept = move |value| {
        if let Some(color) = value {
            selected.set(color);
        }
        count.inc()
    };
    col! {
        stack! { text(move||format!("표지 · {}",selected.get())).foreground(Color::WHITE) }
            .dimensions(228,82).radius(16)
            .background(move||match selected.get(){
                "코발트"=>Color::rgb(47,85,230),
                "민트"=>Color::rgb(15,119,108),
                _=>Color::rgb(49,59,84),
            }),
        row! {
            button("대화상자").on_press(move||nav.present(modal(palette()).title("표지 선택")).on_result(accept)),
            button("시트").on_press(move||other.present(sheet(palette()).title("표지 선택")).on_result(accept)),
        }.gap(12),
        text(move||format!("닫은 횟수 {}",count.get())),
    }.gap(18)
}
