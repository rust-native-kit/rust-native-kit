use rust_native::prelude::*;

#[cfg(any(target_os = "macos", target_os = "ios"))]
mod metal;

#[native_view(version = 1)]
fn sheet(brush: NativeProp<u32>, document: String) -> Native {
    metal::sheet(brush, document)
}

// Simulate drawing commands on the host. No stroke samples, GPU resources or
// pixels cross the bridge.
#[api]
fn inspect(command: u8) -> String {
    metal::inspect(command)
}

#[screen]
pub fn app() -> impl View {
    let brush = state(|| 4_u32);
    let report = state(String::new);
    col! {
        text(move || format!("A {}", report.get())),
        sheet(NativeProp::new("paper", move || brush.get()), "first".into())
            .width(320).height(192),
        row! {
            button("Read").on_press(move || report.set(inspect(0))),
            button("Draw").on_press(move || report.set(inspect(1))),
            button("Zoom").on_press(move || report.set(inspect(2))),
            button("Undo").on_press(move || report.set(inspect(3))),
            button("Redo").on_press(move || report.set(inspect(4))),
            button("Thick").on_press(move || brush.set(8)),
        },
    }
}
