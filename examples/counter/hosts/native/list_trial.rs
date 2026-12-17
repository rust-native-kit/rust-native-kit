//! Measure synchronous list updates (including native layout).
use objc2_foundation::{NSIndexPath, NSPoint};
use rust_native::{Host, prelude::*};
use std::{cell::Cell, rc::Rc, time::Instant};

const HEIGHT: u16 = 76;
const WARMUP: usize = 8;
const SAMPLES: usize = 60;

pub(super) fn run() {
    page_constraints();
    edits_while_scrolling();
    let host = new_host();
    let binds = Rc::new(Cell::new(0usize));
    let drops = Rc::new(Cell::new(0usize));
    let selected = Rc::new(Cell::new(0u64));
    let renders = binds.clone();
    let disposals = drops.clone();
    let picked = selected.clone();
    let feed = list(1_000_000..1_100_000u64)
        .key(|id| *id)
        .row_height(HEIGHT)
        .render(move |&id| {
            renders.set(renders.get() + 1);
            let drops = disposals.clone();
            on_dispose(move || drops.set(drops.get() + 1));
            let picked = picked.clone();
            row! {
                text(format!("Message {id}")),
                button("Pick").on_press(move || picked.set(id)),
            }
            .gap(8)
        })
        .min_height(HEIGHT * 4)
        .preserve_scroll_position(true)
        .follow_end(Follow::WhenAtEnd);
    let handle = feed.handle();
    host.mount(feed);
    let view = Viewport::new(&host);
    view.flush();
    let rows = &view.rows;
    assert_eq!(rows.numberOfItemsInSection(0), 100_000);
    view.scroll(19.);
    let check = |index: isize, id: u64| {
        selected.set(0);
        view.pick(index, id);
        assert_eq!(selected.get(), id);
    };
    let mut first = 1_000_000u64;
    let mut last = 1_100_000u64;
    for mode in ["append_away", "prepend_100", "append_follow"] {
        if mode == "append_follow" {
            handle.scroll_to_end();
            view.flush();
        }
        let mut elapsed = Vec::with_capacity(SAMPLES);
        let mut created = 0;
        let mut peak = 0;
        let mut retained = 0;
        for i in 0..(WARMUP + SAMPLES) {
            objc2::rc::autoreleasepool(|_| {
                let before = binds.get();
                let start = Instant::now();
                if mode == "prepend_100" {
                    handle.prepend(first - 100..first).unwrap();
                    first -= 100;
                } else {
                    handle.append([last]).unwrap();
                    last += 1;
                }
                view.flush();
                if i >= WARMUP {
                    elapsed.push(start.elapsed().as_nanos());
                    created += binds.get() - before;
                }
                let n = (last - first) as isize;
                assert_eq!(rows.numberOfItemsInSection(0), n);
                assert_eq!(view.extent(), n as f64 * f64::from(HEIGHT));
                if mode == "append_follow" {
                    assert_eq!(view.offset(), view.extent() - view.height());
                    check(n - 1, last - 1);
                } else {
                    let index = (1_000_000 - first) as isize;
                    assert_eq!(view.offset(), 19. + index as f64 * f64::from(HEIGHT));
                    check(index, 1_000_000);
                }
                let live = binds.get() - drops.get();
                peak = peak.max(live);
                retained = retained.max(live.saturating_sub(view.active()));
            });
        }
        if mode == "append_follow" {
            assert_eq!(created, SAMPLES, "expected one new row per message");
        } else {
            assert_eq!(created, 0, "existing rows should remain mounted");
        }
        assert_eq!(retained, 0, "detached rows kept their Rust bindings");
        elapsed.sort_unstable();
        println!(
            "{NAME} {mode} samples={SAMPLES} binds={created} peak={peak} detached={retained} median_ns={} p95_ns={}",
            elapsed[SAMPLES / 2],
            elapsed[SAMPLES * 95 / 100 - 1]
        );
    }
    // Move back to a recycled row, apply a late measurement above it,
    // then import a page large enough to take the bounded reload path.
    let index = (1_000_000 - first) as isize;
    handle.scroll_to_key(1_000_000).unwrap();
    view.flush();
    view.scroll(view.offset() + 19.);
    check(index, 1_000_000);
    handle.set_height(first, HEIGHT + 16).unwrap();
    view.flush();
    check(index, 1_000_000);
    let marked = view.offset();
    assert_eq!(marked, 35. + index as f64 * f64::from(HEIGHT));
    handle.prepend(first - 2_000..first).unwrap();
    view.flush();
    assert_eq!(view.offset(), marked + 2_000. * f64::from(HEIGHT));
    check(index + 2_000, 1_000_000);
    handle.replace(1_000_000, 1_000_000).unwrap();
    view.flush();
    check(index + 2_000, 1_000_000);
    // The newly inserted rows can have different heights. Follow the
    // existing first visible row rather than its previous array position.
    let anchor = view.offset();
    let index = index + 2_000;
    handle.insert_before(1_000_000, [900_000, 900_001]).unwrap();
    view.flush();
    assert_eq!(view.offset(), anchor + 152.);
    check(index + 2, 1_000_000);
    handle.set_height(900_001, 123).unwrap();
    view.flush();
    assert_eq!(view.offset(), anchor + 199.);
    handle.move_after(900_001, 1_000_001).unwrap();
    view.flush();
    assert_eq!(view.offset(), anchor + 76.);
    check(index + 1, 1_000_000);
    check(index + 3, 900_001);
    handle.move_before(1_000_000, 999_999).unwrap();
    view.flush();
    assert_eq!(view.offset(), anchor - 76.);
    check(index - 1, 1_000_000);
    assert_eq!(handle.remove(1_000_000), Ok(1_000_000));
    view.flush();
    assert_eq!(view.offset(), anchor - 95.);
    check(index - 1, 999_999);
    assert_eq!(handle.remove(900_000), Ok(900_000));
    view.flush();
    check(index, 1_000_001);
    handle.clear().unwrap();
    view.flush();
    assert_eq!(rows.numberOfItemsInSection(0), 0);
    assert_eq!(view.offset(), 0.);
    handle.append(0..10).unwrap();
    view.flush();
    check(9, 9);
    #[cfg(target_os = "macos")]
    {
        view.scroll(19.);
        let before = binds.get();
        for _ in 0..32 {
            view.off_window(|| {});
            check(1, 1);
            assert_eq!(view.offset(), 19.);
        }
        assert_eq!(
            binds.get(),
            before,
            "each visible cell should survive detaching its page"
        );
        view.off_window(|| {
            handle.replace(1, 1).unwrap();
            handle.move_before(3, 2).unwrap();
            handle.remove(4).unwrap();
            handle.insert_after(2, [14]).unwrap();
        });
        assert!(binds.get() > before);
        check(1, 1);
        check(2, 3);
        check(3, 2);
        check(4, 14);
        view.off_window(|| {
            handle.clear().unwrap();
            handle.append(20..30).unwrap();
        });
        // An empty list is already at the end. The follow policy still
        // applies to the first page appended while the tab is detached.
        assert_eq!(view.offset(), view.extent() - view.height());
        check(9, 29);
    }
    host.close();
    assert_eq!(binds.get(), drops.get());
    for preserve in [true, false] {
        first_page(preserve);
    }
}

