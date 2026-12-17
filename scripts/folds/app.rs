use rust_native::prelude::*;

#[screen]
pub fn app() -> impl View {
    let window = environment();
    let note = state(String::new);
    let visits = state(|| 0);
    stack! {
        col! {
            text(move || format!("Window {:.0} x {:.0}", window.width(), window.height())),
            text(move || match window.fold() {
                Some(fold) => format!("{:?} {:?} {}", fold.axis, fold.posture,
                    if fold.separating {"split"} else {"shared"}),
                None => "Single display".to_owned(),
            }).test_id("fold.posture"),
            text(move || match window.fold() {
                Some(fold) => format!("Hinge {:.0},{:.0} {:.0} x {:.0}", fold.x,fold.y,fold.width,fold.height),
                None => "No hinge".to_owned(),
            }),
            text_field().value(note).test_id("fold.note").width(228).min_height(48).placeholder("Draft"),
            button("Count").on_press(move || visits.set(visits.get()+1)),
            text(move || format!("Count {} / length {}",visits.get(),note.get().chars().count())),
        }.gap(8).padding(12).at(Alignment::Center)
        .offset_by(move || match window.fold().filter(|f| f.separating || f.occluding) {
            Some(fold) if fold.axis==Axis::Vertical => ((fold.x-window.width())/2.,0.),
            Some(fold) => (0.,(fold.y-window.height())/2.),
            None => (0.,0.),
        })
    }.fill()
}
