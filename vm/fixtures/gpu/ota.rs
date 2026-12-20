//! Run the signed guest in an offscreen AppKit window on the main thread.
use objc2_app_kit::{NSButton, NSTextField, NSView};
use rust_native::macos::{AppKit, send_button_action};
use rust_native::{Host, View};
use std::cell::Cell;

fn visit(view: &NSView, f: &mut impl FnMut(&NSView)) {
    f(view);
    let children = view.subviews();
    for i in 0..children.count() {
        visit(&children.objectAtIndex(i), f);
    }
}

pub fn verify(view: impl View, health: &Cell<Option<bool>>) {
    let host = Host::new(|events| AppKit::new("Metal OTA", events));
    host.mount(view);
    assert_eq!(health.get(), Some(true));
    let root = host.with_runtime(|ui| ui.renderer().window().contentView().unwrap());
    let press = |name: &str| {
        let mut found = false;
        visit(&root, &mut |child| {
            if let Some(button) = child.downcast_ref::<NSButton>()
                && button.title().to_string() == name
            {
                assert!(!found && send_button_action(button));
                found = true;
            }
        });
        assert!(found, "missing button {name}");
    };
    // The installed app only has "Draw" and starts with a width of 4.
    press("OTA Draw");
    press("Read");
    let mut labels = Vec::new();
    visit(&root, &mut |child| {
        if let Some(label) = child.downcast_ref::<NSTextField>() {
            labels.push(label.stringValue().to_string());
        }
    });
    assert_eq!(
        labels,
        [
            "A lines=1 redo=0 zoom=1 ink=768 first=5136 brush=8 mounts=1 cleanups=0",
            "pending=0 points=2 size=320x192"
        ]
    );
    assert_eq!(health.get(), Some(true));
    println!("Mounted the update and read the Metal frame: {}", labels[0]);
    host.close();
}
