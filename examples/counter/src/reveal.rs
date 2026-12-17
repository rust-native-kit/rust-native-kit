//! A staggered toolbar reveal. Each handle refers to the same native control
//! through playback, seeking, interruption and a replay.
use rust_native::prelude::*;

#[screen]
pub fn reveal() -> impl View {
    let status = state(|| "시작 전".to_owned());
    let completions = state(|| 0u32);
    let mut bar = view()
        .width(228)
        .padding(14)
        .radius(18)
        .background(Color::rgb(37, 71, 165))
        .child(text("오늘의 도구").foreground(Color::WHITE));
    let mut tools = row! {
        text("연필").foreground(Color::rgb(23,47,109)),text("펜").foreground(Color::rgb(23,47,109)),text("지우개").foreground(Color::rgb(23,47,109)),text("색상").foreground(Color::rgb(23,47,109))
    }.gap(18).padding(12).radius(14).background(Color::rgb(224,234,252));
    let main = bar.handle().motion();
    let icons = tools.handle().motion();
    let reveal = Timeline::new()
        .together([
            main.opacity(0.28, 1.)
                .using(Animation::linear().duration_ms(800)),
            main.offset_x(-14., 0.).duration_ms(800),
        ])
        .together([
            icons.scale(0.88, 1.).spring().duration_ms(560),
            icons.opacity(0.16, 1.).duration_ms(370),
        ])
        .on_finish(move || {
            completions.inc();
            status.set(format!("완료 {}", completions.get()));
        });
    col! {
        text(move||status.get()),
        bar,
        tools,
        row!{
            button("재생").on_press(move||{status.set("재생 중".into()); reveal.play()}),
            button("멈춤").on_press(move||{
                if reveal.is_playing(){ reveal.pause(); status.set("일시정지".into()) }
            }),
            button("계속").on_press(move||{
                if status.with(|s|s=="일시정지" || s=="절반"){
                    status.set("재생 중".into());reveal.resume()
                }
            })
        }.gap(10),
        row!{
            button("절반").on_press(move||{reveal.progress(0.5);status.set("절반".into())}),
            button("되감기").on_press(move||{status.set("되감는 중".into());reveal.reverse()}),
            button("취소").on_press(move||{reveal.cancel();status.set("취소됨".into())})
        }.gap(10),
    }
    .gap(12)
}
