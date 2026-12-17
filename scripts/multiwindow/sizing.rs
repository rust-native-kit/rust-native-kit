use rust_native::prelude::*;

#[component]
fn dimensions() -> impl View {
    let env = environment();
    text(move || format!("{:.0} x {:.0}", env.width(), env.height()))
}

#[screen]
fn details() -> impl View {
    col! { text("Details"), dimensions() }.gap(8)
}

#[screen]
pub fn app() -> impl View {
    let result = state(|| String::from("Ready"));
    col! {
        dimensions(),
        button("Constrained").on_press(move || {
            let child = open_window(details()).title("Flexible").size(480, 360)
                .min_size(360, 240).max_size(600, 400).send();
            result.set(if child.is_ok() { "Open" } else { "Unavailable" }.to_string());
        }),
        button("Fixed").on_press(move || open_window(details()).title("Locked")
            .size(396, 296).resizable(false)),
        text(result),
    }
    .gap(10)
    .padding(12)
}