fn edits_while_scrolling() {
    // Move one row without flushing. The collection can request the newly
    // exposed cell by its pre-batch position after Rust already edited the list.
    let host = new_host();
    let mut ids = (10_000..11_000u64).collect::<Vec<_>>();
    let pressed = Rc::new(Cell::new(0));
    let action = pressed.clone();
    let list = list(ids.iter().copied())
        .key(|id| *id)
        .row_height(HEIGHT)
        .render(move |&id| {
            let picked = action.clone();
            row! {
                text(format!("Message {id}")),
                button("Pick").on_press(move || picked.set(id)),
            }
            .gap(8)
        })
        .min_height(HEIGHT * 4)
        .preserve_scroll_position(true);
    let handle = list.handle();
    host.mount(list);
    let view = Viewport::new(&host);
    let h = f64::from(HEIGHT);
    view.scroll(h * 500. + 19.);
    let mut checks = 0;
    for i in 0..32 {
        let dy = if i < 16 { h } else { -h };
        let target = view.offset() + dy;
        let anchor = ids[(target / h).floor() as usize];
        view.start_scroll(target);
        let fresh = 20_000 + i;
        let head = ids[0];
        let tail = *ids.last().unwrap();
        match i % 4 {
            0 => {
                handle.insert_before(head, [fresh]).unwrap();
                ids.insert(0, fresh);
            }
            1 => {
                handle.move_after(head, tail).unwrap();
                ids.rotate_left(1);
            }
            2 => {
                handle.move_before(tail, head).unwrap();
                ids.rotate_right(1);
            }
            _ => {
                assert_eq!(handle.remove(head).unwrap(), ids.remove(0));
            }
        }
        view.flush();
        let top = ids.iter().position(|id| *id == anchor).unwrap();
        assert_eq!(view.offset(), h * top as f64 + 19., "{NAME} step {i}");
        let end = ((view.offset() + view.height()) / h).ceil() as usize;
        for (index, &id) in ids.iter().enumerate().take(end).skip(top) {
            pressed.set(0);
            view.pick(index as isize, id);
            assert_eq!(pressed.get(), id, "{NAME} step {i}, index {index}");
            checks += 1;
        }
    }
    println!("{NAME} 32 pending scroll edits, {checks} visible labels and actions matched");
    // Give adjacent cells different sizes. Remove an incoming cell, move
    // the anchor itself and reorder partially visible controls in both
    // directions before the collection has handled the scroll.
    let mut sizes = vec![HEIGHT; ids.len()];
    for index in (470..550).step_by(2) {
        sizes[index] = HEIGHT + 16 + (index % 3) as u16 * 8;
        handle.set_height(ids[index], sizes[index]).unwrap();
    }
    let sum = |items: &[u16]| items.iter().map(|&n| f64::from(n)).sum::<f64>();
    let mut total = 0;
    view.scroll(sum(&sizes[..500]) + 19.);
    for step in 0..32 {
        let from = if (step / 8) % 2 == 0 { 501 } else { 499 };
        let y = sum(&sizes[..from]) + 19.;
        let mut anchor = ids[from];
        let mut inside = 19.;
        let (a, b) = match step % 8 {
            0 => (from + 3, None),
            1 => (from, Some(from + 2)),
            2 => (from + 3, Some(from - 1)),
            3 => (from, None),
            4 => (from, Some(from - 2)),
            5 => (from - 2, Some(from + 1)),
            6 => (from + 1, None),
            _ => (from - 1, None),
        };
        view.start_scroll(y);
        if let Some(b) = b {
            if a < b {
                handle.move_after(ids[a], ids[b]).unwrap();
            } else {
                handle.move_before(ids[a], ids[b]).unwrap();
            }
            let item = ids.remove(a);
            let height = sizes.remove(a);
            ids.insert(b, item);
            sizes.insert(b, height);
        } else {
            if a == from {
                anchor = ids[from + 1];
                inside = 0.;
            }
            assert_eq!(handle.remove(ids[a]).unwrap(), ids.remove(a));
            sizes.remove(a);
        }
        view.flush();
        let top = ids.iter().position(|id| *id == anchor).unwrap();
        let mut pos = sum(&sizes[..top]);
        assert_eq!(view.offset(), pos + inside, "{NAME} mixed step {step}");
        assert_eq!(view.extent(), sum(&sizes));
        for i in top..ids.len() {
            if pos >= view.offset() + view.height() {
                break;
            }
            pressed.set(0);
            let frame = view.pick(i as isize, ids[i]);
            assert_eq!(pressed.get(), ids[i], "{NAME} mixed step {step}, index {i}");
            let height = f64::from(sizes[i]);
            assert_eq!(frame, (pos, height), "{NAME} mixed step {step}, index {i}");
            pos += height;
            total += 1;
        }
    }
    println!("{NAME} 32 variable-height edits, {total} frames, labels and actions matched");
    host.close();
}

