//! Call UIKit's own marked-text API on the simulator main thread.
#[cfg(target_os = "ios")]
#[path = "../list_trial.rs"]
mod list_trial;
#[cfg(target_os = "ios")]
#[path = "../photo_probe.rs"]
mod photo_probe;
#[cfg(not(target_os = "ios"))]
fn main() {}

#[cfg(target_os = "ios")]
fn main() {
    if std::env::var_os("RNKIT_LIST_TRIAL").is_some() {
        list_trial::run();
        return;
    }
    use objc2_foundation::{NSRange, ns_string};
    use objc2_ui_kit::{UIControl, UILabel, UIStackView, UITextField, UITextInput};
    use rust_native::{Host, ios::UIKit};
    let host = Host::new(UIKit::new);
    accessible_reading();
    lookup_requests();
    inbox();
    host.mount(counter::fields());
    let stack = host.with_runtime(|ui| {
        ui.renderer()
            .root()
            .subviews()
            .objectAtIndex(0)
            .downcast::<UIStackView>()
            .unwrap()
    });
    let views = stack.arrangedSubviews();
    let draft = views.objectAtIndex(0).downcast::<UITextField>().unwrap();
    let label = views.objectAtIndex(1).downcast::<UILabel>().unwrap();
    let row = views.objectAtIndex(4).downcast::<UIStackView>().unwrap();
    let plus = row
        .arrangedSubviews()
        .objectAtIndex(0)
        .downcast::<UIControl>()
        .unwrap();
    for part in [ns_string!("ㅎ"), ns_string!("하"), ns_string!("한")] {
        draft.setMarkedText_selectedRange(Some(part), NSRange::new(1, 0));
        assert!(draft.markedTextRange().is_some());
        submit(&draft);
        assert_eq!(label.text().unwrap().to_string(), "");
    }
    for _ in 0..100 {
        activate(&plus);
    }
    assert_eq!(
        row.arrangedSubviews()
            .objectAtIndex(1)
            .downcast::<UILabel>()
            .unwrap()
            .text()
            .unwrap()
            .to_string(),
        "100"
    );
    assert!(draft.markedTextRange().is_some());
    assert_eq!(draft.text().unwrap().to_string(), "한");
    draft.unmarkText();
    assert_eq!(label.text().unwrap().to_string(), "한");
    submit(&draft);
    let count = row
        .arrangedSubviews()
        .objectAtIndex(1)
        .downcast::<UILabel>()
        .unwrap();
    assert_eq!(count.text().unwrap().to_string(), "101");
    host.close();
    println!("UIKit composition passed");
    recycle();
    history(false, false);
    history(true, false);
    if std::env::var_os("RNKIT_PHOTOS").is_some() {
        history(false, true)
    }
}

#[cfg(target_os = "ios")]
fn lookup_requests() {
    use objc2_foundation::{NSDate, NSRunLoop};
    use objc2_ui_kit::{UIButton, UILabel, UIStackView};
    use rust_native::{Host, ios::UIKit};
    let host = Host::new(UIKit::new);
    host.mount(counter::lookup());
    let stack = host.with_runtime(|ui| {
        ui.renderer()
            .root()
            .subviews()
            .objectAtIndex(0)
            .downcast::<UIStackView>()
            .unwrap()
    });
    let views = stack.arrangedSubviews();
    let filters = views.objectAtIndex(2).downcast::<UIStackView>().unwrap();
    let title = views.objectAtIndex(3).downcast::<UILabel>().unwrap();
    let add = views.objectAtIndex(4).downcast::<UIButton>().unwrap();
    let saved = views.objectAtIndex(5).downcast::<UILabel>().unwrap();
    let wait = |label: &UILabel, text: &str| {
        for _ in 0..180 {
            if label
                .text()
                .as_ref()
                .is_some_and(|value| value.to_string() == text)
            {
                return;
            }
            NSRunLoop::mainRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.015));
        }
        panic!("Expected {text}, found {:?}", label.text());
    };
    wait(&title, "봄을 기다리며");
    for i in [1, 2] {
        let filter = filters
            .arrangedSubviews()
            .objectAtIndex(i)
            .downcast::<UIButton>()
            .unwrap();
        activate(&filter);
    }
    wait(&title, "가을의 문장");
    activate(&add);
    activate(&add);
    wait(&saved, "가을의 문장 · 1회");
    NSRunLoop::mainRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.45));
    assert_eq!(title.text().unwrap().to_string(), "가을의 문장");
    assert_eq!(saved.text().unwrap().to_string(), "가을의 문장 · 1회");
    host.close();
    println!("UIKit resource, replacement and duplicate save passed");
}

