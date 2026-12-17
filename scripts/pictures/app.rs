use rust_native::prelude::*;
use std::time::Duration;

const FIRST: &str = "assets/표지/아침 하늘.png";
const SECOND: &str = "assets/evening.PNG";

// Poll only the local test app's cache, after the screen has committed.
// The test needs a deterministic signal even on a slow simulator.
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "android",
    windows,
    target_arch = "wasm32"
))]
fn ready(count: usize) -> bool {
    let cache = rust_native::image_cache().stats();
    cache.entries == count && cache.pending == 0 && cache.bytes > 0
}

#[cfg(not(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "android",
    windows,
    target_arch = "wasm32"
)))]
fn ready(_: usize) -> bool {
    false
}

#[screen]
pub fn app() -> impl View {
    let source = state(|| FIRST.to_owned());
    let status = state(|| "Opening".to_owned());
    let pending = latest();
    let observe = move |count: usize, title: &'static str| {
        status.set("Opening".to_owned());
        pending.run(async move {
            for _ in 0..200 {
                sleep(Duration::from_millis(25)).await;
                if ready(count) {
                    status.set(title.to_owned());
                    return;
                }
            }
            status.set("Missing picture".to_owned());
        });
    };
    let start = observe.clone();
    let evening = observe.clone();
    on_appear(move || start(1, "Morning"));
    col! {
        image(source).dimensions(240,160).fit(ImageFit::Contain)
            .alt("Landscape").test_id("landscape"),
        text(status).font_size(18),
        row! {
            button("Evening").on_press(move || {
                source.set(SECOND.to_owned());
                evening(2, "Twilight");
            }),
            button("Return").on_press(move || {
                source.set(FIRST.to_owned());
                observe(2, "Back at dawn");
            }),
        }.gap(12).height(48),
    }
    .gap(12)
}
