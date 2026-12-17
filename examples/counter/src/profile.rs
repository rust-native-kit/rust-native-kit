//! A fixed avatar and native action leave only the middle label flexible.
//! The complete title stays with the native control at either scale.
use rust_native::prelude::*;

const TITLE: &str = "시원과 지은이 함께 기록하는 아주 긴 이름의 여행 다이어리";

#[screen]
pub fn profile() -> impl View {
    let expanded = state(|| false);
    let count = state(|| 0u32);
    let tint = Token::new(Color::rgb(45, 72, 192), Color::rgb(168, 188, 255));
    let caption = Theme::system().bind(tint);
    col! {
        text("공유 중인 다이어리").font_size(13).font_weight(FontWeight::Semibold)
            .text_align(TextAlign::Start).width(268).foreground(caption),
        row! {
            view().size(40).background(Color::rgb(54,79,205)).radius(20)
                .child(text("시").font_size(17).bold().foreground(Color::WHITE)),
            text(TITLE).text_style(move||{
                let base=TextStyle::new().text_align(TextAlign::Start).ellipsis();
                if expanded.get() { base.font_size(20).bold().lines(2) }
                else { base.font_size(16).font_weight(FontWeight::Medium) }
            }).grow(1),
            button("설정").width(64).on_press(move||count.inc()),
        }.gap(10).width(268),
        row! {
            button(move||if expanded.get(){"한 줄로"}else{"크게 보기"})
                .on_press(move||expanded.set(!expanded.get())),
            text(move||format!("열기 {}회",count.get())).font_size(14).text_align(TextAlign::End).grow(1),
        }.gap(12).width(268),
    }.gap(14)
}