#[cfg(target_os = "ios")]
fn accessible_reading() {
    use objc2::MainThreadOnly;
    use objc2_foundation::{NSRange, ns_string};
    use objc2_ui_kit::{
        NSObjectUIAccessibility, UIAccessibilityIdentification, UIButton, UILabel, UIStackView,
        UITextField, UITextInput,
    };
    use rust_native::{Host, ios::UIKit};
    let host = Host::new(UIKit::new);
    host.mount(counter::reading());
    let stack = host.with_runtime(|ui| {
        ui.renderer()
            .root()
            .subviews()
            .objectAtIndex(0)
            .downcast::<UIStackView>()
            .unwrap()
    });
    let views = stack.arrangedSubviews();
    let title = views.objectAtIndex(0).downcast::<UILabel>().unwrap();
    let field = views.objectAtIndex(1).downcast::<UITextField>().unwrap();
    let action = views.objectAtIndex(2).downcast::<UIButton>().unwrap();
    let status = views.objectAtIndex(3).downcast::<UILabel>().unwrap();
    let mtm = field.mtm();
    // Off-window UIKit exposes the explicit override. The XCUI test
    // covers the system's fallback from nil to the visible text.
    let override_label = || status.accessibilityLabel(mtm).map(|v| v.to_string());
    assert_eq!(override_label(), None);
    assert_eq!(status.text().unwrap().to_string(), "목록에 없음");
    assert_eq!(
        title.accessibilityIdentifier().unwrap().to_string(),
        "reading-title"
    );
    assert_eq!(
        field.accessibilityIdentifier().unwrap().to_string(),
        "book-title"
    );
    assert_eq!(
        action.accessibilityIdentifier().unwrap().to_string(),
        "book-action"
    );
    assert_eq!(
        field.accessibilityLabel(mtm).unwrap().to_string(),
        "책 제목"
    );
    assert_eq!(field.text().unwrap().to_string(), "여름의 책");
    let name = || action.accessibilityLabel(mtm).unwrap().to_string();
    assert_eq!(name(), "여름의 책 저장");
    assert_eq!(
        action.accessibilityHint(mtm).unwrap().to_string(),
        "읽기 목록에 추가합니다"
    );
    field.setMarkedText_selectedRange(Some(ns_string!("한")), NSRange::new(1, 0));
    assert!(field.markedTextRange().is_some());
    activate(&action);
    assert!(field.markedTextRange().is_some());
    assert_eq!(name(), "여름의 책 삭제");
    assert_eq!(status.text().unwrap().to_string(), "목록에 저장됨");
    assert_eq!(
        override_label().as_deref(),
        Some("여름의 책, 목록에 저장됨")
    );
    assert_eq!(
        action.accessibilityHint(mtm).unwrap().to_string(),
        "읽기 목록에서 뺍니다"
    );
    field.unmarkText();
    let current = field.text().unwrap().to_string();
    assert!(current.contains('한'));
    assert_eq!(name(), format!("{current} 삭제"));
    assert_eq!(override_label(), Some(format!("{current}, 목록에 저장됨")));
    activate(&action);
    assert_eq!(override_label(), None);
    assert_eq!(status.text().unwrap().to_string(), "목록에 없음");
    assert_eq!(name(), format!("{current} 저장"));
    assert_eq!(field.text().unwrap().to_string(), current);
    host.close();
    println!("UIKit reading, spoken name and composition passed");
}

