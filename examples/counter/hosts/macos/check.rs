use objc2::{
    Message,
    rc::{Retained, autoreleasepool},
};
use objc2_app_kit::{
    NSApplication, NSButton, NSControlStateValueOff, NSControlStateValueOn, NSEvent,
    NSEventModifierFlags, NSEventType, NSStackView, NSSwitch, NSTextField, NSView, NSWindow,
};
use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize, ns_string};
use rust_native::{Host, LiveCounts, Stats, macos::AppKit};

#[track_caller]
fn require_focus(app: &NSApplication, window: &NSWindow) {
    app.activate();
    let start = std::time::Instant::now();
    pump_until(|| {
        if window.isKeyWindow() && app.isActive() {
            return true;
        }
        assert!(
            start.elapsed().as_millis() < 1900,
            "AppKit activation timed out. active={} visible={} key={} can become key={} on active space={}",
            app.isActive(),
            window.isVisible(),
            window.isKeyWindow(),
            window.canBecomeKeyWindow(),
            window.isOnActiveSpace()
        );
        false
    });
}

/// Let AppKit finish activation and control tracking without fixed sleeps.
#[track_caller]
fn pump_until(done: impl Fn() -> bool) {
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while !done() {
        assert!(
            std::time::Instant::now() < deadline,
            "AppKit input timed out. Run bundle.sh check in an active macOS login."
        );
        let until = objc2_foundation::NSDate::dateWithTimeIntervalSinceNow(0.01);
        if let Some(event) = app.nextEventMatchingMask_untilDate_inMode_dequeue(
            objc2_app_kit::NSEventMask::Any,
            Some(&until),
            ns_string!("kCFRunLoopDefaultMode"),
            true,
        ) {
            app.sendEvent(&event);
        }
        app.updateWindows();
    }
}

fn launch() -> (Host<AppKit>, Retained<NSWindow>) {
    let host = Host::new(|events| AppKit::new("Counter · AppKit test", events));
    host.mount(counter::home());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    require_focus(&app, &window);
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    (host, window)
}

fn root(window: &NSWindow) -> Retained<NSStackView> {
    window
        .contentView()
        .unwrap()
        .subviews()
        .objectAtIndex(0)
        .downcast::<NSStackView>()
        .unwrap()
}

fn row(window: &NSWindow, index: usize) -> Retained<NSStackView> {
    root(window)
        .arrangedSubviews()
        .objectAtIndex(index)
        .downcast::<NSStackView>()
        .unwrap()
}

fn button(window: &NSWindow, index: usize, column: usize) -> Retained<NSButton> {
    row(window, index)
        .arrangedSubviews()
        .objectAtIndex(column)
        .downcast::<NSButton>()
        .unwrap()
}

fn label(window: &NSWindow, index: usize) -> Retained<NSTextField> {
    row(window, index)
        .arrangedSubviews()
        .objectAtIndex(1)
        .downcast::<NSTextField>()
        .unwrap()
}

fn labels(window: &NSWindow) -> Vec<String> {
    (0..3)
        .map(|index| label(window, index).stringValue().to_string())
        .collect()
}

fn pos(view: &NSView) -> NSRect {
    view.convertRect_toView(view.bounds(), None)
}

fn click(window: &NSWindow, view: &NSButton) {
    let old = labels(window);
    click_until(window, view, || labels(window) != old);
}

#[track_caller]
fn click_until(window: &NSWindow, view: &NSButton, done: impl Fn() -> bool) {
    let rect = pos(view);
    let point = NSPoint::new(
        rect.origin.x + rect.size.width / 2.,
        rect.origin.y + rect.size.height / 2.,
    );
    let hit = window
        .contentView()
        .unwrap()
        .hitTest(point)
        .expect("no button at the click location");
    assert!(std::ptr::eq(&*hit, view as &NSView));
    assert!(view.isEnabled() && view.action().is_some() && view.target().is_some());
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    let time = objc2_foundation::NSProcessInfo::processInfo().systemUptime();
    let event = |kind, delta, number, pressure| {
        NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            kind, point, NSEventModifierFlags::empty(), time + delta, window.windowNumber(),
            None, number, 1, pressure,
        ).unwrap()
    };
    // Dequeuing through NSApplication sets currentEvent. NSButton tracks
    // the matching up event synchronously while dispatching mouse down.
    let up = event(NSEventType::LeftMouseUp, 0.035, 101, 0.);
    let down = event(NSEventType::LeftMouseDown, 0., 100, 1.);
    app.postEvent_atStart(&up, true);
    app.postEvent_atStart(&down, true);
    let start = app
        .nextEventMatchingMask_untilDate_inMode_dequeue(
            objc2_app_kit::NSEventMask::LeftMouseDown,
            Some(&objc2_foundation::NSDate::dateWithTimeIntervalSinceNow(0.2)),
            ns_string!("kCFRunLoopDefaultMode"),
            true,
        )
        .expect("mouse down was not delivered to the test application");
    assert_eq!(start.windowNumber(), window.windowNumber());
    assert!(std::ptr::eq(
        &*start.window(MainThreadMarker::new().unwrap()).unwrap(),
        window
    ));
    app.sendEvent(&start);
    pump_until(done);
}

fn space(window: &NSWindow) {
    let old = labels(window);
    send_space(window);
    pump_until(|| labels(window) != old);
}

fn send_space(window: &NSWindow) {
    let event = |kind| {
        NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
            kind, NSPoint::new(0.,0.), NSEventModifierFlags::empty(),
            objc2_foundation::NSProcessInfo::processInfo().systemUptime(),
            window.windowNumber(), None, ns_string!(" "), ns_string!(" "), false, 49,
        ).unwrap()
    };
    window.sendEvent(&event(NSEventType::KeyDown));
    window.sendEvent(&event(NSEventType::KeyUp));
}

fn check_layout(window: &NSWindow) {
    let content = window.contentView().unwrap();
    content.layoutSubtreeIfNeeded();
    let frame = pos(&root(window));
    let bounds = pos(&content);
    assert!(
        (frame.origin.x + frame.size.width / 2. - bounds.origin.x - bounds.size.width / 2.).abs()
            <= 1.
    );
    assert!(
        (frame.origin.y + frame.size.height / 2. - bounds.origin.y - bounds.size.height / 2.).abs()
            <= 1.
    );
    assert!(frame.size.width <= bounds.size.width && frame.size.height <= bounds.size.height);
    for i in 0..3 {
        let left = pos(&button(window, i, 0));
        let text = pos(&label(window, i));
        let right = pos(&button(window, i, 2));
        assert!(left.size.width > 0. && text.size.width > 0. && right.size.width > 0.);
        assert!(
            left.origin.x + left.size.width <= text.origin.x
                && text.origin.x + text.size.width <= right.origin.x
        );
        assert!(text.size.width >= label(window, i).intrinsicContentSize().width);
    }
    println!(
        "AppKit content {:?} at {}x, root {:?}",
        bounds.size,
        window.backingScaleFactor(),
        frame
    );
}

