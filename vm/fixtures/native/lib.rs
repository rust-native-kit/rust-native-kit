use rust_native::prelude::*;

#[cfg(any(target_os = "android", target_os = "macos"))]
mod platform;

#[native_view(version = 1)]
fn panel(input: NativeProp<u32>, owner: String) -> Native {
    platform::panel(input, owner)
}

#[api]
fn inspect(command: u8) -> String {
    platform::inspect(command)
}

#[screen]
pub fn app() -> impl View {
    let tool = state(|| 1_u32);
    let report = state(String::new);
    col! {
        text(move || format!("A {}", report.get())),
        panel(NativeProp::new("main", move || tool.get()), "first".into())
            .width(320).height(192),
        row! {
            button("Read").on_press(move || report.set(inspect(0))),
            button("Change").on_press(move || tool.set(2)),
            button("Down").on_press(move || report.set(inspect(1))),
            button("Up").on_press(move || report.set(inspect(2))),
            button("Cancel").on_press(move || report.set(inspect(3))),
        },
    }
}
