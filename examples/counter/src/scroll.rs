//! One fixed viewport with a nested, independently scrollable toolbar.
use rust_native::prelude::*;

const ACCENT: Color = Color::rgb(47, 85, 230);
const PAPER: Color = Color::rgb(235, 239, 255);

fn action(title: &'static str, width: u16) -> Button {
    button(title)
        .min_width(width)
        .min_height(48)
        .background(PAPER)
        .foreground(ACCENT)
        .radius(12)
}

fn item(title: &'static str, width: u16, taps: State<u32>) -> Button {
    action(title, width).on_press(move || taps.inc())
}

#[screen]
pub fn scrolling() -> impl View {
    let taps = state(|| 0_u32);
    let saved = state(|| false);
    let edge = state(|| "처음");
    #[cfg(target_arch = "wasm32")]
    let percent = state(|| 0_u32);
    let tools = scroll_view(
        row! {
            item("사진", 88, taps),
            item("스티커", 88, taps),
            item("펜", 88, taps),
            item("색상", 88, taps),
            item("도장", 88, taps),
        }
        .gap(8),
    )
    .horizontal()
    .ios(|s| s.delays_content_touches(false))
    .indicators(false)
    .viewport(248, 48)
    .web(|w| {
        w.class("rnkit-tools")
            .attr("role", "region")
            .attr("aria-label", "편집 도구")
    });
    let pages = scroll_view(
        col! {
            tools,
            item("월요일", 232, taps),
            item("화요일", 232, taps),
            item("수요일", 232, taps),
            item("목요일", 232, taps),
            item("금요일", 232, taps),
            item("토요일", 232, taps),
            stack! {
                item("일요일", 232, taps),
                action("저장", 64)
                    .background(move || if saved.get() { Color::rgb(153,242,221) } else { ACCENT })
                    .foreground(move || if saved.get() { Color::rgb(17,35,55) } else { Color::WHITE })
                    .radius(move || if saved.get() { 24 } else { 12 })
                    .web(|w| w.class("rnkit-save").class_if("saved", move || saved.get()))
                    .on_press(move || {
                        saved.set(!saved.get());
                        taps.update(|v| *v += 10)
                    })
                    .at(Alignment::End),
            },
        }
        .gap(8)
        .padding(8),
    )
    .viewport(264, 188)
    .background(Color::rgb(248, 249, 253))
    .radius(16)
    .ios(|s| s.bounces(false).directional_lock(true).delays_content_touches(false))
    .android(|s| {
        s.over_scroll_mode(OverScrollMode::Never)
            .nested_scrolling(true)
    })
    .macos(|s| s.elasticity(false))
    .windows(|s| s.chaining(false))
    .web(|w| {
        w.class("rnkit-notes")
            .attr("role", "region")
            .attr("aria-label", "한 주의 기록")
            .attr_by("data-edge", move || edge.get())
            .class_if("at-end", move || edge.get() == "끝")
            .css("overscroll-behavior", "contain")
    })
    .on_scroll(move |m| {
        #[cfg(target_arch = "wasm32")]
        percent.set((m.progress() * 100.).round() as u32);
        if m.offset > 0 && m.offset < m.max_offset && edge.get() != "중간" {
            edge.set("중간");
        }
    })
    .on_reach_start(move || edge.set("처음"))
    .on_reach_end(move || edge.set("끝"));
    #[cfg(target_arch = "wasm32")]
    let pages = pages.web(|w| w.css_by("--read-percent", move || format!("{}%", percent.get())));
    let scroll = pages.handle();
    col! {
        pages,
        row! {
            action("처음", 64).on_press(move || scroll.scroll_to_start()),
            text(move || format!("{} · {}",edge.get(),taps.get())).min_width(96),
            action("끝", 64).on_press(move || scroll.scroll_to_end()),
        }.gap(12),
    }
    .gap(12)
}
