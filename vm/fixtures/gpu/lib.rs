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
        text(move || {
            let info = report.get();
            let main = info.split_once(" pending=").map_or(info.as_str(), |(main, _)| main);
            format!("A {}", main)
        }),
        text(move || report.get().split_once(" pending=")
            .map_or_else(String::new, |(_, rest)| format!("pending={rest}"))),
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
        row! {
            button("Down").on_press(move || report.set(inspect(5))),
            button("Move").on_press(move || report.set(inspect(6))),
            button("Up").on_press(move || report.set(inspect(7))),
            button("Cancel").on_press(move || report.set(inspect(8))),
            button("Turn").on_press(move || report.set(inspect(9))),
        },
    }
}
