//! The same menu can be a sidebar, a bottom bar or part of a custom layout.
//! Each tab owns its history. Switching tabs does not push a screen.
use rust_native::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Diary,
    Chat,
    Saved,
}

#[screen(result = String)]
fn editor() -> impl View {
    let line = state(String::new);
    let save = navigation();
    let cancel = save.clone();
    col! {
        text("기억할 한 줄"),
        text_field().placeholder("오늘의 한 줄").value(line).width(222),
        row! {
            button("돌아가기").on_press(move||cancel.back()),
            button("저장").enabled(move||line.with(|s|!s.trim().is_empty()))
                .on_press(move||save.finish(line.get())),
        }.gap(12),
    }
    .gap(10)
}

#[screen]
fn diary() -> impl View {
    let line = state(|| "고요한 산책길".to_owned());
    let nav = navigation();
    col! {
        stack!{ text(move||line.get()).foreground(Color::WHITE) }
            .dimensions(232,78).background(Color::rgb(47,85,230)).radius(16),
        button("한 줄 쓰기").on_press(move||
            nav.push(editor()).title("일기 편집").on_result(move|saved| {
                if let Some(value)=saved {line.set(value)}
            })
        ),
    }
    .gap(12)
}

#[screen]
fn conversation() -> impl View {
    let nav = navigation();
    col! {
        text("오후 세 시에 만나요"),
        button("대화 닫기").on_press(move||nav.back()),
    }
    .gap(12)
}

#[screen]
fn chat() -> impl View {
    let nav = navigation();
    col! {
        text("나눈 이야기"),
        button("대화 열기").on_press(move||nav.push(conversation()).title("약속")),
    }
    .gap(12)
}
#[screen]
fn saved() -> impl View {
    stack! { text("산책길의 사진 한 장").foreground(Color::WHITE) }
        .dimensions(232, 90)
        .background(Color::rgb(15, 119, 108))
        .radius(16)
}

#[screen]
pub fn chapters() -> impl View {
    let sections = tabs()
        .tab(Section::Diary, diary())
        .tab(Section::Chat, chat())
        .tab(Section::Saved, saved());
    let menu = sections.handle();
    let tab = move |key, title: &'static str| {
        button(title)
            .style(|s| {
                s.width(78)
                    .height(46)
                    .radius(15)
                    .background(Color::rgb(241, 244, 251))
                    .foreground(Color::rgb(50, 67, 106))
                    .hovered(|s| s.background(Color::rgb(222, 230, 255)))
                    .pressed(|s| s.background(Color::rgb(202, 214, 250)))
                    .disabled(|s| {
                        s.background(Color::rgb(35, 67, 184))
                            .foreground(Color::WHITE)
                    })
            })
            .enabled(move || !menu.is_selected(key))
            .on_press(move || menu.select(key))
    };
    col! {
        row!{tab(Section::Diary,"일기"),tab(Section::Chat,"대화"),tab(Section::Saved,"책갈피")}.gap(6),
        sections,
    }.gap(18)
}