#[cfg(target_os = "ios")]
fn history(cards: bool, photos: bool) {
    use objc2_foundation::{NSPoint, NSRange, ns_string};
    use objc2_ui_kit::{
        UICollectionView, UIControl, UILabel, UIStackView, UITextField, UITextInput,
    };
    use rust_native::{Host, ios::UIKit};
    let host = Host::new(UIKit::new);
    if photos {
        host.mount(counter::photos(counter::photo_urls()))
    } else if cards {
        host.mount(counter::cards())
    } else {
        host.mount(counter::history())
    }
    let stack = host.with_runtime(|ui| {
        ui.renderer()
            .root()
            .subviews()
            .objectAtIndex(0)
            .downcast::<UIStackView>()
            .unwrap()
    });
    let views = stack.arrangedSubviews();
    let rows = views
        .objectAtIndex(0)
        .subviews()
        .objectAtIndex(0)
        .downcast::<UICollectionView>()
        .unwrap();
    let buttons = views
        .objectAtIndex(1)
        .downcast::<UIStackView>()
        .unwrap()
        .arrangedSubviews();
    let press = |i| {
        activate(&buttons.objectAtIndex(i).downcast::<UIControl>().unwrap());
        rows.layoutIfNeeded()
    };
    rows.layoutIfNeeded();
    assert_eq!(rows.numberOfItemsInSection(0), 100_000);
    if cards || photos {
        use objc2_foundation::NSIndexPath;
        use objc2_ui_kit::{NSIndexPathUIKitAdditions, UIButton};
        let row = |i| {
            let cell = rows
                .cellForItemAtIndexPath(&NSIndexPath::indexPathForItem_inSection(i, 0))
                .unwrap();
            let children = cell.contentView().subviews();
            children
                .objectAtIndex(children.count() - 1)
                .downcast::<UIStackView>()
                .unwrap()
                .arrangedSubviews()
        };
        if photos {
            photo_probe::check(press, |i| {
                let view = row(i)
                    .objectAtIndex(0)
                    .downcast::<objc2_ui_kit::UIImageView>()
                    .unwrap();
                let image = view.image()?;
                // SAFETY: All image access is on the UIKit main thread.
                let value = unsafe { image.CGImage() }?;
                Some(std::ptr::from_ref(&*value) as usize)
            });
            host.close();
            return;
        }
        let pick = |i| row(i).objectAtIndex(1).downcast::<UIButton>().unwrap();
        let title = |i| pick(i).currentTitle().unwrap().to_string();
        let status = views.objectAtIndex(2).downcast::<UILabel>().unwrap();
        let initial = rows.visibleCells().count();
        assert!((1..=8).contains(&initial));
        let first = pick(0);
        activate(&first);
        activate(&pick(1));
        assert_eq!(title(0), "Pick");
        assert_eq!(title(1), "Picked");
        assert_eq!(status.text().unwrap().to_string(), "Selected 1000001");
        press(1);
        assert!(std::ptr::eq(&*first, &*pick(0)));
        assert_eq!(
            row(1)
                .objectAtIndex(0)
                .downcast::<UIStackView>()
                .unwrap()
                .arrangedSubviews()
                .objectAtIndex(1)
                .downcast::<UILabel>()
                .unwrap()
                .text()
                .unwrap()
                .to_string(),
            "수정된 메시지"
        );
        press(2);
        assert_eq!(title(99_999), "Pick");
        press(3);
        assert_eq!(title(1), "Picked");
        press(0);
        assert_eq!(rows.contentOffset().y, 7600.);
        assert_eq!(title(101), "Picked");
        press(4);
        assert_eq!(title(101), "Pick");
        host.close();
        println!("UIKit cards passed, {initial} visible");
        return;
    }
    let visible = || {
        let cells = rows.visibleCells();
        (0..cells.count())
            .map(|i| {
                cells
                    .objectAtIndex(i)
                    .contentView()
                    .subviews()
                    .objectAtIndex(0)
                    .downcast::<UILabel>()
                    .unwrap()
                    .text()
                    .unwrap()
                    .to_string()
            })
            .collect::<Vec<_>>()
    };
    println!("UIKit cells {:?}", visible());
    assert!((1..=10).contains(&visible().len()));
    press(2);
    println!("after edit {:?}", visible());
    assert!(visible().iter().any(|s| s.contains("수정된")));
    rows.setContentOffset(NSPoint::new(0., 2_400_019.));
    rows.layoutIfNeeded();
    let draft = views.objectAtIndex(2).downcast::<UITextField>().unwrap();
    draft.setMarkedText_selectedRange(Some(ns_string!("한")), NSRange::new(1, 0));
    press(0);
    assert_eq!(rows.contentOffset().y, 2_404_819.);
    press(1);
    press(3);
    println!(
        "UIKit after history y={} {:?}",
        rows.contentOffset().y,
        visible()
    );
    assert_eq!(rows.contentOffset().y, 2_404_939.);
    assert!(visible().iter().any(|s| s.starts_with("1050000")));
    assert!(draft.markedTextRange().is_some());
    draft.unmarkText();
    assert_eq!(
        views
            .objectAtIndex(3)
            .downcast::<UILabel>()
            .unwrap()
            .text()
            .unwrap()
            .to_string(),
        "한"
    );
    press(4);
    press(3);
    assert!(visible().iter().any(|s| s.starts_with("1100001")));
    host.close();
    println!("UIKit history passed");
}

