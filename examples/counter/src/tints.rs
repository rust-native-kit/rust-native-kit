//! Native buttons with a reusable, state-dependent appearance.
use rust_native::prelude::*;

fn primary(s: ButtonStyle) -> ButtonStyle {
    s.width(230)
        .height(52)
        .radius(16)
        .foreground(Color::WHITE)
        .background(Color::rgb(47, 85, 230))
        .focused(|s| s.foreground(Color::rgb(252, 217, 139)))
        .hovered(|s| s.background(Color::rgb(35, 67, 207)))
        .pressed(|s| s.background(Color::rgb(24, 44, 133)))
        .disabled(|s| {
            s.background(Color::rgb(219, 225, 242))
                .foreground(Color::rgb(71, 82, 121))
        })
}

#[screen]
pub fn tints() -> impl View {
    let enabled = state(|| true);
    let mint = state(|| false);
    let count = state(|| 0u32);
    col! {
        text(move||format!("기록 {}개",count.get())),
        row!{
            button("기록 남기기")
                .style(primary)
                .background(move||if mint.get(){ Color::rgb(15,119,108) }else{ Color::rgb(47,85,230) })
                .enabled(move||enabled.get())
                .on_press(move||count.inc()),
        },
        row!{
            button("색 바꾸기").on_press(move||mint.set(!mint.get())),
            button(move||if enabled.get(){"잠그기"}else{"풀기"}).on_press(move||enabled.set(!enabled.get())),
        }.gap(12)
    }.gap(16)
}
