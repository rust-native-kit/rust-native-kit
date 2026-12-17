//! Native keyboard, pointer and touch editing with two-way bindings.
use rust_native::prelude::*;

#[screen]
pub fn levels() -> impl View {
    let enabled = state(|| true);
    let level = state(|| 35_u16);
    col! {
        row! {
            text("효과음"),
            switch("효과음 사용").value(enabled)
        }.gap(18),
        text(move||if enabled.get() {format!("음량 {}%",level.get())}else{"음소거".into()}),
        slider("음량").range(5..=100).value(level).enabled(move||enabled.get()).width(224),
        progress("현재 음량").value(move||if enabled.get(){level.get()}else{0}).width(224),
        button("초기화").on_press(move||{enabled.set(true);level.set(35)}),
    }
    .gap(12)
}