fn first_page(preserve: bool) {
    let host = new_host();
    let picked = Rc::new(Cell::new(0u64));
    let selected = picked.clone();
    let feed = list([])
        .key(|id: &u64| *id)
        .row_height(HEIGHT)
        .render(move |&id| {
            let selected = selected.clone();
            row! { text(format!("Message {id}")), button("Pick").on_press(move || selected.set(id)) }
        })
        .min_height(HEIGHT * 4)
        .preserve_scroll_position(preserve);
    let handle = feed.handle();
    host.mount(feed);
    let view = Viewport::new(&host);
    view.flush();
    handle.prepend(2000..3000).unwrap();
    view.flush();
    assert_eq!(view.offset(), 0.);
    view.scroll(19.);
    handle.prepend(1900..2000).unwrap();
    view.flush();
    let (index, id) = if preserve { (100, 2000) } else { (0, 1900) };
    assert_eq!(view.offset(), 19. + index as f64 * f64::from(HEIGHT));
    view.pick(index, id);
    assert_eq!(picked.get(), id);
    handle.scroll_to_end();
    view.flush();
    let end = view.offset();
    handle.append([3000]).unwrap();
    view.flush();
    assert_eq!(view.offset(), end, "follow is opt-in");
    host.close();
}

#[cfg(target_os = "macos")]
mod appkit {
    use super::*;
    use objc2::{Message, rc::Retained};
    use objc2_app_kit::{
        NSButton, NSCollectionView, NSIndexPathNSCollectionViewAdditions, NSScrollView,
        NSStackView, NSTextField,
    };
    use rust_native::macos::{AppKit, perform_click};