// Dispatch only the target registered for Return. Text changes use a
// separate target. Exactly one action should be connected after a remount.
#[cfg(target_os = "ios")]
fn submit(field: &objc2_ui_kit::UITextField) {
    use objc2::msg_send;
    use objc2_ui_kit::UIControlEvents;
    let targets = field.allTargets().allObjects();
    let mut sent = 0;
    for index in 0..targets.count() {
        let target = targets.objectAtIndex(index);
        // SAFETY: Query a current field target on the main thread.
        let actions = unsafe {
            field.actionsForTarget_forControlEvent(
                Some(&target),
                UIControlEvents::EditingDidEndOnExit,
            )
        };
        if let Some(actions) = actions
            && actions.count() > 0
        {
            assert_eq!(actions.count(), 1);
            assert_eq!(actions.objectAtIndex(0).to_string(), "rnkitAction:");
            // SAFETY: The action listed by UIKit accepts the sending control.
            unsafe {
                let _: () = msg_send![&*target,rnkitAction:field];
            }
            sent += 1;
        }
    }
    assert_eq!(sent, 1);
}

// simctl spawn has no UIApplication to dispatch UIControl.sendActions.
// Invoke the same registered RNKit target directly and assert the result.
#[cfg(target_os = "ios")]
fn activate(control: &objc2_ui_kit::UIControl) {
    use objc2::{msg_send, runtime::AnyObject, sel};
    // SAFETY: allTargets and anyObject return borrowed Objective-C objects
    // kept alive by this autorelease scope and by the mounted button.
    unsafe {
        let targets: *mut AnyObject = msg_send![control, allTargets];
        let count: usize = msg_send![targets, count];
        assert_eq!(count, 1, "expected a single live button target");
        let target: *mut AnyObject = msg_send![targets, anyObject];
        assert!(!target.is_null());
        let responds: bool = msg_send![target,respondsToSelector:sel!(rnkitPress:)];
        assert!(responds);
        let _: () = msg_send![target,rnkitPress:control];
    }
}