/// Measure Auto Layout on the main thread without taking keyboard focus.
/// Each line contains viewport width and height, element path and a top-left
/// alignment rectangle in logical points, in the same order as the DOM.
pub fn measure() {
    autoreleasepool(|_| {
        let mtm = MainThreadMarker::new().unwrap();
        NSApplication::sharedApplication(mtm).finishLaunching();
        let host = Host::new(|events| AppKit::new("Layout check", events));
        host.mount(counter::home());
        let window = host.with_runtime(|ui| ui.renderer().window().retain());
        for (width, height) in [(400., 280.), (240., 180.), (660., 480.)] {
            window.setContentSize(NSSize::new(width, height));
            let content = window.contentView().unwrap();
            content.layoutSubtreeIfNeeded();
            let measure = |name: &str, parent: &NSView, view: &NSView| {
                let rect = parent
                    .convertRect_toView(view.alignmentRectForFrame(view.frame()), Some(&content));
                let NSSize {
                    width: w,
                    height: h,
                } = rect.size;
                let x = rect.origin.x;
                let y = if content.isFlipped() {
                    rect.origin.y
                } else {
                    height - rect.origin.y - h
                };
                println!("{width} {height} {name} {x} {y} {w} {h}");
            };
            let column = root(&window);
            measure("root", &content, &column);
            for index in 0..3 {
                let line = row(&window, index);
                measure(&format!("row{index}"), &column, &line);
                measure(
                    &format!("row{index}.minus"),
                    &line,
                    &button(&window, index, 0),
                );
                measure(&format!("row{index}.label"), &line, &label(&window, index));
                measure(
                    &format!("row{index}.plus"),
                    &line,
                    &button(&window, index, 2),
                );
            }
        }
        host.close();
    });
}

/// A switch of AppKit itself in a screen of the kit, and the AppKit object
/// behind a label of the kit.
fn scrolling() {
    use objc2_app_kit::NSScrollView;
    let host = Host::new(|events| AppKit::new("Scroll · AppKit test", events));
    host.mount(counter::scrolling());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    require_focus(&app, &window);
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let outer = root(&window)
        .arrangedSubviews()
        .objectAtIndex(0)
        .downcast::<NSScrollView>()
        .unwrap();
    assert_eq!(
        outer.verticalScrollElasticity(),
        objc2_app_kit::NSScrollElasticity::None
    );
    let doc = outer.documentView().unwrap();
    let pages = doc
        .subviews()
        .objectAtIndex(0)
        .downcast::<NSStackView>()
        .unwrap()
        .arrangedSubviews();
    let tools = pages.objectAtIndex(0).downcast::<NSScrollView>().unwrap();
    let strip = tools.documentView().unwrap();
    let label = label(&window, 1);
    let status = |s: &str| label.stringValue().to_string() == s;
    println!(
        "AppKit scroll viewport {:?} doc {:?} strip {:?}",
        outer.frame(),
        doc.frame(),
        strip.frame()
    );
    assert!(status("처음 · 0"));
    assert_eq!(outer.frame().size, NSSize::new(264., 188.));
    assert!(doc.frame().size.height > 400.);
    assert!(strip.frame().size.width > 440.);
    assert!(!tools.hasHorizontalScroller());
    tools.contentView().scrollToPoint(NSPoint::new(
        strip.frame().size.width - tools.contentSize().width,
        0.,
    ));
    tools.reflectScrolledClipView(&tools.contentView());
    assert!(tools.contentView().bounds().origin.x > 100.);
    assert_eq!(outer.contentView().bounds().origin.y, 0.);
    let stamp = strip
        .subviews()
        .objectAtIndex(0)
        .downcast::<NSStackView>()
        .unwrap()
        .arrangedSubviews()
        .objectAtIndex(4)
        .downcast::<NSButton>()
        .unwrap();
    click_until(&window, &stamp, || status("처음 · 1"));
    click_until(&window, &button(&window, 1, 2), || status("끝 · 1"));
    let bottom = outer.contentView().bounds().origin.y;
    assert!(bottom > 200.);
    let save = pages
        .objectAtIndex(7)
        .subviews()
        .objectAtIndex(1)
        .downcast::<NSButton>()
        .unwrap();
    click_until(&window, &save, || status("끝 · 11"));
    assert_eq!(outer.contentView().bounds().origin.y, bottom);
    click_until(&window, &button(&window, 1, 0), || status("처음 · 11"));
    assert!(tools.contentView().bounds().origin.x > 100.);
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    use rust_native::prelude::{NativeExt, scroll_view, text};
    let custom = Host::new(|events| AppKit::new("Custom · AppKit test", events));
    let applied = std::rc::Rc::new(std::cell::Cell::new(false));
    let check = applied.clone();
    custom.mount(
        scroll_view(text("Content")).with_native(move |view: &NSScrollView| {
            view.setAutohidesScrollers(true);
            check.set(view.autohidesScrollers());
        }),
    );
    assert!(applied.get());
    custom.with_runtime(|ui| ui.renderer().window().close());
    println!("AppKit nested scroll, offset preservation, hit testing and close OK");
}

fn grid() {
    let host = Host::new(|events| AppKit::new("Card · AppKit test", events));
    host.mount(counter::calendar_grid());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    require_focus(&app, &window);
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let tiles = row(&window, 1);
    let cell = |index| {
        tiles
            .arrangedSubviews()
            .objectAtIndex(index)
            .downcast::<NSStackView>()
            .unwrap()
            .arrangedSubviews()
            .objectAtIndex(0)
            .downcast::<NSButton>()
            .unwrap()
    };
    let a = cell(0);
    let i = cell(2);
    let status = root(&window)
        .arrangedSubviews()
        .objectAtIndex(0)
        .downcast::<NSTextField>()
        .unwrap();
    assert_eq!(a.frame().size.width, 62.);
    assert_eq!(i.frame().size.height, 48.);
    assert!((pos(&a).origin.x - pos(&i).origin.x).abs() < 0.5);
    assert!(((pos(&a).origin.y - pos(&i).origin.y).abs() - 108.).abs() < 0.5);
    click_until(&window, &i, || status.stringValue().to_string() == "선택 9");
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit grid sizing, alignment and activation OK");
}

fn pressing() {
    let host = Host::new(|events| AppKit::new("Card · AppKit test", events));
    host.mount(counter::pressing());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    require_focus(&app, &window);
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let viewport = root(&window)
        .arrangedSubviews()
        .objectAtIndex(0)
        .downcast::<objc2_app_kit::NSScrollView>()
        .unwrap();
    let cards = viewport
        .documentView()
        .unwrap()
        .subviews()
        .objectAtIndex(0)
        .downcast::<NSStackView>()
        .unwrap();
    let first = cards
        .arrangedSubviews()
        .objectAtIndex(0)
        .downcast::<NSButton>()
        .unwrap();
    assert!(first.frame().size.width >= 248. && first.frame().size.height >= 76.);
    let count = row(&window, 1)
        .arrangedSubviews()
        .objectAtIndex(0)
        .downcast::<NSTextField>()
        .unwrap();
    let status = |s: &str| count.stringValue().to_string() == s;
    click_until(&window, &first, || status("실행 1회"));
    assert!(window.makeFirstResponder(Some(&first)));
    send_space(&window);
    pump_until(|| status("실행 2회"));
    let toggle = button(&window, 1, 1);
    click_until(&window, &toggle, || !first.isEnabled());
    assert!(!first.isEnabled());
    assert!(status("실행 2회"));
    click_until(&window, &toggle, || first.isEnabled());
    click_until(&window, &first, || status("실행 3회"));
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit pressable hit, keyboard, disable, enable and close OK");
}

