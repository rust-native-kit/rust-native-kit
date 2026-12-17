//! Adjust a reading preview in place while keeping the same native editor.
use rust_native::prelude::*;

fn option(title: &'static str, roomy: State<bool>, value: bool) -> impl SizeExt {
    let blue = Color::rgb(47, 85, 186);
    pressable(
        title,
        text(title).font_size(15).bold().foreground(move || {
            if roomy.get() == value {
                Color::WHITE
            } else {
                blue
            }
        }),
    )
    .background(move || {
        if roomy.get() == value {
            blue
        } else {
            Color::rgb(226, 235, 251)
        }
    })
    .radius(12)
    .on_press(move || roomy.set(value))
}

#[screen]
pub fn spacing() -> impl View {
    let roomy = state(|| false);
    let draft = state(|| "산책을 마치고".to_string());
    col!{
        text("오늘의 문장").bold().font_size(move||if roomy.get(){24}else{16})
            .foreground(Color::rgb(36,51,92)),
        text_field().placeholder("문장 입력").width(248).value(draft),
        row! {
            option("촘촘하게",roomy,false).height(46).grow(1),
            option("여유롭게",roomy,true).height(46).grow(1),
        }.width(248)
         .gap(move||if roomy.get(){16}else{0})
         .padding(move||if roomy.get(){12}else{0}),
        text(move||format!("{}자 · {}", draft.with(|s|s.chars().count()),if roomy.get(){"큰 글씨"}else{"기본 글씨"}))
            .font_size(14).foreground(Color::rgb(59,80,120)),
    }
    .gap(move||if roomy.get(){18}else{10})
    .padding(14)
    .background(Color::rgb(247,249,253))
    .radius(22)
}
