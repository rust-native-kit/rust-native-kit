//! Main-thread UIKit cell recycling with a stable shape and changing metadata.
//! See examples/counter/bench/README.md for the simulator command.
#[cfg(not(target_os = "ios"))]
fn main() {}

#[cfg(target_os = "ios")]
fn main() {
    use objc2::rc::autoreleasepool;
    for mode in ["plain", "styled", "alternating"] {
        autoreleasepool(|_| measure(mode));
    }
}

#[cfg(target_os = "ios")]
fn measure(mode: &'static str) {
    use objc2::rc::autoreleasepool;
    use objc2_foundation::{NSIndexPath, NSPoint};
    use objc2_ui_kit::{NSIndexPathUIKitAdditions, UICollectionView, UILabel, UIStackView};
    use rust_native::{Host, ios::UIKit, prelude::*};
    use std::{cell::Cell, rc::Rc, time::Instant};

    let host = Host::new(UIKit::new);
    let builds = Rc::new(Cell::new(0));
    let count = builds.clone();
    let feed = list(0..100_000u64)
        .key(|n| *n)
        .row_height(72)
        .render(move |&id| {
            count.set(count.get() + 1);
            let styled = mode == "styled" || (mode == "alternating" && id % 2 == 1);
            let title = text(format!("Row {id}"));
            let title = if styled {
                title
                    .font_size(18)
                    .bold()
                    .lines(2)
                    .test_id(format!("row-{id}"))
            } else {
                title
            };
            let card = row! { title, button("Open").on_press(||{}) }.gap(12);
            if styled {
                card.padding_edges(4, 2, 8, 2).border(1, Color::WHITE)
            } else {
                card
            }
        })
        .min_height(288);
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
    assert_eq!(rows.numberOfItemsInSection(0), 100_000);
    let mut timings = Vec::with_capacity(1000);
    for i in 1..=1100 {
        if i == 101 {
            builds.set(0);
        }
        let start = Instant::now();
        autoreleasepool(|_| {
            rows.setContentOffset(NSPoint::new(0., 72. * i as f64));
            rows.layoutIfNeeded();
        });
        if i > 100 {
            timings.push(start.elapsed().as_nanos() as u64);
        }
    }
    let cell = rows
        .cellForItemAtIndexPath(&NSIndexPath::indexPathForItem_inSection(1100, 0))
        .unwrap();
    let stack = cell
        .contentView()
        .subviews()
        .objectAtIndex(0)
        .downcast::<UIStackView>()
        .unwrap();
    let title = stack
        .arrangedSubviews()
        .objectAtIndex(0)
        .downcast::<UILabel>()
        .unwrap();
    assert_eq!(title.text().unwrap().to_string(), "Row 1100");
    assert!(
        (990..=1010).contains(&builds.get()),
        "{} builds",
        builds.get()
    );
    timings.sort_unstable();
    println!(
        "ROWS {mode} {} {} {}",
        builds.get(),
        timings[499],
        timings[949]
    );
    host.close();
}