fn layers() {
    let host = Host::new(|events| AppKit::new("Layers · AppKit test", events));
    host.mount(counter::layers());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    require_focus(&app, &window);
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let column = root(&window).arrangedSubviews();
    let grid = column.objectAtIndex(0);
    let label = column.objectAtIndex(1).downcast::<NSTextField>().unwrap();
    let buttons = grid.subviews();
    let at = |i| buttons.objectAtIndex(i).downcast::<NSButton>().unwrap();
    let (base, prev, next) = (at(0), at(1), at(2));
    let aligned = |view: &NSView| view.alignmentRectForFrame(view.frame());
    let (a, b, c) = (aligned(&base), aligned(&prev), aligned(&next));
    assert_eq!(grid.bounds().size, NSSize::new(264., 168.));
    assert_eq!(a.size, NSSize::new(240., 144.));
    assert_eq!(a.origin, NSPoint::new(12., 12.));
    // AppKit's local origin is at the lower left.
    assert_eq!(a.origin, b.origin);
    assert_eq!(a.origin.x + a.size.width - 12., c.origin.x + c.size.width);
    assert_eq!(a.origin.y + a.size.height - 6., c.origin.y + c.size.height);
    for (button, page) in [(&next, 2), (&prev, 1), (&next, 2), (&base, 1)] {
        let expected = format!("{page} / 12쪽");
        click_until(&window, button, || {
            label.stringValue().to_string() == expected
        });
        assert_eq!(prev.isEnabled(), page > 1);
    }
    let track = column.objectAtIndex(2);
    let moving = track
        .subviews()
        .objectAtIndex(1)
        .downcast::<NSButton>()
        .unwrap();
    for (x, y) in [(8.5, 6.), (167.5, 10.), (8.5, 6.)] {
        let at_target = || {
            window.contentView().unwrap().layoutSubtreeIfNeeded();
            let frame = aligned(&moving);
            (frame.origin.x - x).abs() <= 0.5
                && (track.bounds().size.height - frame.origin.y - frame.size.height - y).abs()
                    <= 0.5
        };
        if !at_target() {
            click_until(&window, &moving, at_target);
        }
        assert_eq!(track.bounds().size, NSSize::new(264., 64.));
        assert!(at_target());
    }
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit overlay alignment, hit order and close OK");
}

// A long label may wrap or truncate. Its single-line intrinsic width must
// never make a responsive root wider than the window during a resize.
fn wrapping() {
    use rust_native::prelude::*;
    let host = Host::new(|events| AppKit::new("Wrapping · AppKit test", events));
    let copy = "A long paragraph in a narrow window must wrap inside the same page as the action below it. ".repeat(3);
    host.mount(
        col! {
            col! {
                text(copy.clone()).lines(0).fill_width(),
                text(copy).ellipsis().fill_width(),
                button("Continue").height(52).fill_width(),
            }.fill_width().max_width(480),
        }
        .padding_x(20)
        .fill(),
    );
    let window = host.with_runtime(|ui| ui.renderer().window().retain());
    let content = window.contentView().unwrap();
    let page = row(&window, 0);
    let items = page.arrangedSubviews();
    let paragraph = items.objectAtIndex(0);
    let action = items.objectAtIndex(2);
    let mut heights = Vec::new();
    for (width, target) in [(360., 320.), (960., 480.), (360., 320.)] {
        window.setContentSize(NSSize::new(width, 660.));
        content.layoutSubtreeIfNeeded();
        let close = |a: f64, b: f64| assert!((a - b).abs() <= 0.6, "{a} vs {b} at {width}");
        close(root(&window).frame().size.width, width);
        close(page.frame().size.width, target);
        close(
            action.alignmentRectForFrame(action.frame()).size.width,
            target,
        );
        heights.push(paragraph.frame().size.height);
    }
    assert!(heights[0] > heights[1], "{heights:?}");
    assert_eq!(heights[0], heights[2]);
    host.close();
    println!("AppKit wrapping OK");
}

fn shares() {
    let host = Host::new(|events| AppKit::new("shares · AppKit test", events));
    host.mount(counter::shares());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let nodes = root(&window).arrangedSubviews();
    let frame = |r, n| {
        let stack = nodes.objectAtIndex(r).downcast::<NSStackView>().unwrap();
        let item = stack.arrangedSubviews().objectAtIndex(n);
        item.alignmentRectForFrame(item.frame())
    };
    let close = |a: f64, b: f64| assert!((a - b).abs() <= 0.6, "{a} vs {b}");
    close(frame(0, 2).origin.x - frame(0, 0).origin.x, 212.);
    close(frame(1, 0).size.width, 86.);
    close(frame(1, 1).size.width, 172.);
    close(frame(2, 0).size.height, 48.);
    close(frame(2, 1).size.height, 96.);
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit shares OK");
}

fn dialogs() {
    let host = Host::new(|events| AppKit::new("dialogs · AppKit test", events));
    host.mount(counter::dialogs());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let before = host.with_runtime(|ui| ui.live_counts());
    let count = root(&window)
        .arrangedSubviews()
        .objectAtIndex(2)
        .downcast::<NSTextField>()
        .unwrap();
    let label = root(&window)
        .arrangedSubviews()
        .objectAtIndex(0)
        .subviews()
        .objectAtIndex(0)
        .downcast::<NSTextField>()
        .unwrap();
    for i in 0..2 {
        rust_native::macos::perform_click(&button(&window, 1, i));
        pump_until(|| window.attachedSheet().is_some_and(|p| p.isVisible()));
        let panel = window.attachedSheet().unwrap();
        assert_eq!(panel.title().to_string(), "표지 선택");
        if i == 0 {
            rust_native::macos::perform_click(&button(&panel, 1, 1));
        } else {
            panel.performClose(None);
        }
        pump_until(|| window.attachedSheet().is_none());
        assert_eq!(label.stringValue().to_string(), "표지 · 민트");
        assert_eq!(
            count.stringValue().to_string(),
            format!("닫은 횟수 {}", i + 1)
        );
        assert_eq!(host.with_runtime(|ui| ui.live_counts()), before);
    }
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit dialogs OK");
}

fn ink() {
    let host = Host::new(|events| AppKit::new("ink · AppKit test", events));
    host.mount(counter::ink());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let canvas = root(&window).arrangedSubviews().objectAtIndex(1);
    let rect = pos(&canvas);
    assert_eq!(rect.size, NSSize::new(264., 174.));
    let count = || {
        row(&window, 0)
            .arrangedSubviews()
            .objectAtIndex(2)
            .downcast::<NSTextField>()
            .unwrap()
            .stringValue()
            .to_string()
    };
    assert_eq!(count(), "0획");
    let time = objc2_foundation::NSProcessInfo::processInfo().systemUptime();
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    for (i, (kind, x)) in [
        (NSEventType::LeftMouseDown, 32.),
        (NSEventType::LeftMouseDragged, 138.),
        (NSEventType::LeftMouseUp, 211.),
    ]
    .into_iter()
    .enumerate()
    {
        let point = NSPoint::new(rect.origin.x + x, rect.origin.y + 92.);
        let event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            kind,point,NSEventModifierFlags::empty(),time+i as f64*0.03,window.windowNumber(),None,700+i as isize,1,1.).unwrap();
        app.sendEvent(&event);
    }
    pump_until(|| count() == "1획");
    canvas.displayIfNeeded();
    click_until(&window, &button(&window, 2, 0), || count() == "0획");
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit ink OK");
}

