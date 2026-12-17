//! What the development tools see of a window. AppKit needs the main thread,
//! so this runs without the test harness. The window stays off the screen.
#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    use rnkit_components::{button, text};
    use rnkit_macos::AppKit;
    use rnkit_platform::screen;
    use rnkit_renderer::Color;
    use rnkit_runtime::Host;
    use rnkit_view::{SizeExt, SurfaceExt, col};

    let host = Host::new(|events| AppKit::new("Tools", events));
    host.mount(
        col! {
            text("Title"),
            button("Save").background(Color::rgb(40, 84, 220)).width(160).height(44),
        }
        .gap(12)
        .padding(20),
    );
    let window = host.with_runtime(|ui| ui.window().number());
    let seen = screen::find(window).expect("a window for the tools");
    assert_eq!(seen.size(), [400., 280.]);
    let frames: Vec<_> = (1..20).filter_map(|id| seen.frame(id)).collect();
    let save = frames
        .iter()
        .find(|frame| frame[2] == 160. && frame[3] == 44.)
        .unwrap_or_else(|| panic!("no button in {frames:?}"));
    // The column is in the middle, and the button is below the title.
    assert_eq!(save[0], 120.);
    assert!(save[1] > 130. && save[1] < 170., "{save:?}");

    let picture = std::rc::Rc::new(std::cell::RefCell::new(None));
    let taken = picture.clone();
    seen.picture(Box::new(move |image| *taken.borrow_mut() = image));
    let image = picture.borrow_mut().take().expect("a picture at once");
    assert_eq!(image.format, "jpeg");
    assert!(image.bytes.starts_with(&[0xff, 0xd8, 0xff]));
    if let Some(path) = std::env::var_os("RNKIT_PICTURE") {
        std::fs::write(path, &image.bytes).unwrap();
    }
    drop(seen);
    host.close();
    drop(host);
    assert!(screen::find(window).is_none());
    println!("the tools see the window");
}
