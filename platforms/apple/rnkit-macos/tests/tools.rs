//! What the development tools see of a window. AppKit needs the main thread,
//! so this runs without the test harness. The window stays off the screen.
#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    use rnkit_components::{button, text};
    use rnkit_macos::AppKit;
    #[cfg(debug_assertions)]
    use rnkit_platform::screen;
    use rnkit_renderer::Color;
    use rnkit_runtime::Host;
    use rnkit_view::{SizeExt, SurfaceExt, col};

    let host = Host::new(|events| AppKit::new("Tools", events));
    overlay_hit_test();
    host.mount(
        col! {
            text("Title"),
            button("Save").background(Color::rgb(40, 84, 220)).width(160).height(44),
        }
        .gap(12)
        .padding(20),
    );
    // The inspection registry only exists in debug builds. The native
    // surface lifetime checks below apply to both build profiles.
    #[cfg(debug_assertions)]
    let (window, seen) = {
        let window = host.with_runtime(|ui| ui.window().number());
        let seen = screen::find(window).expect("a window for the tools");
        assert_eq!(seen.size(), [400., 280.]);
        let frames: Vec<_> = (1..20).filter_map(|id| seen.frame(id)).collect();
        let save = frames
            .iter()
            .find(|frame| frame[2] == 160. && frame[3] == 44.)
            .unwrap_or_else(|| panic!("no button in {frames:?}"));
        // The page fills the client area. Only its children are centered
        // horizontally, with the button below the title and the top padding.
        assert!(frames.contains(&[0., 0., 400., 280.]), "{frames:?}");
        assert_eq!(save[0], 120.);
        assert!(save[1] > 40. && save[1] < 80., "{save:?}");

        let picture = std::rc::Rc::new(std::cell::RefCell::new(None));
        let taken = picture.clone();
        seen.picture(Box::new(move |image| *taken.borrow_mut() = image));
        let image = picture.borrow_mut().take().expect("a picture at once");
        assert_eq!(image.format, "jpeg");
        assert!(image.bytes.starts_with(&[0xff, 0xd8, 0xff]));
        if let Some(path) = std::env::var_os("RNKIT_PICTURE") {
            std::fs::write(path, &image.bytes).unwrap();
        }
        host.mount(col! { button("Fit").width(160).height(44) }.intrinsic());
        let centered = screen::find(window).unwrap();
        assert!(
            (1..30)
                .filter_map(|id| centered.frame(id))
                .any(|frame| frame == [120., 118., 160., 44.])
        );
        (window, seen)
    };
    // Hold both OS objects past their unmount. Releasing a surface must not
    // wait for AppKit's last reference to disappear.
    let retained = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let detached = std::rc::Rc::new(std::cell::Cell::new(0));
    for mount in 0..2 {
        let views = retained.clone();
        let count = detached.clone();
        host.mount(rnkit_macos::native_with_cleanup(move |mtm| {
            assert_eq!(count.get(), mount);
            let view = objc2_app_kit::NSView::new(mtm);
            views.borrow_mut().push(view.clone());
            let count = count.clone();
            (view, move || count.set(count.get() + 1))
        }));
        assert_eq!(detached.get(), mount);
    }
    #[cfg(debug_assertions)]
    drop(seen);
    host.close();
    drop(host);
    assert_eq!(retained.borrow().len(), 2);
    assert_eq!(detached.get(), 2);
    #[cfg(debug_assertions)]
    {
        assert!(screen::find(window).is_none());
        println!("the tools see the window");
    }
}

#[cfg(target_os = "macos")]
fn overlay_hit_test() {
    use objc2_app_kit::{NSColor, NSView};
    use objc2_foundation::{MainThreadMarker, NSPoint, NSSize};

    let mtm = MainThreadMarker::new().unwrap();
    let parent = NSView::new(mtm);
    let overlay = rnkit_apple::overlay::Overlay::new(mtm, 0).view;
    parent.setFrameSize(NSSize::new(80., 60.));
    overlay.setFrame(parent.bounds());
    parent.addSubview(&overlay);
    overlay.setWantsLayer(true);
    let layer = overlay.layer().unwrap();
    let point = NSPoint::new(20., 20.);
    // Blank areas pass through until the overlay itself paints them.
    assert!(overlay.hitTest(point).is_none());
    layer.setBackgroundColor(Some(&NSColor::blueColor().CGColor()));
    assert_eq!(overlay.hitTest(point).as_deref(), Some(&*overlay));
    layer.setBackgroundColor(None);
    assert!(overlay.hitTest(point).is_none());
}