fn gallery() {
    let host = Host::new(|events| AppKit::new("gallery · AppKit test", events));
    host.mount(counter::gallery());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    fn collect(view: &NSView, buttons: &mut Vec<(String, Retained<NSButton>)>) {
        fn label(view: &NSView) -> Option<String> {
            if let Some(text) = view.downcast_ref::<NSTextField>() {
                return Some(text.stringValue().to_string());
            }
            let subs = view.subviews();
            (0..subs.len()).find_map(|i| label(&subs.objectAtIndex(i)))
        }
        if let Some(button) = view.downcast_ref::<NSButton>() {
            if let Some(text) = label(button) {
                buttons.push((text, button.retain()))
            }
        } else {
            let subs = view.subviews();
            for i in 0..subs.len() {
                collect(&subs.objectAtIndex(i), buttons);
            }
        }
    }
    window.setContentSize(NSSize::new(440., 520.));
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    require_focus(&app, &window);
    let nodes = root(&window).arrangedSubviews();
    let tiles = nodes.objectAtIndex(1);
    let status = nodes.objectAtIndex(0).downcast::<NSTextField>().unwrap();
    let find = |n: u64| {
        window.contentView().unwrap().layoutSubtreeIfNeeded();
        let mut children = Vec::new();
        collect(&tiles, &mut children);
        assert!(
            children.len() < 150,
            "Expected recycling, found {} cells",
            children.len()
        );
        children
            .into_iter()
            .find(|(value, tile)| {
                *value == n.to_string()
                    && !tile.isHiddenOrHasHiddenAncestor()
                    && tile.visibleRect().size.height >= 40.
            })
            .map(|v| v.1)
    };
    let pick = |n: u64| {
        pump_until(|| find(n).is_some());
        let tile = find(n).unwrap();
        let frame = tile.alignmentRectForFrame(tile.frame());
        assert!((frame.size.width - 84.).abs() <= 0.5 && (frame.size.height - 60.).abs() <= 0.5);
        click_until(&window, &tile, || {
            status.stringValue().to_string() == format!("선택 {n}")
        });
    };
    pick(2);
    click_until(&window, &button(&window, 2, 1), || find(100_000).is_some());
    pick(100_000);
    click_until(&window, &button(&window, 2, 2), || find(100_003).is_some());
    pick(100_003);
    pick(100_001);
    click_until(&window, &button(&window, 2, 0), || find(1).is_some());
    pick(1);
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit gallery OK");
}

fn orbit() {
    let host = Host::new(|events| AppKit::new("orbit · AppKit test", events));
    host.mount(counter::orbit());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let plate = root(&window).arrangedSubviews().objectAtIndex(1);
    let rect = pos(&plate);
    let status = || {
        root(&window)
            .arrangedSubviews()
            .objectAtIndex(0)
            .downcast::<NSTextField>()
            .unwrap()
            .stringValue()
            .to_string()
    };
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    let post = |kind, x| {
        let time = objc2_foundation::NSProcessInfo::processInfo().systemUptime();
        let point = NSPoint::new(rect.origin.x + x, rect.origin.y + 84.);
        let event=NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            kind,point,NSEventModifierFlags::empty(),time,window.windowNumber(),None,801,1,1.).unwrap();
        app.sendEvent(&event);
    };
    use NSEventType as M;
    post(M::LeftMouseDown, 105.);
    post(M::LeftMouseUp, 105.);
    pump_until(|| status() == "색 변경");
    for _ in 0..2 {
        post(M::LeftMouseDown, 105.);
        post(M::LeftMouseUp, 105.);
    }
    pump_until(|| status() == "위치 복원");
    post(M::LeftMouseDown, 105.);
    pump_until(|| status() == "빛 전환");
    post(M::LeftMouseUp, 105.);
    post(M::LeftMouseDown, 105.);
    post(M::LeftMouseDragged, 142.);
    post(M::LeftMouseUp, 152.);
    pump_until(|| status() == "별 이동");
    click_until(&window, &button(&window, 3, 2), || {
        status() == "별을 움직여 보세요"
    });
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit orbit OK");
}

fn chapters() {
    let host = Host::new(|events| AppKit::new("chapters · AppKit test", events));
    host.mount(counter::chapters());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let deck = row(&window, 1);
    let visible = || {
        let children = deck.arrangedSubviews();
        assert_eq!(children.count(), 1);
        children.objectAtIndex(0).downcast::<NSStackView>().unwrap()
    };
    let content = || {
        visible()
            .arrangedSubviews()
            .objectAtIndex(0)
            .downcast::<NSStackView>()
            .unwrap()
    };
    let action = |i| {
        content()
            .arrangedSubviews()
            .objectAtIndex(i)
            .downcast::<NSButton>()
            .unwrap()
    };
    let choose = |control: &NSButton| {
        let old = visible();
        window.contentView().unwrap().layoutSubtreeIfNeeded();
        click_until(&window, control, || !std::ptr::eq(&*old, &*visible()));
    };
    let diary = visible();
    choose(&action(1));
    let writing = visible();
    choose(&button(&window, 0, 1));
    let chat = visible();
    choose(&action(1));
    let talking = visible();
    choose(&button(&window, 0, 2));
    choose(&button(&window, 0, 0));
    assert!(std::ptr::eq(&*writing, &*visible()));
    let actions = content()
        .arrangedSubviews()
        .objectAtIndex(2)
        .downcast::<NSStackView>()
        .unwrap();
    choose(
        &actions
            .arrangedSubviews()
            .objectAtIndex(0)
            .downcast::<NSButton>()
            .unwrap(),
    );
    assert!(std::ptr::eq(&*diary, &*visible()));
    choose(&button(&window, 0, 1));
    assert!(std::ptr::eq(&*talking, &*visible()));
    choose(&action(1));
    assert!(std::ptr::eq(&*chat, &*visible()));
    assert!(!button(&window, 0, 1).isEnabled());
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit chapters OK");
}

fn tints() {
    let host = Host::new(|events| AppKit::new("tints · AppKit test", events));
    host.mount(counter::tints());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let save = button(&window, 1, 0);
    let title = || {
        root(&window)
            .arrangedSubviews()
            .objectAtIndex(0)
            .downcast::<NSTextField>()
            .unwrap()
            .stringValue()
            .to_string()
    };
    let rect = pos(&save);
    assert_eq!(save.title().to_string(), "기록 남기기");
    assert_eq!(rect.size.width, 230.);
    assert_eq!(rect.size.height, 52.);
    assert_eq!(save.layer().unwrap().cornerRadius(), 16.);
    click_until(&window, &save, || title() == "기록 1개");
    click_until(&window, &button(&window, 2, 1), || !save.isEnabled());
    assert_eq!(pos(&save), rect);
    click_until(&window, &button(&window, 2, 1), || save.isEnabled());
    click_until(&window, &save, || title() == "기록 2개");
    assert_eq!(pos(&save), rect);
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit tints OK");
}

fn adaptive() {
    let host = Host::new(|events| AppKit::new("adaptive · AppKit test", events));
    host.mount(counter::adaptive());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let field = |i| {
        root(&window)
            .arrangedSubviews()
            .objectAtIndex(i)
            .downcast::<NSTextField>()
            .unwrap()
    };
    let status = || field(0).stringValue().to_string();
    let mode = || field(2).stringValue().to_string();
    let save = root(&window)
        .arrangedSubviews()
        .objectAtIndex(1)
        .downcast::<NSButton>()
        .unwrap();
    let before = mode();
    assert_eq!(status(), "가로 · 좁게");
    click_until(&window, &save, || save.title().to_string() == "기록 1개");
    click_until(&window, &button(&window, 3, 0), || mode() != before);
    click_until(&window, &button(&window, 3, 1), || mode() == before);
    window.setContentSize(NSSize::new(650., 440.));
    pump_until(|| status() == "가로 · 보통");
    window.setContentSize(NSSize::new(400., 560.));
    pump_until(|| status() == "세로 · 좁게");
    assert_eq!(save.title().to_string(), "기록 1개");
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit adaptive OK");
}

