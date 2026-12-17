//! Exercises the actual collection and field editor in a graphical AppKit session.
#[cfg(target_os = "macos")]
#[path = "../list_trial.rs"]
mod list_trial;
#[cfg(target_os = "macos")]
#[path = "../photo_probe.rs"]
mod photo_probe;

#[cfg(not(target_os = "macos"))]
fn main() {}
#[cfg(target_os = "macos")]
fn main() {
    use objc2::{Message, rc::autoreleasepool};
    use objc2_app_kit::NSIndexPathNSCollectionViewAdditions;
    use objc2_app_kit::{
        NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSApplication,
        NSApplicationActivationPolicy, NSBitmapImageFileType, NSButton, NSCollectionView,
        NSScrollView, NSStackView, NSTextField, NSTextInputClient, NSTextView,
    };
    use objc2_foundation::NSIndexPath;
    use objc2_foundation::{MainThreadMarker, NSDictionary, NSPoint, NSRange, NSSize, ns_string};
    use rust_native::{
        Host,
        macos::{AppKit, perform_click},
    };
    autoreleasepool(|_| {
        let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        app.finishLaunching();
        if std::env::var_os("RNKIT_LIST_TRIAL").is_some() {
            list_trial::run();
            return;
        }
        let host = Host::new(|events| AppKit::new("RNKit · History", events));
        let cards = std::env::var_os("RNKIT_CARDS").is_some();
        let photos = std::env::var_os("RNKIT_PHOTOS").is_some();
        if photos {
            host.mount(counter::photos(counter::photo_urls()))
        } else if cards {
            host.mount(counter::cards())
        } else {
            host.mount(counter::history())
        }
        let win = host.with_runtime(|ui| {
            ui.renderer().show();
            ui.renderer().window().retain()
        });
        win.setContentSize(NSSize::new(400., 480.));
        if std::env::var_os("RNKIT_CAPTURE").is_some() {
            // SAFETY: AppKit exports this constant on every supported system.
            win.setAppearance(
                NSAppearance::appearanceNamed(unsafe { NSAppearanceNameAqua }).as_deref(),
            );
        }
        let content = win.contentView().unwrap();
        let refresh = || {
            content.layoutSubtreeIfNeeded();
            win.displayIfNeeded()
        };
        refresh();
        let stack = content
            .subviews()
            .objectAtIndex(0)
            .downcast::<NSStackView>()
            .unwrap();
        let controls = stack.arrangedSubviews();
        let scroll = controls
            .objectAtIndex(0)
            .subviews()
            .objectAtIndex(0)
            .downcast::<NSScrollView>()
            .unwrap();
        let rows = scroll
            .documentView()
            .unwrap()
            .downcast::<NSCollectionView>()
            .unwrap();
        let buttons = controls
            .objectAtIndex(1)
            .downcast::<NSStackView>()
            .unwrap()
            .arrangedSubviews();
        let press = |i| {
            perform_click(&buttons.objectAtIndex(i).downcast::<NSButton>().unwrap());
            refresh()
        };
        let visible = || {
            let items = rows.visibleItems();
            (0..items.count())
                .map(|i| {
                    items
                        .objectAtIndex(i)
                        .textField()
                        .unwrap()
                        .stringValue()
                        .to_string()
                })
                .collect::<Vec<_>>()
        };
        let y = || scroll.contentView().bounds().origin.y;
        let row = |i| {
            let cell = rows
                .itemAtIndexPath(&NSIndexPath::indexPathForItem_inSection(i, 0))
                .unwrap();
            let children = cell.view().subviews();
            children
                .objectAtIndex(children.count() - 1)
                .downcast::<NSStackView>()
                .unwrap()
                .arrangedSubviews()
        };
        if photos {
            photo_probe::check(press, |i| {
                let view = row(i).objectAtIndex(0);
                let layer = view.layer()?;
                // SAFETY: Layer contents here are CGImage references owned
                // by this view, read on the AppKit main thread.
                let value = unsafe { layer.contents() }?;
                Some(std::ptr::from_ref(&*value) as usize)
            });
            refresh();
        }
        let pick = |i| row(i).objectAtIndex(1).downcast::<NSButton>().unwrap();
        let title = |i| pick(i).title().to_string();
        if cards {
            perform_click(&pick(0));
            perform_click(&pick(1));
            refresh();
            assert_eq!(title(0), "Pick");
            assert_eq!(title(1), "Picked");
            assert_eq!(
                controls
                    .objectAtIndex(2)
                    .downcast::<NSTextField>()
                    .unwrap()
                    .stringValue()
                    .to_string(),
                "Selected 1000001"
            );
        }
        println!(
            "count {} frame {:?} visible {:?}",
            rows.numberOfItemsInSection(0),
            rows.frame(),
            rows.visibleItems().count()
        );
        assert_eq!(rows.numberOfItemsInSection(0), 100_000);
        assert!((1..=10).contains(&rows.visibleItems().count()));
        if let Some(path) = std::env::var_os("RNKIT_CAPTURE") {
            win.makeFirstResponder(None);
            let rect = content.bounds();
            let rep = content.bitmapImageRepForCachingDisplayInRect(rect).unwrap();
            content.cacheDisplayInRect_toBitmapImageRep(rect, &rep);
            // SAFETY: PNG supports the default options represented by an empty dictionary.
            let bytes = unsafe {
                rep.representationUsingType_properties(
                    NSBitmapImageFileType::PNG,
                    &NSDictionary::new(),
                )
            }
            .unwrap();
            std::fs::write(path, bytes.to_vec()).unwrap();
        }
        if photos {
            host.close();
            return;
        }
        if cards {
            let first = pick(0);
            press(1);
            assert!(std::ptr::eq(&*first, &*pick(0)));
            assert_eq!(
                row(1)
                    .objectAtIndex(0)
                    .downcast::<NSStackView>()
                    .unwrap()
                    .arrangedSubviews()
                    .objectAtIndex(1)
                    .downcast::<NSTextField>()
                    .unwrap()
                    .stringValue()
                    .to_string(),
                "수정된 메시지"
            );
            press(2);
            assert_eq!(title(99_999), "Pick");
            press(3);
            assert_eq!(title(1), "Picked");
            press(0);
            assert_eq!(y(), 7600.);
            assert_eq!(title(101), "Picked");
            press(4);
            assert_eq!(title(101), "Pick");
            println!(
                "AppKit cards passed, {} visible",
                rows.visibleItems().count()
            );
            host.close();
            if std::env::var_os("RNKIT_MEASURE").is_some() {
                measure_cards()
            }
            return;
        }
        press(2);
        assert!(visible().iter().any(|s| s.contains("수정된")));
        let input = controls.objectAtIndex(2).downcast::<NSTextField>().unwrap();
        assert!(win.makeFirstResponder(Some(&input)));
        let editor = input
            .currentEditor()
            .unwrap()
            .downcast::<NSTextView>()
            .unwrap();
        // SAFETY: NSNotFound selects the current marked range.
        unsafe {
            editor.setMarkedText_selectedRange_replacementRange(
                ns_string!("한"),
                NSRange::new(1, 0),
                NSRange::new(isize::MAX as usize, 0),
            )
        };
        scroll
            .contentView()
            .scrollToPoint(NSPoint::new(0., 2_400_019.));
        scroll.reflectScrolledClipView(&scroll.contentView());
        refresh();
        assert_eq!(y(), 2_400_019.);
        press(0);
        assert_eq!(y(), 2_404_819.);
        press(1);
        press(3);
        assert_eq!(y(), 2_404_939.);
        println!("after prepend + resize y={} {:?}", y(), visible());
        assert!(visible().iter().any(|s| s.starts_with("1050000")));
        assert!(editor.hasMarkedText());
        editor.unmarkText();
        assert_eq!(
            controls
                .objectAtIndex(3)
                .downcast::<NSTextField>()
                .unwrap()
                .stringValue()
                .to_string(),
            "한"
        );
        press(4);
        press(3);
        assert!(visible().iter().any(|s| s.starts_with("1100001")));
        host.close();
        println!("AppKit history passed");
        if std::env::var_os("RNKIT_MEASURE").is_some() {
            measure();
        }
    })
}