    pub(super) fn new_host() -> Host<AppKit> {
        Host::new(|events| AppKit::new("RNKit · List updates", events))
    }

    pub(super) const NAME: &str = "AppKit";
    pub(super) struct Viewport {
        scroll: Retained<NSScrollView>,
        pub(super) rows: Retained<NSCollectionView>,
    }

    impl Viewport {
        pub(super) fn new(host: &Host<AppKit>) -> Self {
            let window = host.with_runtime(|ui| {
                ui.renderer().show();
                ui.renderer().window().retain()
            });
            let content = window.contentView().unwrap();
            content.layoutSubtreeIfNeeded();
            window.displayIfNeeded();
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
            Self { scroll, rows }
        }
        pub(super) fn off_window(&self, edit: impl FnOnce()) {
            let window = self.scroll.window().unwrap();
            let root = window.contentView().unwrap();
            window.setContentView(None);
            edit();
            window.setContentView(Some(&root));
            root.layoutSubtreeIfNeeded();
            window.displayIfNeeded();
            self.flush();
        }
        pub(super) fn flush(&self) {
            self.rows.layoutSubtreeIfNeeded()
        }
        pub(super) fn offset(&self) -> f64 {
            self.scroll.contentView().bounds().origin.y
        }
        pub(super) fn extent(&self) -> f64 {
            self.rows.frame().size.height
        }
        pub(super) fn height(&self) -> f64 {
            self.scroll.contentView().bounds().size.height
        }
        pub(super) fn start_scroll(&self, y: f64) {
            self.scroll.contentView().scrollToPoint(NSPoint::new(0., y));
            self.scroll
                .reflectScrolledClipView(&self.scroll.contentView());
        }
        pub(super) fn scroll(&self, y: f64) {
            self.start_scroll(y);
            self.flush();
        }
        pub(super) fn active(&self) -> usize {
            self.rows.visibleItems().count()
        }
        pub(super) fn pick(&self, index: isize, id: u64) -> (f64, f64) {
            let cell = self
                .rows
                .itemAtIndexPath(&NSIndexPath::indexPathForItem_inSection(index, 0))
                .unwrap();
            let views = cell.view().subviews();
            assert_eq!(views.count(), 1);
            let children = views
                .objectAtIndex(0)
                .downcast::<NSStackView>()
                .unwrap()
                .arrangedSubviews();
            let title = children.objectAtIndex(0).downcast::<NSTextField>().unwrap();
            assert_eq!(title.stringValue().to_string(), format!("Message {id}"));
            perform_click(&children.objectAtIndex(1).downcast::<NSButton>().unwrap());
            let frame = cell.view().frame();
            (frame.origin.y, frame.size.height)
        }
    }
}
#[cfg(target_os = "macos")]
use appkit::{NAME, Viewport, new_host};