fn regions() {
    let host = Host::new(|events| AppKit::new("regions · AppKit test", events));
    host.mount(counter::regions());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let edit = button(&window, 3, 0);
    let next = button(&window, 3, 2);
    let original = button(&window, 2, 0);
    let field = || {
        row(&window, 1)
            .arrangedSubviews()
            .objectAtIndex(0)
            .downcast::<NSTextField>()
            .unwrap()
    };
    assert_eq!(field().stringValue().to_string(), "하루 한 줄");
    click_until(&window, &original, || {
        original.title().to_string() == "아침 · 공감 1"
    });
    click_until(&window, &edit, || edit.title().to_string() == "완료");
    let input = field();
    click_until(&window, &button(&window, 3, 1), || {
        input.stringValue().to_string() == "봄날의 산책"
    });
    click_until(&window, &next, || {
        button(&window, 2, 0).title().to_string() == "저녁 · 공감 0"
    });
    assert!(std::ptr::eq(&*field(), &*input));
    assert_eq!(row(&window, 2).arrangedSubviews().count(), 1);
    assert!(!std::ptr::eq(&*button(&window, 2, 0), &*original));
    click_until(&window, &edit, || edit.title().to_string() == "편집");
    assert_eq!(field().stringValue().to_string(), "봄날의 산책");
    for i in 0..14 {
        let expected = if i % 2 == 0 {
            "아침 · 공감 0"
        } else {
            "저녁 · 공감 0"
        };
        click_until(&window, &next, || {
            button(&window, 2, 0).title().to_string() == expected
        });
    }
    assert!(std::ptr::eq(&*edit, &*button(&window, 3, 0)));
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit regions OK");
}

fn motion_geometry() {
    use rust_native::prelude::*;
    use std::{cell::Cell, rc::Rc};
    #[screen]
    fn sample(slot: Rc<Cell<Option<State<f32>>>>) -> impl View {
        let v = state(|| 0f32);
        slot.set(Some(v));
        col! {
            button("Mark").dimensions(120,50)
                .rotation(move||9.*v.get())
                .scale(move||1.-0.18*v.get())
                .offset_x(move||-34.+68.*v.get()),
        }
        .width(244)
    }
    let host = Host::new(|events| AppKit::new("Motion geometry", events));
    let slot = Rc::new(Cell::new(None));
    host.mount(sample(slot.clone()));
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    let key = slot.get().unwrap();
    let content = window.contentView().unwrap();
    content.layoutSubtreeIfNeeded();
    let wrapper = root(&window).arrangedSubviews().objectAtIndex(0);
    let item = wrapper.subviews().objectAtIndex(0);
    let expected = pos(&item);
    let mut max_drift = 0f64;
    for i in 0..250 {
        for f in [(i % 100) as f32 / 100., 0.] {
            key.set(f);
            host.with_runtime(|ui| ui.flush());
            content.layoutSubtreeIfNeeded();
        }
        let r = pos(&item);
        max_drift = max_drift
            .max((r.origin.x - expected.origin.x).abs())
            .max((r.origin.y - expected.origin.y).abs())
            .max((r.size.width - expected.size.width).abs())
            .max((r.size.height - expected.size.height).abs());
    }
    assert!(max_drift < 0.01, "motion reset drifted by {max_drift}pt");
    window.close();
    println!("AppKit 250 transform resets, max drift {max_drift}pt OK");
}

fn motion() {
    let host = Host::new(|events| AppKit::new("motion · AppKit test", events));
    host.mount(counter::motion());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let plane = root(&window).arrangedSubviews().objectAtIndex(1);
    let card = plane
        .subviews()
        .objectAtIndex(0)
        .downcast::<NSButton>()
        .unwrap();
    let center = || {
        window.contentView().unwrap().layoutSubtreeIfNeeded();
        let rect = pos(&card);
        rect.origin.x + rect.size.width / 2.
    };
    let left = center();
    let parent = pos(&plane);
    assert!((left - (parent.origin.x + parent.size.width / 2. - 34.)).abs() < 0.1);
    click_until(&window, &button(&window, 2, 0), || center() > left + 3.);
    let mid = center();
    println!("AppKit native movement {left:.2} -> {mid:.2}");
    pump_until(|| (center() - left - 68.).abs() < 0.1 && (card.alphaValue() - 0.62).abs() < 0.01);
    click_until(&window, &card, || card.title().to_string() == "추억 1");
    click_until(&window, &button(&window, 2, 1), || {
        (center() - left).abs() < 0.1
    });
    click_until(&window, &button(&window, 2, 0), || center() > left + 1.);
    let status = root(&window)
        .arrangedSubviews()
        .objectAtIndex(0)
        .downcast::<NSTextField>()
        .unwrap();
    let reset_at = std::time::Instant::now();
    click_until(&window, &button(&window, 2, 2), || {
        assert!(
            reset_at.elapsed().as_millis() < 1500,
            "reset timed out at {}, alpha {}, bounds {:?}, state {}",
            center(),
            card.alphaValue(),
            plane.bounds(),
            status.stringValue()
        );
        status.stringValue().to_string() == "왼쪽" && (center() - left).abs() < 0.1
    });
    let stopped = std::time::Instant::now();
    pump_until(|| stopped.elapsed().as_millis() > 160);
    assert!((center() - left).abs() < 0.1, "stale movement after reset");
    assert_eq!(card.alphaValue(), 1.);
    window.setContentSize(NSSize::new(636., 412.));
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let p = pos(&plane);
    assert!((center() - (p.origin.x + p.size.width / 2. - 34.)).abs() < 0.1);
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit motion OK");
}

fn dock() {
    let host = Host::new(|events| AppKit::new("dock · AppKit test", events));
    host.mount(counter::dock());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let rail = row(&window, 1);
    let plane = rail.arrangedSubviews().objectAtIndex(0);
    let handle = plane.subviews().objectAtIndex(0);
    let offset = || {
        window.contentView().unwrap().layoutSubtreeIfNeeded();
        let v = pos(&handle);
        let r = pos(&rail);
        v.origin.x + v.size.width / 2. - r.origin.x - r.size.width / 2.
    };
    let state = || {
        root(&window)
            .arrangedSubviews()
            .objectAtIndex(0)
            .downcast::<NSTextField>()
            .unwrap()
            .stringValue()
            .to_string()
    };
    assert!((offset() + 74.).abs() < 0.5);
    click_until(&window, &button(&window, 2, 0), || state() == "오른쪽으로");
    pump_until(|| offset() > -48.);
    click_until(&window, &button(&window, 2, 1), || {
        state().starts_with("멈춤")
    });
    let saved = offset();
    let sample = state()
        .split(' ')
        .next_back()
        .unwrap()
        .parse::<f64>()
        .unwrap();
    println!("AppKit stop at {saved:.2}, reported {sample}");
    assert!((sample - saved).abs() < 1.5);
    assert!(saved.abs() < 64.);
    let time = std::time::Instant::now();
    pump_until(|| time.elapsed().as_millis() > 210);
    assert!((offset() - saved).abs() < 0.5);
    click_until(&window, &button(&window, 2, 2), || state() == "밀어서 이동");
    assert!((offset() + 74.).abs() < 0.5);
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit dock OK");
}

