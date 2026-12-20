//! Drive actual AppKit target/action through the full Reader and the hosted model.
//! Keep this opt-in example out of the compiler-free VM's dependency graph.
#[cfg(target_os = "macos")]
#[path = "support/controls.rs"]
mod controls;

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("AppKit requires macOS.");
}

#[cfg(target_os = "macos")]
fn main() {
    use controls::Controls;
    use objc2::rc::Retained;
    use objc2::{MainThreadMarker, Message, rc::autoreleasepool};
    use objc2_app_kit::{NSApplication, NSButton, NSTextField, NSView};
    use rnkit_macos::{AppKit, send_button_action};
    use rnkit_platform::{Event, EventSink};
    use rnkit_runtime::Host;
    use rnkit_vm::screen::Screen;
    use rnkit_vm::{Limits, Module};
    use rnkit_vm_reader::Hosted;
    use std::{cell::Cell, rc::Rc, sync::OnceLock};

    fn visit(root: &NSView, find: &mut impl FnMut(&NSView)) {
        find(root);
        let children = root.subviews();
        for i in 0..children.count() {
            visit(&children.objectAtIndex(i), find);
        }
    }

    fn buttons(
        root: &NSView,
        page: u8,
    ) -> (
        Retained<NSTextField>,
        Retained<NSButton>,
        Retained<NSButton>,
    ) {
        root.layoutSubtreeIfNeeded();
        let (mut label, mut next, mut previous) = (None, None, None);
        visit(root, &mut |view| {
            if let Some(field) = view.downcast_ref::<NSTextField>()
                && field.stringValue().to_string() == format!("{page} / 12")
            {
                label = Some(field.retain());
            }
            if let Some(button) = view.downcast_ref::<NSButton>() {
                match button.title().to_string().as_str() {
                    "Next page" => next = Some(button.retain()),
                    "Previous page" => previous = Some(button.retain()),
                    _ => {}
                }
            }
        });
        let label = label.unwrap();
        let next = next.unwrap();
        let previous = previous.unwrap();

        (label, next, previous)
    }

    // Only the immutable program lasts for the process. Each window below
    // owns and discards an independent guest with its own page state.
    static MODULE: OnceLock<Module> = OnceLock::new();
    let image = std::fs::read(std::env::args_os().nth(1).expect("reader.rnkb")).unwrap();
    let module = MODULE.get_or_init(|| Module::load(&image).unwrap());
    autoreleasepool(|_| {
        NSApplication::sharedApplication(MainThreadMarker::new().unwrap()).finishLaunching();
        // Reader runs inside the VM, including its RNKit runtime and view.
        // Drain the event only after the native target/action has returned.
        let event = Rc::new(Cell::new(None));
        let queue = event.clone();
        let mut renderer = AppKit::new(
            "RNKit VM",
            EventSink::new(move |e| {
                if let Event::Press(id) = e {
                    queue.set(Some(id));
                }
            }),
        );
        let mut screen = Screen::open(module, Limits::default(), Controls::accepts).unwrap();
        let mut tree = Controls::default();
        assert!(tree.apply(&mut renderer, screen.commands().unwrap(), true));
        let root = renderer.window().contentView().unwrap();
        for (start, end) in [(1, 3), (3, 12)] {
            let (label, next, previous) = buttons(&root, start);
            let attached = screen.attachment();
            let mut press = |button: &NSButton, expected: u8| {
                assert!(send_button_action(button));
                let view = event.take().unwrap();
                let key = tree.button(view).unwrap();
                let changes = screen.press(&attached, key).unwrap();
                assert!(tree.apply(&mut renderer, changes, false));
                assert_eq!(label.stringValue().to_string(), format!("{expected} / 12"));
                assert_eq!(previous.isEnabled(), expected > 1);
                assert_eq!(next.isEnabled(), expected < 12);
            };
            for page in start + 1..=end {
                press(&next, page);
            }
            if end == 3 {
                assert!(tree.apply(&mut renderer, screen.reconnect().unwrap(), true));
            } else {
                assert!(!send_button_action(&next));
                for page in (1..12).rev() {
                    press(&previous, page);
                }
                assert!(!send_button_action(&previous));
                tree.clear(&mut renderer);
            }
            assert!(!next.isEnabled() && !previous.isEnabled());
            assert!(!send_button_action(&next));
            assert!(!send_button_action(&previous));
            assert!(event.get().is_none());
        }
        drop(renderer);

        // Native runtime with only the navigation model in the VM.
        for _ in 0..2 {
            let update = module.unary::<i32, i64>("update").unwrap();
            let mut guest = module.instantiate(Limits::default()).unwrap();
            let fault = Rc::new(Cell::new(None));
            let error = fault.clone();
            let host = Host::new(|events| AppKit::new("RNKit Reader", events));
            // Never unwind across an Objective-C action. Surface a failed
            // guest to the test after the event loop returns to the host.
            host.mount(Hosted::view(move |delta| {
                if error.get().is_some() {
                    return 0;
                }
                match update.call(&mut guest, delta) {
                    Ok(word) => word as u64,
                    Err(e) => {
                        error.set(Some(e));
                        0
                    }
                }
            }));
            let window = host.with_runtime(|ui| ui.renderer().window().retain());
            let (label, next, previous) = buttons(&window.contentView().unwrap(), 1);
            let check = |page| {
                assert_eq!(fault.get(), None);
                assert_eq!(label.stringValue().to_string(), format!("{page} / 12"));
                assert_eq!(next.isEnabled(), page < 12);
                assert_eq!(previous.isEnabled(), page > 1);
            };
            check(1);
            assert!(!send_button_action(&previous));
            for page in 2..=12 {
                assert!(send_button_action(&next));
                check(page);
            }
            assert!(!send_button_action(&next));
            assert!(send_button_action(&previous));
            check(11);
            host.close();
            assert!(host.is_closed());
            assert!(!send_button_action(&next));
        }
    });
    println!(
        "AppKit: VM screen 1-3, reconnect, 3-12-1, disabled and detached NSButtons, two hosted mounts"
    );
}
