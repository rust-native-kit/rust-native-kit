//! Cross-axis alignment, weighted gaps and logical insets share the same native containers.
use rust_native::prelude::*;

fn swatch(label: &'static str, color: Color, height: u16, choice: State<&'static str>) -> Button {
    let surface = view()
        .dimensions(64, height)
        .background(color)
        .radius(12)
        .child(text(label).font_size(15).bold().foreground(Color::WHITE));
    button(surface)
        .label(label)
        .on_press(move || choice.set(label))
}

#[screen]
pub fn swatches() -> impl View {
    let choice = state(|| "바다");
    let saved = state(|| "");
    let sea = Color::rgb(41, 73, 181);
    let forest = Color::rgb(21, 109, 87);
    let sunset = Color::rgb(178, 71, 65);
    col! {
        text(move||format!("선택 · {}",choice.get())).font_size(16).bold()
            .foreground(Color::rgb(29,42,74)),
        row!{
            swatch("바다",sea,44,choice),
            spacer(),
            swatch("숲",forest,64,choice),
            spacer(),
            swatch("노을",sunset,54,choice),
        }.dimensions(228,74).padding_x(6).padding_y(5).align(Align::End),
        stack!{
            text(move||match saved.get(){
                ""=>"저장 전".to_string(),
                label=>format!("{label} 저장됨")
            }).font_size(14).foreground(Color::rgb(34,51,87)).at(Alignment::Start),
            button(view().dimensions(64,44).radius(14)
                .background(move||match choice.get(){"숲"=>forest,"노을"=>sunset,_=>sea})
                .child(text("저장").foreground(Color::WHITE).font_size(15).bold())).label("저장")
                .on_press(move||saved.set(choice.get())).at(Alignment::BottomEnd),
        }.dimensions(228,64).padding_edges(10,8,18,12)
            .background(Color::rgb(230,235,247)).radius(16)
    }
    .width(268)
    .gap(10)
    .align(Align::Start)
    .padding_edges(14, 8, 22, 14)
    .background(Color::rgb(249, 250, 254))
    .radius(20)
    .border(2, Color::rgb(213, 221, 243))
}
