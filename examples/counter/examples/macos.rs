#[cfg(target_os = "macos")]
fn main() {
    if std::env::args().any(|arg| arg == "--grid") {
        rust_native::macos::run("Rust Native Kit · Grid", counter::calendar_grid);
    } else if std::env::args().any(|arg| arg == "--gallery") {
        rust_native::macos::run("Rust Native Kit · Gallery", counter::gallery);
    } else if std::env::args().any(|arg| arg == "--levels") {
        rust_native::macos::run("Rust Native Kit · Levels", counter::levels);
    } else if std::env::args().any(|arg| arg == "--notes") {
        rust_native::macos::run("Rust Native Kit · Notes", counter::notes);
    } else if std::env::args().any(|arg| arg == "--shares") {
        rust_native::macos::run("Rust Native Kit · Shares", counter::shares);
    } else if std::env::args().any(|arg| arg == "--dialogs") {
        rust_native::macos::run("Rust Native Kit · Dialogs", counter::dialogs);
    } else if std::env::args().any(|arg| arg == "--ink") {
        rust_native::macos::run("Rust Native Kit · Ink", counter::ink);
    } else if std::env::args().any(|arg| arg == "--orbit") {
        rust_native::macos::run("Rust Native Kit · Orbit", counter::orbit);
    } else if std::env::args().any(|arg| arg == "--chapters") {
        rust_native::macos::run("Rust Native Kit · Chapters", counter::chapters);
    } else if std::env::args().any(|arg| arg == "--tints") {
        rust_native::macos::run("Rust Native Kit · Tints", counter::tints);
    } else if std::env::args().any(|arg| arg == "--adaptive") {
        rust_native::macos::run("Rust Native Kit · Adaptive", counter::adaptive);
    } else if std::env::args().any(|arg| arg == "--regions") {
        rust_native::macos::run("Rust Native Kit · Regions", counter::regions);
    } else if std::env::args().any(|arg| arg == "--motion") {
        rust_native::macos::run("Rust Native Kit · Motion", counter::motion);
    } else if std::env::args().any(|arg| arg == "--dock") {
        rust_native::macos::run("Rust Native Kit · Dock", counter::dock);
    } else if std::env::args().any(|arg| arg == "--reveal") {
        rust_native::macos::run("Rust Native Kit · Reveal", counter::reveal);
    } else if std::env::args().any(|arg| arg == "--focus") {
        rust_native::macos::run("Rust Native Kit · Focus", counter::focus);
    } else if std::env::args().any(|arg| arg == "--profile") {
        rust_native::macos::run("Rust Native Kit · Profile", counter::profile);
    } else if std::env::args().any(|arg| arg == "--covers") {
        rust_native::macos::run("Rust Native Kit · Covers", counter::covers);
    } else if std::env::args().any(|arg| arg == "--swatches") {
        rust_native::macos::run("Rust Native Kit · Swatches", counter::swatches);
    } else if std::env::args().any(|arg| arg == "--spacing") {
        rust_native::macos::run("Rust Native Kit · Spacing", counter::spacing);
    } else if std::env::args().any(|arg| arg == "--work") {
        rust_native::macos::run("Rust Native Kit · Work", counter::work);
    } else if std::env::args().any(|arg| arg == "--reading") {
        rust_native::macos::run("Rust Native Kit · Reading", counter::reading);
    } else if std::env::args().any(|arg| arg == "--lookup") {
        rust_native::macos::run("Rust Native Kit · Lookup", counter::lookup);
    } else if std::env::args().any(|arg| arg == "--inbox") {
        rust_native::macos::run("Rust Native Kit · Inbox", counter::inbox);
    } else if std::env::args().any(|arg| arg == "--press") {
        rust_native::macos::run("Rust Native Kit · Press", counter::pressing);
    } else if std::env::args().any(|arg| arg == "--scroll") {
        rust_native::macos::run("Rust Native Kit · Scroll", counter::scrolling);
    } else if std::env::args().any(|arg| arg == "--layers") {
        rust_native::macos::run("Rust Native Kit · Layers", counter::layers);
    } else if std::env::args().any(|arg| arg == "--fields") {
        rust_native::macos::run("Rust Native Kit · Input", counter::fields);
    } else {
        use objc2_foundation::{NSBundle, NSString, ns_string};
        let title = NSBundle::mainBundle()
            .objectForInfoDictionaryKey(ns_string!("CFBundleDisplayName"))
            .and_then(|value| value.downcast::<NSString>().ok())
            .map_or_else(|| env!("CARGO_PKG_NAME").to_owned(), |s| s.to_string());
        rust_native::macos::run(&title, counter::home);
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {
    panic!("The AppKit example requires macOS");
}
