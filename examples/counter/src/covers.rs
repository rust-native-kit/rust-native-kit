//! A private visual design, hosted by a single native accessible action.
use rust_native::prelude::*;

#[screen]
pub fn covers() -> impl View {
    let ink = state(|| true);
    let cover = col! {
        text("12월의 기록").foreground(Color::WHITE)
            .font_size(14).font_weight(FontWeight::Medium),
        text("겨울 산책").foreground(Color::WHITE).font_size(23).bold(),
    }
    .dimensions(252, 112)
    .gap(5)
    .padding(16)
    .background(Color::rgb(18, 119, 101))
    .gradient(move || {
        ink.get().then(|| {
            LinearGradient::new(Color::rgb(40, 85, 207), Color::rgb(131, 53, 168)).horizontal()
        })
    })
    .border(2, move || {
        if ink.get() {
            Color::rgb(154, 176, 250)
        } else {
            Color::rgb(127, 212, 180)
        }
    })
    .radius(20)
    .elevation(move || if ink.get() { 8 } else { 0 });
    col! {
        button(cover).label("표지 바꾸기").on_press(move||ink.set(!ink.get())),
        text(move||if ink.get(){"보라 표지"}else{"초록 표지"}).font_size(14),
    }
    .gap(20)
    .padding(12)
}
