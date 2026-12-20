//! Test-only sampler. Inspect this application's own window on a worker so
//! that a busy UI thread cannot suppress observations of intermediate frames.
use objc2::{AnyThread, MainThreadMarker, rc::autoreleasepool};
use objc2_app_kit::{NSApplication, NSBitmapImageRep};
#[allow(deprecated)]
use objc2_core_graphics::{
    CGImage, CGRectNull, CGWindowImageOption, CGWindowListCreateImage, CGWindowListOption,
};
use std::{
    fs::File,
    io::Write,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

fn now() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos()
}

#[allow(deprecated)]
fn sample(window: u32) -> Option<(char, char)> {
    let image = CGWindowListCreateImage(
        // SAFETY: A constant Core Graphics rectangle. The capture is
        // restricted to the window number supplied by our own NSApplication.
        unsafe { CGRectNull },
        CGWindowListOption::OptionIncludingWindow,
        window,
        CGWindowImageOption::BoundsIgnoreFraming | CGWindowImageOption::NominalResolution,
    )?;
    let x = CGImage::width(Some(&image)) as isize / 2;
    let y = CGImage::height(Some(&image)) as isize / 2;
    if x < 140 || y < 60 {
        return None;
    }
    let rep = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &image);
    let color = |x| {
        let c = rep.colorAtX_y(x, y)?;
        let (r, g, b) = (c.redComponent(), c.greenComponent(), c.blueComponent());
        Some(if r.max(g).max(b) < 0.5 {
            '?'
        } else if r > g.max(b) + 0.3 {
            'R'
        } else if g > b.max(r) + 0.3 {
            'G'
        } else if b > g.max(r) + 0.3 {
            'B'
        } else {
            '?'
        })
    };
    Some((color(x - 130)?, color(x + 130)?))
}

pub fn start() {
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    // A background preview can have no main window. Restrict the probe
    // to the sole visible document window in this test process.
    let windows = app.windows();
    let mut visible = (0..windows.count())
        .map(|i| windows.objectAtIndex(i))
        .filter(|w| w.isVisible() && w.frame().size.width >= 360. && w.windowNumber() > 0);
    let window = visible
        .next()
        .expect("no visible test window")
        .windowNumber();
    assert!(visible.next().is_none(), "multiple possible test windows");
    let mut file = File::create(concat!(env!("CARGO_MANIFEST_DIR"), "/target/frames.tsv")).unwrap();
    thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(180);
        while Instant::now() < deadline {
            let before = now();
            let (left, right) = autoreleasepool(|_| sample(window as u32)).unwrap_or(('-', '-'));
            let record = format!("{before}\t{}\t{left}{right}\n", now());
            if file.write_all(record.as_bytes()).is_err() {
                break;
            }
            thread::sleep(Duration::from_millis(4));
        }
    });
}