fn reveal() {
    let host = Host::new(|events| AppKit::new("reveal · AppKit test", events));
    host.mount(counter::reveal());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let item = |index| {
        root(&window)
            .arrangedSubviews()
            .objectAtIndex(index)
            .subviews()
            .objectAtIndex(0)
    };
    let bar = item(1);
    let icons = item(2);
    let label = root(&window)
        .arrangedSubviews()
        .objectAtIndex(0)
        .downcast::<NSTextField>()
        .unwrap();
    let status = || label.stringValue().to_string();
    assert!((bar.alphaValue() - 0.28).abs() < 0.01 && (icons.alphaValue() - 0.16).abs() < 0.01);
    click_until(&window, &button(&window, 3, 0), || bar.alphaValue() > 0.42);
    click_until(&window, &button(&window, 3, 1), || status() == "일시정지");
    let mid = bar.alphaValue();
    assert!(mid > 0.4 && mid < 0.98);
    let when = std::time::Instant::now();
    pump_until(|| when.elapsed().as_millis() > 150);
    assert!((bar.alphaValue() - mid).abs() < 0.01);
    assert!((icons.alphaValue() - 0.16).abs() < 0.01);
    click_until(&window, &button(&window, 3, 2), || status() == "완료 1");
    pump_until(|| (icons.alphaValue() - 1.).abs() < 0.01);
    click_until(&window, &button(&window, 4, 0), || status() == "절반");
    assert!((bar.alphaValue() - 0.892).abs() < 0.01);
    assert!((icons.alphaValue() - 0.16).abs() < 0.01);
    click_until(&window, &button(&window, 4, 1), || status() == "완료 2");
    pump_until(|| (bar.alphaValue() - 0.28).abs() < 0.01);
    click_until(&window, &button(&window, 3, 0), || status() == "재생 중");
    click_until(&window, &button(&window, 4, 2), || status() == "취소됨");
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit reveal OK");
}

fn focus() {
    let host = Host::new(|events| AppKit::new("focus · AppKit test", events));
    host.mount(counter::focus());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    use objc2_app_kit::{NSScrollView, NSTextView};
    let nodes = root(&window).arrangedSubviews();
    let input = nodes.objectAtIndex(1).downcast::<NSTextField>().unwrap();
    let scroll = nodes.objectAtIndex(2).downcast::<NSScrollView>().unwrap();
    let area = scroll
        .documentView()
        .unwrap()
        .downcast::<NSTextView>()
        .unwrap();
    let active = || {
        window
            .firstResponder()
            .is_some_and(|v| std::ptr::eq(&*v, area.as_ref()))
    };
    // Exercise the NSButton target/action even if another application is
    // frontmost. A physical first click may only activate an inactive window.
    assert!(window.makeFirstResponder(Some(&area)));
    rust_native::macos::perform_click(&button(&window, 0, 0));
    pump_until(|| input.currentEditor().is_some());
    rust_native::macos::perform_click(&button(&window, 0, 1));
    pump_until(|| active() && area.selectedRange().length > 0);
    assert_eq!(area.string().to_string(), "오늘의 기록🙂");
    assert_eq!(
        area.selectedRange(),
        objc2_foundation::NSRange::new(0, "오늘의 기록🙂".encode_utf16().count())
    );
    assert!(input.currentEditor().is_none());
    rust_native::macos::perform_click(&button(&window, 0, 2));
    pump_until(|| !active());
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit focus OK");
}

fn profile() {
    let host = Host::new(|events| AppKit::new("profile · AppKit test", events));
    host.mount(counter::profile());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let line = row(&window, 1);
    let parts = line.arrangedSubviews();
    let label = parts.objectAtIndex(1).downcast::<NSTextField>().unwrap();
    let action = button(&window, 1, 2);
    let width = || label.alignmentRectForFrame(label.frame()).size.width;
    let first_height = label.frame().size.height;
    let x = pos(&action).origin.x;
    assert_eq!(
        label.stringValue().to_string(),
        "시원과 지은이 함께 기록하는 아주 긴 이름의 여행 다이어리"
    );
    assert_eq!(label.maximumNumberOfLines(), 1);
    assert_eq!(label.font().unwrap().pointSize(), 16.);
    assert!(
        (width() - 144.).abs() < 1.,
        "{:?} {:?}",
        label.frame(),
        action.frame()
    );
    rust_native::macos::perform_click(&button(&window, 2, 0));
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    assert_eq!(label.maximumNumberOfLines(), 2);
    assert_eq!(label.font().unwrap().pointSize(), 20.);
    assert!(
        label.frame().size.height > first_height * 1.5,
        "{:?}",
        label.frame()
    );
    assert!((pos(&action).origin.x - x).abs() < 1. && (width() - 144.).abs() < 1.);
    rust_native::macos::perform_click(&action);
    let status = row(&window, 2)
        .arrangedSubviews()
        .objectAtIndex(1)
        .downcast::<NSTextField>()
        .unwrap();
    assert_eq!(status.stringValue().to_string(), "열기 1회");
    rust_native::macos::perform_click(&button(&window, 2, 0));
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    assert_eq!(label.frame().size.height, first_height);
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit profile OK");
}

fn covers() {
    let host = Host::new(|events| AppKit::new("covers · AppKit test", events));
    host.mount(counter::covers());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let nodes = root(&window).arrangedSubviews();
    let card = nodes.objectAtIndex(0).downcast::<NSButton>().unwrap();
    let label = nodes.objectAtIndex(1).downcast::<NSTextField>().unwrap();
    let children = card.subviews();
    let panel = (0..children.count())
        .find_map(|i| children.objectAtIndex(i).downcast::<NSStackView>().ok())
        .unwrap();
    let frame = panel.frame();
    assert_eq!(frame.size, NSSize::new(252., 112.));
    let layer = panel.layer().unwrap();
    assert_eq!(layer.cornerRadius(), 20.);
    assert_eq!(layer.borderWidth(), 2.);
    assert!(layer.shadowOpacity() > 0.);
    assert!(layer.backgroundColor().is_none());
    rust_native::macos::perform_click(&card);
    pump_until(|| label.stringValue().to_string() == "초록 표지");
    assert_eq!(panel.frame(), frame);
    assert_eq!(layer.shadowOpacity(), 0.);
    assert!(layer.backgroundColor().is_some());
    rust_native::macos::perform_click(&card);
    pump_until(|| label.stringValue().to_string() == "보라 표지");
    assert!(layer.backgroundColor().is_none());
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit covers OK");
}

fn swatches() {
    let host = Host::new(|events| AppKit::new("swatches · AppKit test", events));
    host.mount(counter::swatches());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let panel = root(&window);
    let line = row(&window, 1);
    let sea = button(&window, 1, 0);
    let forest = button(&window, 1, 2);
    let sunset = button(&window, 1, 4);
    let layer = panel.arrangedSubviews().objectAtIndex(2);
    let children = layer.subviews();
    let save = (0..children.count())
        .find_map(|i| children.objectAtIndex(i).downcast::<NSButton>().ok())
        .unwrap();
    let status = (0..children.count())
        .find_map(|i| children.objectAtIndex(i).downcast::<NSTextField>().ok())
        .unwrap();
    let left = pos(&panel).origin.x;
    let near = |v: f64, expected: f64| {
        assert!(
            (v - expected).abs() < 1.,
            "{v} != {expected}. panel={:?}, line={:?}, sea={:?}, forest={:?}, save={:?}",
            pos(&panel),
            pos(&line),
            pos(&sea),
            pos(&forest),
            pos(&save)
        )
    };
    near(pos(&line).origin.x - left, 16.);
    near(pos(&sea).origin.x - left, 22.);
    near(pos(&forest).origin.x - left, 98.);
    near(pos(&sunset).origin.x - left, 174.);
    near(pos(&save).origin.x - left, 162.);
    near(pos(&sea).origin.y - pos(&forest).origin.y, 0.);
    near(pos(&save).origin.y - pos(&layer).origin.y, 12.);
    rust_native::macos::perform_click(&forest);
    rust_native::macos::perform_click(&save);
    pump_until(|| status.stringValue().to_string() == "숲 저장됨");
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit swatches OK");
}

