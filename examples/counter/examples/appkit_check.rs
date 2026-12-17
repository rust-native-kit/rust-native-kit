//! Run explicitly on a macOS graphical login with sh examples/counter/hosts/macos/bundle.sh check.
#[cfg(target_os = "macos")]
#[path = "../hosts/macos/check.rs"]
mod check;

#[cfg(target_os = "macos")]
fn main() {
    if std::env::args().any(|arg| arg == "--layout") {
        check::measure();
    } else {
        check::run();
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {
    panic!("The AppKit checks require macOS");
}