/// Measure the same visible label through the list handle and through
/// AppKit directly. Both paths look up the cell and convert UTF-8 on each
/// write. Timings end at the setter, before deferred layout and display.
#[cfg(target_os = "macos")]
fn measure() {
    use objc2::{Message, rc::autoreleasepool};
    use objc2_app_kit::{NSCollectionView, NSIndexPathNSCollectionViewAdditions, NSScrollView};
    use objc2_foundation::{NSIndexPath, NSString};
    use rust_native::{Host, macos::AppKit, prelude::*};
    use std::time::Instant;

    let host = Host::new(|events| AppKit::new("RNKit · Row update", events));
    let list = list((0..100_000u64).map(|n| (n, false)))
        .key(|v| v.0)
        .render(|v| title(v.1));
    let handle = list.handle();
    host.mount(list);
    let win = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    let content = win.contentView().unwrap();
    content.layoutSubtreeIfNeeded();
    win.displayIfNeeded();
    let scroll = content
        .subviews()
        .objectAtIndex(0)
        .subviews()
        .objectAtIndex(0)
        .downcast::<NSScrollView>()
        .unwrap();
    let rows = scroll
        .documentView()
        .unwrap()
        .downcast::<NSCollectionView>()
        .unwrap();
    fn title(on: bool) -> &'static str {
        if on {
            "수정된 메시지"
        } else {
            "원래 메시지"
        }
    }
    let label = || {
        rows.itemAtIndexPath(&NSIndexPath::indexPathForItem_inSection(2, 0))
            .unwrap()
            .textField()
            .unwrap()
    };
    let mut samples = [Vec::new(), Vec::new()];
    for round in 0..35 {
        for mode in [round % 2, 1 - round % 2] {
            autoreleasepool(|_| {
                let start = Instant::now();
                for n in 0..200 {
                    let value = n % 2 == 0;
                    if mode == 0 {
                        label().setStringValue(&NSString::from_str(title(value)))
                    } else {
                        handle.replace(2, (2, value)).unwrap()
                    }
                }
                let elapsed = start.elapsed().as_nanos() / 200;
                if round >= 4 {
                    samples[mode].push(elapsed);
                }
                assert_eq!(label().stringValue().to_string(), title(false));
                content.layoutSubtreeIfNeeded();
                win.displayIfNeeded();
            });
        }
    }
    for (name, mut times) in ["AppKit direct", "ListHandle replace"]
        .into_iter()
        .zip(samples)
    {
        times.sort_unstable();
        println!(
            "{name} visible row setter median {} ns, p95 {} ns (31 rounds x 200)",
            times[15], times[29]
        );
    }
    host.close();
}