#[cfg(target_os = "ios")]
mod uikit {
    use super::*;
    use objc2::rc::Retained;
    use objc2_ui_kit::{
        NSIndexPathUIKitAdditions, UICollectionView, UIControl, UILabel, UIStackView,
    };
    use rust_native::ios::UIKit;

    pub(super) fn new_host() -> Host<UIKit> {
        Host::new(UIKit::new)
    }
    pub(super) const NAME: &str = "UIKit";
    pub(super) struct Viewport {
        pub(super) rows: Retained<UICollectionView>,
    }
    impl Viewport {
        pub(super) fn new(host: &Host<UIKit>) -> Self {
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
            Self { rows }
        }
        pub(super) fn flush(&self) {
            self.rows.layoutIfNeeded()
        }
        pub(super) fn offset(&self) -> f64 {
            self.rows.contentOffset().y
        }
        pub(super) fn extent(&self) -> f64 {
            self.rows.contentSize().height
        }
        pub(super) fn height(&self) -> f64 {
            self.rows.bounds().size.height
        }
        pub(super) fn start_scroll(&self, y: f64) {
            self.rows.setContentOffset(NSPoint::new(0., y));
        }
        pub(super) fn scroll(&self, y: f64) {
            self.start_scroll(y);
            self.flush();
        }
        pub(super) fn active(&self) -> usize {
            self.rows.visibleCells().count()
        }
        pub(super) fn pick(&self, index: isize, id: u64) -> (f64, f64) {
            let cell = self
                .rows
                .cellForItemAtIndexPath(&NSIndexPath::indexPathForItem_inSection(index, 0))
                .unwrap();
            let views = cell.contentView().subviews();
            assert_eq!(views.count(), 1);
            let children = views
                .objectAtIndex(0)
                .downcast::<UIStackView>()
                .unwrap()
                .arrangedSubviews();
            let title = children.objectAtIndex(0).downcast::<UILabel>().unwrap();
            assert_eq!(title.text().unwrap().to_string(), format!("Message {id}"));
            super::super::activate(&children.objectAtIndex(1).downcast::<UIControl>().unwrap());
            let frame = cell.frame();
            (frame.origin.y, frame.size.height)
        }
    }
}
#[cfg(target_os = "ios")]
use uikit::{NAME, Viewport, new_host};

#[screen]
fn retained_screen() -> impl View {
    stack! { text("Child").fill() }.fill()
}

#[screen]
fn retained_tabs(handle: Rc<Cell<Option<TabsHandle<u8>>>>) -> impl View {
    let pages = tabs().tab(0, retained_screen()).tab(1, retained_screen());
    handle.set(Some(pages.handle()));
    pages.dimensions(264, 182)
}

fn page_constraints() {
    let host = new_host();
    let slot = Rc::new(Cell::new(None));
    host.mount(retained_tabs(slot.clone()));
    let menu = slot.get().unwrap();
    #[cfg(target_os = "macos")]
    let deck = host.with_runtime(|ui| {
        ui.renderer()
            .window()
            .contentView()
            .unwrap()
            .subviews()
            .objectAtIndex(0)
    });
    #[cfg(target_os = "ios")]
    let deck = host.with_runtime(|ui| ui.renderer().root().subviews().objectAtIndex(0));
    let page = deck.subviews().objectAtIndex(0);
    let before = (deck.constraints().count(), page.constraints().count());
    for _ in 0..32 {
        for key in [1, 0] {
            assert!(menu.try_select(key));
            host.with_runtime(|ui| ui.flush());
            assert_eq!(menu.selected(), key);
            assert_eq!(deck.subviews().count(), 1);
        }
    }
    assert!(std::ptr::eq(&*page, &*deck.subviews().objectAtIndex(0)));
    let after = (deck.constraints().count(), page.constraints().count());
    println!("{NAME} 32 tab round trips, (deck, page) constraints {before:?} -> {after:?}");
    assert_eq!(
        before, after,
        "layout constraints accumulated across tab changes"
    );
    host.close();
}