// Exercise a real visible cell without depending on UICollectionView's
// choice of the next reusable cell. Hold the old objects to prove identity.
#[cfg(target_os = "ios")]
fn recycle() {
    use objc2::MainThreadOnly;
    use objc2_foundation::NSIndexPath;
    use objc2_ui_kit::{
        NSIndexPathUIKitAdditions, NSObjectUIAccessibility, UIAccessibilityIdentification,
        UIButton, UICollectionView, UIImageView, UILabel, UIStackView,
    };
    use rust_native::{Host, ios::UIKit, prelude::*};
    use std::{
        cell::{Cell, RefCell},
        ptr,
        rc::Rc,
    };
    let clicks = Rc::new(Cell::new(0u64));
    let disposed = Rc::new(Cell::new(0u64));
    let action = clicks.clone();
    let drops = disposed.clone();
    let handle = Rc::new(RefCell::new(None::<ListHandle<u64>>));
    let next = handle.clone();
    let feed = list([0u64])
        .key(|_| 1)
        .row_height(84)
        .render(move |&version| {
            let drops = drops.clone();
            on_dispose(move || drops.set(drops.get() + 1));
            let title = text(format!("v{version}"));
            if version == 22 {
                return row! { title };
            }
            let title = if version == 0 {
                title
                    .lines(2)
                    .bold()
                    .heading(2)
                    .test_id("first-title")
                    .accessibility_label("old label")
                    .accessibility_hint("old hint")
            } else if version == 23 {
                title.with_native(|v: &UILabel| v.setAlpha(0.25))
            } else {
                title
            };
            let action = action.clone();
            let next = next.clone();
            let pick = button(format!("pick {version}"))
                .enabled(version != 0)
                .on_press(move || {
                    action.set(action.get() + version);
                    if version == 25 {
                        next.borrow().as_ref().unwrap().replace(1, 26).unwrap();
                    }
                });
            let pick = if version == 0 {
                pick.background(Color::WHITE)
                    .foreground(Color::rgb(20, 30, 40))
                    .radius(8)
            } else {
                pick
            };
            let alt = if version == 20 {
                String::new()
            } else {
                format!("image {version}")
            };
            let image = image("")
                .dimensions(if version == 21 { 64 } else { 48 }, 48)
                .alt(alt);
            let row = row! { title, image, pick };
            if version == 0 {
                row.padding_edges(2, 0, 6, 0)
                    .border(1, Color::WHITE)
                    .elevation(2)
            } else {
                row
            }
        });
    let update = feed.handle();
    handle.replace(Some(feed.handle()));
    let host = Host::new(UIKit::new);
    host.mount(feed);
    let rows = host.with_runtime(|ui| {
        ui.renderer()
            .root()
            .subviews()
            .objectAtIndex(0)
            .subviews()
            .objectAtIndex(0)
            .downcast::<UICollectionView>()
            .unwrap()
    });
    rows.layoutIfNeeded();
    let cell = rows
        .cellForItemAtIndexPath(&NSIndexPath::indexPathForItem_inSection(0, 0))
        .unwrap();
    let stack = || {
        let children = cell.contentView().subviews();
        assert_eq!(children.count(), 1);
        children.objectAtIndex(0).downcast::<UIStackView>().unwrap()
    };
    let items = || stack().arrangedSubviews();
    let label = || items().objectAtIndex(0).downcast::<UILabel>().unwrap();
    let photo = || items().objectAtIndex(1).downcast::<UIImageView>().unwrap();
    let pick = || items().objectAtIndex(2).downcast::<UIButton>().unwrap();
    let original = (stack(), label(), photo(), pick());
    let mtm = rows.mtm();
    assert!(!original.3.isEnabled());
    assert_eq!(label().numberOfLines(), 2);
    assert_eq!(
        label().accessibilityIdentifier().unwrap().to_string(),
        "first-title"
    );
    assert!(stack().isLayoutMarginsRelativeArrangement());
    assert_eq!(stack().layer().borderWidth(), 1.);
    assert_eq!(original.3.layer().cornerRadius(), 8.);
    let constraints = original.3.constraints().count();
    for version in 1..=20 {
        update.replace(1, version).unwrap();
        assert!(ptr::eq(&*original.0, &*stack()));
        assert!(ptr::eq(&*original.1, &*label()));
        assert!(ptr::eq(&*original.2, &*photo()));
        assert!(ptr::eq(&*original.3, &*pick()));
        assert_eq!(label().text().unwrap().to_string(), format!("v{version}"));
        assert!(label().accessibilityIdentifier().is_none(), "stale test ID");
        assert!(label().accessibilityHint(mtm).is_none(), "stale hint");
        assert_ne!(
            label()
                .accessibilityLabel(mtm)
                .map(|s| s.to_string())
                .as_deref(),
            Some("old label")
        );
        assert_eq!(label().numberOfLines(), 1);
        assert!(!stack().isLayoutMarginsRelativeArrangement());
        assert_eq!(stack().layer().borderWidth(), 0.);
        assert_eq!(stack().layer().shadowOpacity(), 0.);
        assert_eq!(original.3.layer().cornerRadius(), 0.);
        assert!(original.3.backgroundColor().is_none());
        assert!(pick().isEnabled());
        assert_eq!(pick().constraints().count(), constraints);
        assert_eq!(photo().isAccessibilityElement(mtm), version != 20);
        if version < 20 {
            assert_eq!(
                photo().accessibilityLabel(mtm).unwrap().to_string(),
                format!("image {version}")
            );
        }
        activate(&original.3);
        assert_eq!(clicks.get(), version * (version + 1) / 2);
        assert_eq!(disposed.get(), version);
    }
    update.replace(1, 21).unwrap();
    assert!(!ptr::eq(&*original.2, &*photo()));
    assert!(original.3.superview().is_none());
    update.replace(1, 22).unwrap();
    assert_eq!(items().count(), 1);
    update.replace(1, 23).unwrap();
    let custom = label();
    assert_eq!(custom.alpha(), 0.25);
    update.replace(1, 24).unwrap();
    assert!(!ptr::eq(&*custom, &*label()));
    assert_eq!(label().alpha(), 1.);
    update.replace(1, 25).unwrap();
    activate(&pick());
    assert_eq!(label().text().unwrap().to_string(), "v26");
    host.close();
    assert_eq!(disposed.get(), 27);
    println!("UIKit row reuse passed, including replacement during press");
}