/// Compare synchronous updates of the same label in a two-control row.
/// A retained AppKit pointer is the lower bound. Layout and display run
/// after each group, outside the timed interval.
#[cfg(target_os = "macos")]
fn measure_cards() {
    use objc2::{Message, rc::autoreleasepool};
    use objc2_app_kit::{
        NSCollectionView, NSIndexPathNSCollectionViewAdditions, NSScrollView, NSStackView,
        NSTextField,
    };
    use objc2_foundation::{NSIndexPath, NSString};
    use rust_native::{Host, macos::AppKit, prelude::*};
    use std::{cell::RefCell, rc::Rc, time::Instant};

    fn title(active: bool) -> &'static str {
        if active {
            "수정된 메시지"
        } else {
            "원래 메시지"
        }
    }
    let live = Rc::new(RefCell::new(None));
    let slot = live.clone();
    let list = list((0..100_000u64).map(|id| (id, false)))
        .key(|entry| entry.0)
        .row_height(76)
        .render(move |&(id, value)| {
            let active = state(|| value);
            if id == 1 {
                slot.replace(Some((updater(), active)));
            }
            row! {
                text(move||title(active.get())).min_width(152),
                button("Edit").min_width(84).on_press(move|| active.set(!active.get()))
            }
            .gap(12)
        });
    let handle = list.handle();
    let host = Host::new(|events| AppKit::new("RNKit · Card update", events));
    host.mount(list);
    let win = host.with_runtime(|ui| {
        ui.renderer().show();
        ui.renderer().window().retain()
    });
    let content = win.contentView().unwrap();
    content.layoutSubtreeIfNeeded();
    win.displayIfNeeded();
    let scroll = content
        .subviews()
        .objectAtIndex(0)
        .subviews()
        .objectAtIndex(0)
        .downcast::<NSScrollView>()
        .unwrap();
    let rows = scroll
        .documentView()
        .unwrap()
        .downcast::<NSCollectionView>()
        .unwrap();
    let label = || {
        let cell = rows
            .itemAtIndexPath(&NSIndexPath::indexPathForItem_inSection(1, 0))
            .unwrap();
        let children = cell.view().subviews();
        assert_eq!(children.count(), 1);
        children
            .objectAtIndex(0)
            .downcast::<NSStackView>()
            .unwrap()
            .arrangedSubviews()
            .objectAtIndex(0)
            .downcast::<NSTextField>()
            .unwrap()
    };
    let mut samples = [Vec::new(), Vec::new(), Vec::new()];
    for round in 0..35 {
        for i in 0..3 {
            let mode = (i + round) % 3;
            autoreleasepool(|_| {
                let field = label();
                let (update, active) = live.borrow().clone().unwrap();
                let start = Instant::now();
                for n in 0..100 {
                    let value = n % 2 == 0;
                    match mode {
                        0 => field.setStringValue(&NSString::from_str(title(value))),
                        1 => update.run(|| active.set(value)).unwrap(),
                        _ => handle.replace(1, (1, value)).unwrap(),
                    }
                }
                let elapsed = start.elapsed().as_nanos() / 100;
                if round >= 4 {
                    samples[mode].push(elapsed)
                }
                assert_eq!(label().stringValue().to_string(), title(false));
                assert_eq!(active.is_alive(), mode != 2);
                assert_eq!(std::ptr::eq(&*field, &*label()), mode != 2);
                content.layoutSubtreeIfNeeded();
                win.displayIfNeeded();
            });
        }
    }
    for (name, mut data) in [
        "AppKit retained label",
        "Row updater + state",
        "Whole row replace",
    ]
    .into_iter()
    .zip(samples)
    {
        data.sort_unstable();
        println!(
            "{name} median {} ns, p95 {} ns (31 rounds x 100)",
            data[15], data[29]
        );
    }
    host.close();
}
