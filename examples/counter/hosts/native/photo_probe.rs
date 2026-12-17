//! Shared graphical probe, opt in with RNKIT_PHOTOS=1 and photos.py.
use objc2_foundation::{NSDate, NSRunLoop};

pub fn check(press: impl Fn(usize), photo: impl Fn(isize) -> Option<usize>) {
    let wait = |i| {
        for _ in 0..300 {
            if let Some(value) = photo(i) {
                return value;
            }
            NSRunLoop::mainRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.02));
        }
        panic!("Image {i} did not load. Is photos.py running?")
    };
    press(0);
    assert_ne!(wait(0), wait(1));
    press(0);
    assert_eq!(wait(0), wait(1));
    press(1);
    press(2);
    wait(99_999);
    press(3);
    wait(3);
    assert_eq!(wait(0), wait(1));
    assert_ne!(wait(0), wait(2));
    println!("100000 photos passed: swap, sharing, mid, end, back");
}
