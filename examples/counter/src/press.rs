//! A single action covers each card, including the icon and both lines of text.
use rust_native::prelude::*;

const BLUE: Color = Color::rgb(47, 85, 230);
const INK: Color = Color::rgb(25, 39, 80);
const MUTED: Color = Color::rgb(84, 98, 124);

#[component]
fn card(
    number: &'static str,
    title: &'static str,
    caption: &'static str,
    enabled: State<bool>,
    count: State<u32>,
) -> impl View {
    let interaction = state(PressState::default);
    let body = row! {
        view().min_width(40).min_height(40).radius(14)
            .background(move || if enabled.get() {BLUE} else {MUTED})
            .child(text(number).foreground(Color::WHITE)),
        col! {
            text(title).foreground(INK),
            text(caption).foreground(MUTED),
        }.min_width(154).gap(3),
    }
    .gap(12)
    .padding(12);
    button(body)
        .label(title)
        .min_width(248)
        .min_height(76)
        .radius(18)
        .enabled(move || enabled.get())
        .on_interaction(move |next| interaction.set(next))
        .background(move || {
            let state = interaction.get();
            if !enabled.get() {
                Color::rgb(237, 238, 242)
            } else if state.pressed {
                Color::rgb(175, 196, 255)
            } else if state.focused {
                Color::rgb(211, 222, 255)
            } else if state.hovered {
                Color::rgb(224, 232, 255)
            } else {
                Color::rgb(240, 244, 255)
            }
        })
        .web(|w| {
            w.class("journal-card")
                .class_if("is-down", move || interaction.get().pressed)
                .class_if("is-over", move || interaction.get().hovered)
                .class_if("has-focus", move || interaction.get().focused)
        })
        .on_press(move || count.inc())
}

/// Exercise the same interaction contract as rows leave and re-enter a native list.
#[screen]
pub fn press_list() -> impl View {
    let selected = state(|| 0_u64);
    let rows = list(1..=1000_u64)
        .key(|n| *n)
        .row_height(68)
        .render(move |n| {
            let n = *n;
            button(row! {text("기록"),text(n.to_string())}.gap(8))
                .label(format!("기록 {n}"))
                .min_width(210)
                .min_height(54)
                .background(move || {
                    if selected.get() == n {
                        Color::rgb(194, 212, 255)
                    } else {
                        Color::rgb(240, 244, 255)
                    }
                })
                .radius(12)
                .on_press(move || selected.set(n))
        })
        .min_height(272);
    let start = rows.handle();
    let end = rows.handle();
    col! {
        rows,
        row!{
            button("처음").on_press(move ||start.scroll_to_start()),
            text(move ||format!("선택 {}",selected.get())).min_width(100),
            button("마지막").on_press(move ||end.scroll_to_end())
        }.gap(8)
    }
    .gap(10)
}

#[screen]
pub fn pressing() -> impl View {
    let enabled = state(|| true);
    let count = state(|| 0_u32);
    let cards = scroll_view(
        col! {
            card("01", "오늘의 기록", "데일리 다이어리", enabled,count),
            card("02", "함께한 순간", "사진 모아보기", enabled,count),
            card("03", "다음 약속", "이번 주 일정", enabled,count),
            card("04", "작은 메모", "자유장", enabled,count),
        }
        .gap(10)
        .padding(6),
    )
    .viewport(278, 196)
    .web(|w| {
        w.class("journal")
            .attr("role", "region")
            .attr("aria-label", "기록 목록")
    });
    col! {
        cards,
        row! {
            text(move || format!("실행 {}회",count.get())).min_width(114),
            button(move || if enabled.get() {"잠그기"} else {"잠금 해제"})
                .min_width(112).min_height(48)
                .background(INK).foreground(Color::WHITE).radius(16)
                .on_press(move || enabled.set(!enabled.get())),
        }.gap(16),
    }
    .gap(12)
}
