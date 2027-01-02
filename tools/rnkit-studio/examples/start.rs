//! Draw the first window of Studio into pictures, without showing a window.
//!
//!     cargo run -p rnkit-studio --example start -- FOLDER [--create]
//!
//! With --create it also presses Create and waits for the editor. That makes
//! a real project, in the Games folder of HOME.
#[cfg(target_os = "macos")]
#[path = "../src/launch.rs"]
#[allow(dead_code)]
mod launch;
#[cfg(target_os = "macos")]
#[path = "../src/ui.rs"]
#[allow(dead_code)]
mod ui;
#[cfg(target_os = "macos")]
#[path = "../src/viewport.rs"]
#[allow(dead_code)]
mod viewport;

#[cfg(target_os = "macos")]
fn main() -> anyhow::Result<()> {
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
    use objc2_foundation::{MainThreadMarker, NSDate, NSRunLoop, NSSize};
    use rust_native::{Host, macos::AppKit};
    let out = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap_or_else(|| ".".into()));
    let create = std::env::args().any(|a| a == "--create");
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    app.setActivationPolicy(NSApplicationActivationPolicy::Prohibited);
    for (width, height) in [(960., 620.), (880., 620.), (1420., 864.)] {
        objc2::rc::autoreleasepool(|_| {
            let host = Host::new(|events| AppKit::new("RNKit Studio", events));
            host.mount(ui::start_page(launch::editor));
            let window = host.with_runtime(|ui| objc2::Message::retain(ui.renderer().window()));
            window.setContentSize(NSSize::new(width, height));
            NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.4));
            let content = window.contentView().unwrap();
            content.layoutSubtreeIfNeeded();
            let rect = content.bounds();
            let save = |name: String| {
                let rep = content
                    .bitmapImageRepForCachingDisplayInRect(content.bounds())
                    .unwrap();
                content.cacheDisplayInRect_toBitmapImageRep(content.bounds(), &rep);
                std::fs::write(out.join(name), rep.TIFFRepresentation().unwrap().to_vec()).unwrap();
            };
            save(format!("start-{width}.tiff"));
            println!(
                "{width}x{height}: drawn {}x{}",
                rect.size.width, rect.size.height
            );
            if create && width == 960. {
                let button = find(&content, "Create").expect("a Create button");
                rust_native::macos::perform_click(&button);
                for turn in 0..60 {
                    NSRunLoop::currentRunLoop()
                        .runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.25));
                    if turn == 0 {
                        save("creating.tiff".into());
                    }
                    if find(&content, "Open folder…").is_none() {
                        break;
                    }
                }
                NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(2.));
                let size = content.bounds().size;
                save("created.tiff".into());
                println!(
                    "after Create: {}x{}, editor {}",
                    size.width,
                    size.height,
                    find(&content, "Open folder…").is_none()
                );
            }
        });
    }
    Ok(())
}
#[cfg(target_os = "macos")]
fn find(
    view: &objc2_app_kit::NSView,
    label: &str,
) -> Option<objc2::rc::Retained<objc2_app_kit::NSButton>> {
    use objc2_app_kit::{NSAccessibility, NSButton};
    if let Some(button) = view.downcast_ref::<NSButton>()
        && button
            .accessibilityLabel()
            .is_some_and(|l| l.to_string() == label)
    {
        return Some(objc2::Message::retain(button));
    }
    view.subviews().iter().find_map(|v| find(&v, label))
}
#[cfg(not(target_os = "macos"))]
fn main() {}
