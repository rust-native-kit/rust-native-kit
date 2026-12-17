#[cfg(target_os = "macos")]
fn main() {
    fn size(value: Option<&str>) -> Option<(u16, u16)> {
        let (w, h) = value?.split_once(',')?;
        Some((w.parse().ok()?, h.parse().ok()?))
    }

    let title = option_env!("RNKIT_DISPLAY_NAME").unwrap_or("__NAME__");
    let window = rust_native::WindowOptions {
        size: size(option_env!("RNKIT_WINDOW_SIZE")),
        min_size: size(option_env!("RNKIT_WINDOW_MIN_SIZE")),
        max_size: size(option_env!("RNKIT_WINDOW_MAX_SIZE")),
        resizable: option_env!("RNKIT_WINDOW_RESIZABLE") != Some("false"),
    };
    rust_native::macos::run_with_window(
        title,
        window,
        rust_native::__private::host_entry(option_env!("RNKIT_LIVE_BUILD"), app::app),
    )
    .expect("invalid window options");
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Build this host on macOS.");
}
