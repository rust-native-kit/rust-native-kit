//! Adaptive color tokens and an optional preview override.
//! Breakpoints follow the current logical window, even during split-screen use.
use rust_native::prelude::*;

const ACCENT: ColorToken = Token::new(Color::rgb(47, 85, 230), Color::rgb(177, 197, 255))
    .high_contrast(Color::rgb(0, 19, 117), Color::WHITE);
const INK: ColorToken = Token::new(Color::WHITE, Color::rgb(15, 28, 74))
    .high_contrast(Color::WHITE, Color::rgb(0, 0, 0));

#[screen]
pub fn adaptive() -> impl View {
    let env = environment();
    let preview = state(|| None);
    let theme = Theme::preference(preview);
    let count = state(|| 0u32);
    col! {
        text(move||format!("{} · {}",
            if env.size().width>env.size().height {"가로"}else{"세로"},
            match env.width_class(){WidthClass::Compact=>"좁게",WidthClass::Medium=>"보통",WidthClass::Expanded=>"넓게"}
        )),
        button(move||format!("기록 {}개",count.get()))
            .style(|s|s.width(222).height(52).radius(16)
                .foreground(theme.bind(INK)).background(theme.bind(ACCENT)))
            .on_press(move||count.inc()),
        text(move||if theme.appearance().scheme==ColorScheme::Dark{"다크 모드"}else{"라이트 모드"}),
        row!{
            button("반전").on_press(move||{
                let current=theme.appearance();
                let scheme=match current.scheme{ColorScheme::Light=>ColorScheme::Dark,ColorScheme::Dark=>ColorScheme::Light};
                preview.set(Some(Appearance{scheme,..current}))
            }),
            button("시스템").on_press(move||preview.set(None)),
        }.gap(10),
        text(move||format!("{} · {}",
            if env.reduce_motion(){"동작 줄이기"}else{"기본 동작"},
            if env.high_contrast(){"고대비"}else{"기본 대비"})),
    }.gap(12)
}
