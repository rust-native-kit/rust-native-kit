//! Compare real AppKit layout, view and accessibility geometry on the
//! same labels as the external content_insets and bounded_pages tests.
#[cfg(target_os = "macos")]
#[path = "../../../../../scripts/layout/insets.rs"]
mod insets;
#[cfg(target_os = "macos")]
#[path = "../../../../../scripts/layout/pages.rs"]
mod pages;

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    use objc2::{
        Message,
        rc::{Retained, autoreleasepool},
    };
    use objc2_app_kit::{
        NSAccessibility, NSApplication, NSApplicationActivationPolicy, NSButton, NSTextField,
        NSView,
    };
    use objc2_foundation::{MainThreadMarker, NSRect, NSSize};
    use rust_native::{
        Host,
        macos::{AppKit, send_button_action},
    };

    fn find(root: &NSView, title: &str) -> Option<Retained<NSView>> {
        // Hidden pages may retain a label with the same title.
        if root.isHidden() {
            return None;
        }
        if let Some(label) = root.downcast_ref::<NSTextField>()
            && label.stringValue().to_string() == title
        {
            return Some(root.retain());
        }
        if let Some(button) = root.downcast_ref::<NSButton>()
            && button.title().to_string() == title
        {
            return Some(root.retain());
        }
        let children = root.subviews();
        (0..children.count()).find_map(|i| find(&children.objectAtIndex(i), title))
    }

    autoreleasepool(|_| {
        let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        app.finishLaunching();
        for book in [false, true] {
            let host = Host::new(|events| AppKit::new("RNKit layout probe", events));
            if book {
                host.mount(pages::app());
            } else {
                host.mount(insets::app());
            }
            let window = host.with_runtime(|ui| ui.renderer().window().retain());
            window.setContentSize(NSSize::new(440., 520.));
            let root = window.contentView().unwrap();
            root.layoutSubtreeIfNeeded();
            let label = |title: &str, w: f64, h: f64| {
                let view = find(&root, title).expect("missing text");
                let frame = view.frame();
                let aligned = view.alignmentRectForFrame(frame);
                let layout = aligned.size;
                let accessibility = view.accessibilityFrame();
                let ax = accessibility.size;
                println!(
                    "{title} wanted {w}x{h} layout {}x{} frame {}x{} AX {}x{}",
                    layout.width,
                    layout.height,
                    frame.size.width,
                    frame.size.height,
                    ax.width,
                    ax.height
                );
                assert!((layout.width - w).abs() <= 0.5 && (layout.height - h).abs() <= 0.5);
                // SAFETY: The retained root owns the parent found during
                // this main-thread traversal. No action has run since find().
                let container = unsafe { view.superview() }.unwrap();
                (container.convertRect_toView(aligned, None), accessibility)
            };
            let gap = |top: (NSRect, NSRect), bottom: (NSRect, NSRect), expected: f64| {
                // AppKit window and screen coordinates increase upwards.
                let spacing = |a: NSRect, b: NSRect| a.origin.y - b.origin.y - b.size.height;
                let distance = spacing(top.0, bottom.0);
                let ax = spacing(top.1, bottom.1);
                println!("gap wanted {expected} layout {distance} AX {ax}");
                assert!((distance - expected).abs() <= 0.5);
            };
            let press = |name: &str| {
                let view = find(&root, name).expect("missing action");
                assert!(send_button_action(view.downcast_ref().unwrap()));
                root.layoutSubtreeIfNeeded();
            };
            if book {
                for (button, title, inset) in [
                    ("", "First", 0.),
                    ("Open", "Detail", 0.),
                    ("Inset", "Detail", 12.),
                    ("Two", "Second", 12.),
                    ("Full", "Second", 0.),
                    ("One", "Detail", 0.),
                    ("Close", "First", 0.),
                ] {
                    if !button.is_empty() {
                        press(button);
                    }
                    let upper = label(title, 284. - 2. * inset, 40.);
                    let lower = label("Body", 284. - 2. * inset, 280. - 2. * inset);
                    gap(upper, lower, 0.);
                }
            } else {
                for (button, edge) in [("", 8.), ("More", 24.), ("None", 0.), ("Reset", 8.)] {
                    if !button.is_empty() {
                        press(button);
                    }
                    let w = 268. - 2. * edge;
                    label("Cover", w, 96. - 2. * edge);
                    let upper = label("Title", w, 28.);
                    let lower = label("Summary", w, 94.);
                    gap(upper, lower, 4.);
                    label("Tags", 272. - 2. * edge, 76. - edge);
                }
            }
            host.close();
        }
    });
}
