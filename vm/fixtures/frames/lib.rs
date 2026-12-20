use rust_native::prelude::*;

#[cfg(target_os = "macos")]
mod sampler;

#[api]
fn observe() {
    sampler::start();
}

#[screen]
pub fn app() -> impl View {
    col! {
        button("Start").on_press(observe),
        row! {
            col! { text("Edit") }.dimensions(180, 180).background(Color::rgb(235, 20, 20)),
            col! { text("Fixed") }.dimensions(180, 180).background(Color::rgb(20, 220, 20)),
        },
    }
}
