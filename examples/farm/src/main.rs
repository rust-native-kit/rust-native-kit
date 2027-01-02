#[cfg(target_os = "macos")]
fn main() {
    rust_native::macos::run_with_window(
        "Little Orchard",
        rust_native::WindowOptions {
            size: Some((760, 548)),
            min_size: Some((350, 548)),
            ..Default::default()
        },
        rnkit_farm::app,
    )
    .unwrap();
}
#[cfg(not(target_os = "macos"))]
fn main() {
    rnkit_game::SceneRunner::new(rnkit_farm::Farm::new()).run("Little Orchard");
}
