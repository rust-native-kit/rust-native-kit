//! Run alongside examples/counter/photos.py for the complete desktop flow.
#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    use objc2::{
        DowncastTarget, Message,
        rc::{Retained, autoreleasepool},
    };
    use objc2_app_kit::{
        NSApplication, NSApplicationActivationPolicy, NSButton, NSCollectionView,
        NSIndexPathNSCollectionViewAdditions, NSScrollView, NSTextField, NSTextInputClient,
        NSTextView, NSView,
    };
    use objc2_foundation::{
        MainThreadMarker, NSDate, NSIndexPath, NSPoint, NSRange, NSRunLoop, NSSize, ns_string,
    };
    use rust_native::{
        Host,
        macos::{AppKit, perform_click},
    };

    fn find<T: DowncastTarget>(root: &NSView, test: &dyn Fn(&T) -> bool) -> Option<Retained<T>> {
        if root.isHidden() {
            return None;
        }
        if let Ok(node) = root.retain().downcast::<T>()
            && test(&node)
        {
            return Some(node);
        }
        let children = root.subviews();
        (0..children.count()).find_map(|i| find(&children.objectAtIndex(i), test))
    }
    autoreleasepool(|_| {
        let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        app.finishLaunching();
        let host = Host::new(|events| AppKit::new("Inbox · AppKit", events));
        host.mount(counter::inbox());
        let win = host.with_runtime(|ui| {
            ui.renderer().show();
            ui.renderer().window().retain()
        });
        win.setContentSize(NSSize::new(410., 510.));
        let root = win.contentView().unwrap();
        let refresh = || {
            root.layoutSubtreeIfNeeded();
            win.displayIfNeeded()
        };
        let wait = |condition: &dyn Fn() -> bool| {
            for _ in 0..220 {
                refresh();
                if condition() {
                    return;
                }
                NSRunLoop::mainRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.02));
            }
            assert!(condition(), "Inbox timed out");
        };
        refresh();
        let editor = || find::<NSTextField>(&root, &|n| n.isEditable()).expect("draft");
        let label = |text: &str| {
            find::<NSTextField>(&root, &|n| n.stringValue().to_string() == text).is_some()
        };
        let action = |title: &str| {
            find::<NSButton>(&root, &|n| n.title().to_string() == title)
                .unwrap_or_else(|| panic!("missing {title}"))
        };
        let click = |title: &str| {
            let button = action(title);
            assert!(button.isEnabled());
            perform_click(&button);
            refresh()
        };
        let scroll = find::<NSScrollView>(&root, &|_| true).unwrap();
        let rows = find::<NSCollectionView>(&scroll, &|_| true).unwrap();
        let cell = |i| {
            rows.itemAtIndexPath(&NSIndexPath::indexPathForItem_inSection(i, 0))
                .unwrap()
                .view()
        };
        let offset = || scroll.contentView().bounds().origin.y;
        let draft = editor();
        assert_eq!(rows.numberOfItemsInSection(0), 100_000);
        scroll.contentView().scrollToPoint(NSPoint::new(0., 19.));
        scroll.reflectScrolledClipView(&scroll.contentView());
        refresh();
        assert_eq!(offset(), 19.);
        assert!(win.makeFirstResponder(Some(&draft)));
        let edit = draft
            .currentEditor()
            .unwrap()
            .downcast::<NSTextView>()
            .unwrap();
        // SAFETY: NSNotFound replaces the current marked range on AppKit's UI thread.
        unsafe {
            edit.setMarkedText_selectedRange_replacementRange(
                ns_string!("한"),
                NSRange::new(1, 0),
                NSRange::new(isize::MAX as usize, 0),
            );
        }
        click("이전 대화");
        wait(&|| label("100,100개"));
        assert_eq!(rows.numberOfItemsInSection(0), 100_100);
        assert_eq!(offset(), 7219.);
        if std::env::var_os("RNKIT_PHOTOS").is_some() {
            wait(&|| {
                find::<NSView>(&cell(100), &|n| {
                    n.layer().is_some_and(|l| {
                        // SAFETY: Reachability alone is enough. No layer contents are kept.
                        unsafe { l.contents().is_some() }
                    })
                })
                .is_some()
            });
        }
        assert!(edit.hasMarkedText());
        assert_eq!(edit.selectedRange(), NSRange::new(1, 0));
        assert!(!action("전송").isEnabled());
        edit.unmarkText();
        wait(&|| action("전송").isEnabled());
        let detail = |button: &str| {
            let card = find::<NSButton>(&cell(101), &|_| true).unwrap();
            perform_click(&card);
            wait(&|| label("산책 기록"));
            click(button);
            wait(&|| label("100,100개"));
        };
        detail("돌아가기");
        detail("보관하기");
        click("보관함");
        wait(&|| label("마지막으로 보관한 문장"));
        assert!(label("저녁 구름이 예쁘다"));
        click("대화");
        wait(&|| label("100,100개"));
        assert!(std::ptr::eq(&*editor(), &*draft));
        assert_eq!(draft.stringValue().to_string(), "한");
        assert_eq!(offset(), 7219.);
        click("전송");
        wait(&|| label("100,101개"));
        assert_eq!(rows.numberOfItemsInSection(0), 100_101);
        assert_eq!(
            offset(),
            rows.frame().size.height - scroll.contentView().bounds().size.height
        );
        assert!(!action("전송").isEnabled());
        assert!((1..=10).contains(&rows.visibleItems().count()));
        println!(
            "AppKit inbox passed, {} cells visible, 100 prepended and one sent",
            rows.visibleItems().count()
        );
        host.close();
    });
}
