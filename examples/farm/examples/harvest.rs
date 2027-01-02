//! UI smoke run for macOS. Only sends events to the example's own NSWindow.
#[cfg(target_os = "macos")]
mod mac {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSEvent, NSEventType, NSTextField, NSView, NSWindow};
    use rust_native::prelude::*;
    use std::time::Instant;
    fn find_score(view: &NSView) -> Option<String> {
        if let Some(text) = view.downcast_ref::<NSTextField>() {
            let value = text.stringValue().to_string();
            if value.ends_with("골드") {
                return Some(value);
            }
        }
        let children = view.subviews();
        (0..children.count()).find_map(|i| find_score(&children.objectAtIndex(i)))
    }
    fn click(app: &NSApplication, window: &NSWindow, x: f64, y: f64, time: f64) {
        let mut point = window.frame().origin;
        point.x = x;
        point.y = y;
        for (i, kind) in [NSEventType::LeftMouseDown, NSEventType::LeftMouseUp]
            .into_iter()
            .enumerate()
        {
            let event=NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
                kind,point,objc2_app_kit::NSEventModifierFlags::empty(),time+i as f64*0.03,
                window.windowNumber(),None,i as isize,1,1.).unwrap();
            app.postEvent_atStart(&event, false);
        }
    }
    #[screen]
    pub fn home() -> impl View {
        let mut start = None;
        let mut step = 0;
        rnkit_game::native::frame_clock(move |now: Instant| {
            let seconds = now.duration_since(*start.get_or_insert(now)).as_secs_f64();
            if seconds < [2., 7., 9., 11.][step] {
                return true;
            }
            let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
            let windows = app.windows();
            let Some(win) = (0..windows.count())
                .map(|i| windows.objectAtIndex(i))
                .find(|x| x.isVisible() && x.title().to_string() == "Orchard input check")
            else {
                return true;
            };
            let value = find_score(&win.contentView().unwrap());
            println!("Before action {step} {value:?}");
            if value.as_deref() != Some(["0 골드", "0 골드", "5 골드", "44 골드"][step]) {
                eprintln!("invalid score after AppKit input at step {step}");
                std::process::exit(1);
            }
            match step {
                0 => {
                    win.makeKeyWindow();
                    click(&app, &win, 30., 530., seconds);
                }
                1 => click(&app, &win, 126., 291., seconds),
                2 => click(&app, &win, 711., 67., seconds),
                _ => {
                    app.stop(None);
                    let next=NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
                        NSEventType::ApplicationDefined, Default::default(),objc2_app_kit::NSEventModifierFlags::empty(),0.,0,None,0,0,0).unwrap();
                    app.postEvent_atStart(&next, false);
                    return false;
                }
            }
            step += 1;
            true
        });
        rnkit_farm::app()
    }
}

#[cfg(target_os = "macos")]
fn main() {
    rust_native::macos::run_with_window(
        "Orchard input check",
        rust_native::WindowOptions {
            size: Some((760, 548)),
            ..Default::default()
        },
        mac::home,
    )
    .unwrap();
}
#[cfg(not(target_os = "macos"))]
fn main() {}