fn spacing() {
    let host = Host::new(|events| AppKit::new("spacing · AppKit test", events));
    host.mount(counter::spacing());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let panel = root(&window);
    let title = panel
        .arrangedSubviews()
        .objectAtIndex(0)
        .downcast::<NSTextField>()
        .unwrap();
    let draft = panel
        .arrangedSubviews()
        .objectAtIndex(1)
        .downcast::<NSTextField>()
        .unwrap();
    let options = row(&window, 2);
    let tight = button(&window, 2, 0);
    let roomy = button(&window, 2, 1);
    let check = |expanded: bool| {
        window.contentView().unwrap().layoutSubtreeIfNeeded();
        let (gap, inset, size, width) = if expanded {
            (16., 12., 24., 104.)
        } else {
            (0., 0., 16., 124.)
        };
        assert_eq!(options.spacing(), gap);
        assert_eq!(options.edgeInsets().left, inset);
        assert_eq!(title.font().unwrap().pointSize(), size);
        assert!((pos(&roomy).size.width - width).abs() < 1.);
        assert!((pos(&roomy).origin.x - pos(&tight).origin.x - width - gap).abs() < 1.);
        assert_eq!(draft.stringValue().to_string(), "산책을 마치고");
    };
    check(false);
    rust_native::macos::perform_click(&roomy);
    pump_until(|| panel.spacing() == 18.);
    check(true);
    rust_native::macos::perform_click(&tight);
    pump_until(|| panel.spacing() == 10.);
    check(false);
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit spacing OK");
}

fn work() {
    let host = Host::new(|events| AppKit::new("work · AppKit test", events));
    host.mount(counter::work());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let value = root(&window)
        .arrangedSubviews()
        .objectAtIndex(2)
        .downcast::<NSTextField>()
        .unwrap();
    let state = |message: &str| value.stringValue().to_string() == message;
    pump_until(|| state("바다 · #A0B1CC"));
    rust_native::macos::perform_click(&button(&window, 3, 1));
    pump_until(|| state("노을 · #D69D75"));
    rust_native::macos::perform_click(&button(&window, 3, 0));
    pump_until(|| state("바다 · #A0B1CC"));
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit work OK");
}

fn reading() {
    let host = Host::new(|events| AppKit::new("reading · AppKit test", events));
    host.mount(counter::reading());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    use objc2_app_kit::NSAccessibility;
    let panel = root(&window);
    let get = |i| panel.arrangedSubviews().objectAtIndex(i);
    let title = get(0);
    let draft = get(1).downcast::<NSTextField>().unwrap();
    let action = get(2).downcast::<NSButton>().unwrap();
    assert_eq!(
        title.accessibilityIdentifier().unwrap().to_string(),
        "reading-title"
    );
    assert_eq!(draft.accessibilityLabel().unwrap().to_string(), "책 제목");
    assert_eq!(draft.stringValue().to_string(), "여름의 책");
    let verify = |saved: bool| {
        assert_eq!(
            action.accessibilityIdentifier().unwrap().to_string(),
            "book-action"
        );
        assert_eq!(
            action.accessibilityLabel().unwrap().to_string(),
            if saved {
                "여름의 책 삭제"
            } else {
                "여름의 책 저장"
            }
        );
        assert_eq!(
            action.accessibilityHelp().unwrap().to_string(),
            if saved {
                "읽기 목록에서 뺍니다"
            } else {
                "읽기 목록에 추가합니다"
            }
        );
    };
    verify(false);
    rust_native::macos::perform_click(&action);
    pump_until(|| action.title().to_string() == "삭제");
    verify(true);
    rust_native::macos::perform_click(&action);
    pump_until(|| action.title().to_string() == "저장");
    verify(false);
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit reading OK");
}

fn lookup() {
    let host = Host::new(|events| AppKit::new("lookup · AppKit test", events));
    host.mount(counter::lookup());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let panel = root(&window);
    let field = |i| {
        panel
            .arrangedSubviews()
            .objectAtIndex(i)
            .downcast::<NSTextField>()
            .unwrap()
    };
    let shown = field(3);
    let saved = field(5);
    let add = panel
        .arrangedSubviews()
        .objectAtIndex(4)
        .downcast::<NSButton>()
        .unwrap();
    pump_until(|| shown.stringValue().to_string() == "봄을 기다리며");
    rust_native::macos::perform_click(&button(&window, 2, 1));
    rust_native::macos::perform_click(&button(&window, 2, 2));
    pump_until(|| shown.stringValue().to_string() == "가을의 문장" && add.isEnabled());
    // performClick can finish the save before its animation returns. Send
    // both activations in one event-loop turn, then save again on completion.
    assert!(rust_native::macos::send_button_action(&add));
    assert!(!add.isEnabled());
    assert!(!rust_native::macos::send_button_action(&add));
    pump_until(|| add.isEnabled());
    assert_eq!(saved.stringValue().to_string(), "가을의 문장 · 1회");
    rust_native::macos::perform_click(&add);
    pump_until(|| saved.stringValue().to_string() == "가을의 문장 · 2회");
    assert_eq!(field(1).stringValue().to_string(), "가을");
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit lookup OK");
}

fn notes() {
    let host = Host::new(|events| AppKit::new("Notes · AppKit test", events));
    host.mount(counter::notes());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let column = root(&window);
    let nodes = column.arrangedSubviews();
    let scroll = nodes
        .objectAtIndex(0)
        .downcast::<objc2_app_kit::NSScrollView>()
        .unwrap();
    let area = scroll
        .documentView()
        .unwrap()
        .downcast::<objc2_app_kit::NSTextView>()
        .unwrap();
    let status = nodes.objectAtIndex(1).downcast::<NSTextField>().unwrap();
    assert_eq!(scroll.frame().size.width, 252.);
    assert!(window.makeFirstResponder(Some(&area)));
    area.setString(ns_string!("one\ntwo"));
    area.didChangeText();
    assert_eq!(status.stringValue().to_string(), "2줄 · 7자");
    area.setSelectedRange(objc2_foundation::NSRange::new(0, 1));
    rust_native::macos::perform_click(&button(&window, 2, 0));
    assert_eq!(area.string().to_string(), "오늘\n안녕🙂");
    assert_eq!(status.stringValue().to_string(), "2줄 · 6자");
    rust_native::macos::perform_click(&button(&window, 2, 1));
    assert_eq!(status.stringValue().to_string(), "1줄 · 0자");
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit native multiline, emoji and reset OK");
}

fn levels() {
    let host = Host::new(|events| AppKit::new("Switches · AppKit test", events));
    host.mount(counter::levels());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let column = root(&window);
    let nodes = column.arrangedSubviews();
    let toggle = nodes
        .objectAtIndex(0)
        .downcast::<NSStackView>()
        .unwrap()
        .arrangedSubviews()
        .objectAtIndex(1)
        .downcast::<NSSwitch>()
        .unwrap();
    let text = nodes.objectAtIndex(1).downcast::<NSTextField>().unwrap();
    let slider = nodes
        .objectAtIndex(2)
        .downcast::<objc2_app_kit::NSSlider>()
        .unwrap();
    let bar = nodes
        .objectAtIndex(3)
        .downcast::<objc2_app_kit::NSProgressIndicator>()
        .unwrap();
    let reset = nodes.objectAtIndex(4).downcast::<NSButton>().unwrap();
    assert_eq!(text.stringValue().to_string(), "음량 35%");
    assert_eq!(slider.doubleValue(), 35.);
    assert_eq!(bar.doubleValue(), 35.);
    assert_eq!(slider.minValue(), 5.);
    rust_native::macos::perform_click(&toggle);
    assert_eq!(text.stringValue().to_string(), "음소거");
    assert!(!slider.isEnabled());
    assert_eq!(bar.doubleValue(), 0.);
    rust_native::macos::perform_click(&reset);
    assert_eq!(toggle.state(), NSControlStateValueOn);
    assert_eq!(text.stringValue().to_string(), "음량 35%");
    assert!(slider.isEnabled());
    window.close();
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    println!("AppKit switch, slider, progress and reset OK");
}

