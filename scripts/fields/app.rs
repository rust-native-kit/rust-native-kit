use rust_native::prelude::*;

#[screen]
pub fn app() -> impl View {
    let title = state(String::new);
    let body = state(String::new);
    let saved = state(|| "Draft".to_owned());
    let sent = state(|| 0u32);
    col! {
        text_field().test_id("note.title").value(title)
            .placeholder("Title").width(228).min_height(40)
            .on_submit(move |value| {
                sent.set(sent.get() + 1);
                saved.set(format!("Sent {} · {value}", sent.get()));
                title.set(String::new());
            }),
        text(move || format!("Title · {}", title.get().chars().count())),
        text_area().test_id("note.body").value(body)
            .placeholder("Notes").dimensions(228, 82),
        text(move || format!("Lines · {}", body.get().lines().count())),
        button("Save").enabled(move || !title.get().is_empty())
            .on_press(move || {
                saved.set(format!("Saved · {}", title.get()));
                title.set(String::new());
                body.set(String::new());
            }),
        text(saved),
    }
    .gap(8)
    .padding(12)
}