#[cfg(target_os = "ios")]
fn inbox() {
    use objc2::{DowncastTarget, Message, msg_send, rc::Retained, sel};
    use objc2_foundation::{NSDate, NSRange, NSRunLoop, ns_string};
    use objc2_ui_kit::{
        UIButton, UICollectionView, UIImageView, UILabel, UITextField, UITextInput, UIView,
    };
    use rust_native::{Host, ios::UIKit};
    fn find<T: DowncastTarget>(root: &UIView, test: &dyn Fn(&T) -> bool) -> Option<Retained<T>> {
        if root.isHidden() {
            return None;
        }
        if let Ok(v) = root.retain().downcast::<T>()
            && test(&v)
        {
            return Some(v);
        }
        let views = root.subviews();
        (0..views.count()).find_map(|i| find(&views.objectAtIndex(i), test))
    }
    fn wait(ready: impl Fn() -> bool) {
        for _ in 0..240 {
            if ready() {
                return;
            }
            NSRunLoop::mainRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.02));
        }
        assert!(ready(), "inbox did not complete");
    }
    let host = Host::new(UIKit::new);
    host.mount(counter::inbox());
    let root = host.with_runtime(|ui| ui.renderer().root().retain());
    let rows = find::<UICollectionView>(&root, &|_| true).unwrap();
    let draft = find::<UITextField>(&root, &|_| true).unwrap();
    let button = |name: &str| {
        find::<UIButton>(&root, &|b| {
            b.currentTitle().is_some_and(|s| s.to_string() == name)
        })
        .unwrap_or_else(|| panic!("missing {name}"))
    };
    let tap = |name: &str| {
        let b = button(name);
        assert!(b.isEnabled());
        // SAFETY: RNKit's styled UIKit control is its own target. In this
        // main-thread probe there is no UIApplication for sendActions.
        unsafe {
            let valid: bool = msg_send![&*b, respondsToSelector:sel!(activate)];
            assert!(valid);
            let _: () = msg_send![&*b, activate];
        }
    };
    let label = |text: &str| {
        find::<UILabel>(&root, &|b| b.text().is_some_and(|s| s.to_string() == text)).is_some()
    };
    rows.layoutIfNeeded();
    assert_eq!(rows.numberOfItemsInSection(0), 100_000);
    rows.setContentOffset(objc2_foundation::NSPoint::new(0., 19.));
    rows.layoutIfNeeded();
    tap("이전 대화");
    for part in [ns_string!("ㅎ"), ns_string!("하"), ns_string!("한")] {
        draft.setMarkedText_selectedRange(Some(part), NSRange::new(1, 0));
    }
    wait(|| label("100,100개"));
    rows.layoutIfNeeded();
    if std::env::var_os("RNKIT_PHOTOS").is_some() {
        wait(|| find::<UIImageView>(&rows, &|view| view.image().is_some()).is_some());
    }
    assert_eq!(rows.contentOffset().y, 7219.);
    assert_eq!(rows.numberOfItemsInSection(0), 100_100);
    assert!(draft.markedTextRange().is_some());
    let selection = draft.selectedTextRange().unwrap();
    let start = draft.beginningOfDocument();
    assert_eq!(
        draft.offsetFromPosition_toPosition(&start, &selection.start()),
        1
    );
    assert_eq!(
        draft.offsetFromPosition_toPosition(&start, &selection.end()),
        1
    );
    assert_eq!(draft.text().unwrap().to_string(), "한");
    assert!(!button("전송").isEnabled());
    submit(&draft);
    assert!(draft.markedTextRange().is_some());
    assert_eq!(rows.numberOfItemsInSection(0), 100_100);
    draft.unmarkText();
    tap("보관함");
    wait(|| label("아직 보관한 문장이 없어요"));
    tap("대화");
    let again = find::<UITextField>(&root, &|_| true).unwrap();
    assert!(std::ptr::eq(&*draft, &*again));
    assert_eq!(draft.text().unwrap().to_string(), "한");
    assert_eq!(rows.contentOffset().y, 7219.);
    submit(&draft);
    wait(|| label("100,101개"));
    rows.layoutIfNeeded();
    assert!(draft.text().unwrap().is_empty());
    assert!(!button("전송").isEnabled());
    assert_eq!(
        rows.contentSize().height - rows.bounds().size.height,
        rows.contentOffset().y
    );
    assert_eq!(rows.numberOfItemsInSection(0), 100_101);
    host.close();
    println!("UIKit inbox passed with composition, 100 inserts, tab return and send");
}