fn switches() {
    let host = Host::new(|events| AppKit::new("Switches · AppKit test", events));
    host.mount(counter::switches());
    let window = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    window.contentView().unwrap().layoutSubtreeIfNeeded();
    let column = root(&window);
    let line = column.arrangedSubviews().objectAtIndex(0);
    let line = line.downcast::<NSStackView>().unwrap().arrangedSubviews();
    let label = line.objectAtIndex(0).downcast::<NSTextField>().unwrap();
    let switch = line.objectAtIndex(1).downcast::<NSSwitch>().unwrap();
    let reset = column.arrangedSubviews().objectAtIndex(1);
    let reset = reset.downcast::<NSButton>().unwrap();
    let shown = || {
        (
            label.stringValue().to_string(),
            switch.state() == NSControlStateValueOn,
        )
    };
    // with_native reached the text field that the kit created.
    assert_eq!(label.toolTip().unwrap().to_string(), "state");
    // The switch keeps the size AppKit gives it and sits in the row like a kit control.
    // Auto Layout places alignment rectangles, which leave out a shadow.
    let aligned = |view: &NSView| view.alignmentRectForFrame(view.frame());
    let (frame, text) = (aligned(&switch), aligned(&label));
    assert_eq!(frame.size, switch.intrinsicContentSize());
    let gap = frame.origin.x - text.origin.x - text.size.width;
    assert!((gap - 12.).abs() <= 0.5, "{text:?} {frame:?}");
    assert_eq!(switch.state(), NSControlStateValueOff);
    assert_eq!(shown(), ("Off".to_owned(), false));
    // AppKit to state to label.
    host.with_runtime(|ui| ui.take_stats());
    rust_native::macos::perform_click(&switch);
    assert_eq!(shown(), ("On".to_owned(), true));
    // One flush for the event: the label, and the switch, which is told the
    // value that it already shows.
    let stats = host.with_runtime(|ui| ui.take_stats());
    assert_eq!((stats.calculations, stats.writes), (2, 2));
    // State to AppKit.
    rust_native::macos::perform_click(&reset);
    assert_eq!(shown(), ("Off".to_owned(), false));
    rust_native::macos::perform_click(&switch);
    assert_eq!(shown(), ("On".to_owned(), true));
    window.close();
    assert!(host.is_closed());
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    // The switch outlives its screen here. Its action reaches nothing.
    rust_native::macos::perform_click(&switch);
    assert_eq!(switch.state(), NSControlStateValueOff);
    println!(
        "AppKit switch {:?} next to a kit label, both directions OK",
        frame.size
    );
}

pub fn run() {
    autoreleasepool(|_| {
        let mtm = MainThreadMarker::new().unwrap();
        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(objc2_app_kit::NSApplicationActivationPolicy::Regular);
        app.finishLaunching();
        let checks: &[(&str, fn())] = &[
            ("shares", shares),
            ("wrapping", wrapping),
            ("dialogs", dialogs),
            ("ink", ink),
            ("gallery", gallery),
            ("orbit", orbit),
            ("chapters", chapters),
            ("tints", tints),
            ("adaptive", adaptive),
            ("regions", regions),
            ("motion_geometry", motion_geometry),
            ("motion", motion),
            ("dock", dock),
            ("reveal", reveal),
            ("focus", focus),
            ("profile", profile),
            ("covers", covers),
            ("swatches", swatches),
            ("spacing", spacing),
            ("work", work),
            ("reading", reading),
            ("lookup", lookup),
            ("notes", notes),
            ("levels", levels),
            ("switches", switches),
            ("layers", layers),
            ("scrolling", scrolling),
            ("grid", grid),
            ("pressing", pressing),
        ];
        let mut args = std::env::args().skip_while(|arg| arg != "--only").skip(1);
        if let Some(selected) = args.next() {
            let (_, check) = checks
                .iter()
                .find(|(key, _)| *key == selected)
                .unwrap_or_else(|| panic!("unknown AppKit test {selected}"));
            check();
            println!("AppKit selected check OK");
            return;
        }
        for (_, check) in checks {
            check();
        }

        let (host, win) = launch();
        win.displayIfNeeded();
        check_layout(&win);
        assert_eq!(labels(&win), ["0", "0", "0"]);
        let plus = button(&win, 1, 2);
        let number = label(&win, 1);
        assert_eq!(plus.title().to_string(), "+");
        for expected in 1..=9 {
            click(&win, &plus);
            assert_eq!(
                labels(&win),
                ["0".to_owned(), expected.to_string(), "0".to_owned()]
            );
        }
        println!("AppKit hit testing + mouse down/up {:?}", labels(&win));
        check_layout(&win);
        let before = pos(&plus);
        assert!(win.makeFirstResponder(Some(&plus)));
        assert!(std::ptr::eq(
            &*win.firstResponder().unwrap(),
            &**plus as &objc2_app_kit::NSResponder
        ));
        host.with_runtime(|ui| ui.take_stats());
        space(&win);
        assert_eq!(labels(&win), ["0", "10", "0"]);
        assert_eq!(
            host.with_runtime(|ui| ui.take_stats()),
            Stats {
                calculations: 1,
                writes: 1,
                ..Default::default()
            }
        );
        check_layout(&win);
        assert_eq!(pos(&plus), before);
        assert!(std::ptr::eq(&*plus, &*button(&win, 1, 2)));
        assert!(std::ptr::eq(&*number, &*label(&win, 1)));
        assert!(std::ptr::eq(
            &*win.firstResponder().unwrap(),
            &**plus as &objc2_app_kit::NSResponder
        ));
        println!("Space key {:?}, same objects and focus", labels(&win));
        for size in [NSSize::new(240., 180.), NSSize::new(660., 480.)] {
            win.setContentSize(size);
            check_layout(&win);
            assert!(std::ptr::eq(
                &*win.firstResponder().unwrap(),
                &**plus as &objc2_app_kit::NSResponder
            ));
        }
        click(&win, &button(&win, 1, 0));
        assert_eq!(labels(&win), ["0", "9", "0"]);
        let styled = button(&win, 2, 2);
        assert!(!styled.isBordered());
        assert!(styled.wantsLayer());
        click(&win, &styled);
        assert_eq!(labels(&win), ["0", "9", "1"]);
        assert!(std::ptr::eq(&*styled, &*button(&win, 2, 2)));
        win.close();
        assert!(host.is_closed());
        assert_eq!(
            host.with_runtime(|ui| ui.live_counts()),
            LiveCounts::default()
        );
        assert!(plus.action().is_none() && plus.target().is_none());
        assert!(plus.window().is_none());
        let (next, fresh) = launch();
        rust_native::macos::perform_click(&plus);
        assert_eq!(labels(&fresh), ["0", "0", "0"]);
        assert!(!std::ptr::eq(&*plus, &*button(&fresh, 1, 2)));
        click(&fresh, &button(&fresh, 2, 2));
        assert_eq!(labels(&fresh), ["0", "0", "1"]);
        fresh.close();
        assert!(next.is_closed());
        println!("AppKit close, detach and reopen OK");
    });
}
