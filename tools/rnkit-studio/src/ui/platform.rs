//! Native tooltips, the window itself and per-user Studio preferences.
use super::{Button, NativeExt, TextField, keymap::Profile};
#[cfg(target_os = "macos")]
use objc2_foundation::{NSString, NSUserDefaults};
#[cfg(windows)]
use rust_native::windows::sdk::{
    Microsoft::UI::Xaml::{Controls::ToolTipService, FrameworkElement},
    Windows::Foundation::PropertyValue,
    windows_core::{HSTRING, Result},
};

#[cfg(windows)]
fn set_tip(b: &FrameworkElement, s: &str) -> Result<()> {
    ToolTipService::SetToolTip(b, &PropertyValue::CreateString(&HSTRING::from(s))?)
}

pub(super) fn tip(button: Button, text: impl Into<String>) -> Button {
    let text = text.into();
    #[cfg(target_os = "macos")]
    return button.with_native(move |b: &objc2_app_kit::NSButton| {
        b.setToolTip(Some(&NSString::from_str(&text)));
    });
    #[cfg(windows)]
    return button.with_native(move |b: &FrameworkElement| set_tip(b, &text));
}

pub(super) fn field_tip(field: TextField, text: &'static str) -> TextField {
    #[cfg(target_os = "macos")]
    return field.with_native(move |f: &objc2_app_kit::NSTextField| {
        f.setToolTip(Some(&NSString::from_str(text)));
    });
    #[cfg(windows)]
    return field.with_native(move |f: &FrameworkElement| set_tip(f, text));
}

pub(super) fn bind_tip(
    button: Button,
    read: impl Fn() -> Profile + 'static,
    text: impl Fn(Profile) -> Option<String> + 'static,
) -> Button {
    #[cfg(target_os = "macos")]
    return button.bind_native(read, move |b: &objc2_app_kit::NSButton, p| {
        if let Some(tip) = text(*p) {
            b.setToolTip(Some(&NSString::from_str(&tip)));
        }
    });
    #[cfg(windows)]
    return button.bind_native(read, move |b: &FrameworkElement, p| {
        if let Some(tip) = text(*p) {
            set_tip(b, &tip)?;
        }
        Ok(())
    });
}

/// Make room for the editor, around the middle of the window as it is now.
pub(super) fn grow_window((width, height): (u16, u16)) {
    #[cfg(target_os = "macos")]
    if let Some(main) = objc2_foundation::MainThreadMarker::new()
        && let app = objc2_app_kit::NSApplication::sharedApplication(main)
        // There is no main window while another app is in front.
        && let Some(window) = app.mainWindow().or_else(|| app.windows().firstObject())
    {
        let old = window.frame();
        let mut new = window.frameRectForContentRect(objc2_foundation::NSRect::new(
            old.origin,
            objc2_foundation::NSSize::new(f64::from(width), f64::from(height)),
        ));
        if let Some(screen) = window.screen() {
            let room = screen.visibleFrame();
            new.size.width = new.size.width.min(room.size.width);
            new.size.height = new.size.height.min(room.size.height);
            let middle = |at: f64, was: f64, size: f64, low: f64, all: f64| {
                (at + (was - size) / 2.).clamp(low, (low + all - size).max(low))
            };
            new.origin.x = middle(
                old.origin.x,
                old.size.width,
                new.size.width,
                room.origin.x,
                room.size.width,
            );
            new.origin.y = middle(
                old.origin.y,
                old.size.height,
                new.size.height,
                room.origin.y,
                room.size.height,
            );
        }
        window.setFrame_display(new, true);
    }
    #[cfg(windows)]
    if let Err(error) =
        ANCHOR.with_borrow(|at| at.as_ref().map_or(Ok(()), |at| grow(at, width, height)))
    {
        eprintln!("Cannot resize the window ({error})");
    }
}

#[cfg(windows)]
thread_local! {
    /// A view of the first window. It tells which window the person looks at.
    static ANCHOR: std::cell::RefCell<Option<FrameworkElement>> = const { std::cell::RefCell::new(None) };
}

#[cfg(windows)]
fn grow(at: &FrameworkElement, width: u16, height: u16) -> Result<()> {
    use rnkit_windows_sdk::Microsoft::UI::Windowing::{
        AppWindow, DisplayArea, DisplayAreaFallback,
    };
    use rust_native::windows::sdk::Windows::Graphics::{PointInt32, SizeInt32};
    let root = at.XamlRoot()?;
    let scale = root.RasterizationScale()?;
    let id = root.ContentIslandEnvironment()?.AppWindowId()?;
    let window = AppWindow::GetFromWindowId(id)?;
    let (outer, inner) = (window.Size()?, window.ClientSize()?);
    let room = DisplayArea::GetFromWindowId(id, DisplayAreaFallback::Nearest)?.WorkArea()?;
    let pixels = |units: u16| (f64::from(units) * scale).round() as i32;
    let frame = (outer.Width - inner.Width, outer.Height - inner.Height);
    let size = SizeInt32 {
        Width: pixels(width).min(room.Width - frame.0),
        Height: pixels(height).min(room.Height - frame.1),
    };
    let old = window.Position()?;
    window.ResizeClient(size)?;
    let new = window.Size()?;
    let middle = |at: i32, was: i32, size: i32, low: i32, all: i32| {
        (at + (was - size) / 2).clamp(low, (low + all - size).max(low))
    };
    window.Move(PointInt32 {
        X: middle(old.X, outer.Width, new.Width, room.X, room.Width),
        Y: middle(old.Y, outer.Height, new.Height, room.Y, room.Height),
    })
}

/// A button that asks for a folder. Nothing happens when the person changes
/// their mind.
pub(super) fn folder_button(button: Button, done: impl Fn(std::path::PathBuf) + 'static) -> Button {
    #[cfg(target_os = "macos")]
    return button.on_press(move || {
        if let Some(dir) = pick_folder() {
            done(dir);
        }
    });
    #[cfg(windows)]
    {
        let done = std::rc::Rc::new(done);
        button
            .with_native(|b: &FrameworkElement| {
                ANCHOR.set(Some(b.clone()));
                Ok(())
            })
            .on_press(move || {
                let done = done.clone();
                let picked = ANCHOR.with_borrow(|at| at.as_ref().map(pick_folder));
                rust_native::prelude::task(async move {
                    let path = match picked {
                        Some(Ok(wait)) => wait.await.and_then(|found| found.Path()),
                        Some(Err(error)) => Err(error),
                        None => return,
                    };
                    // No folder comes back as a null object.
                    if let Ok(path) = path {
                        done(std::path::PathBuf::from(path.to_os_string()));
                    }
                });
            })
    }
}

#[cfg(windows)]
fn pick_folder(
    at: &FrameworkElement,
) -> Result<
    windows_future::IAsyncOperation<
        rnkit_windows_sdk::Microsoft::Windows::Storage::Pickers::PickFolderResult,
    >,
> {
    use rnkit_windows_sdk::Microsoft::Windows::Storage::Pickers::FolderPicker;
    let id = at.XamlRoot()?.ContentIslandEnvironment()?.AppWindowId()?;
    FolderPicker::CreateInstance(id)?.PickSingleFolderAsync()
}

#[cfg(target_os = "macos")]
fn pick_folder() -> Option<std::path::PathBuf> {
    use objc2_app_kit::{NSModalResponseOK, NSOpenPanel};
    let panel = NSOpenPanel::openPanel(objc2_foundation::MainThreadMarker::new()?);
    panel.setCanChooseDirectories(true);
    panel.setCanChooseFiles(false);
    panel.setMessage(Some(&NSString::from_str("Choose the folder of a game")));
    if panel.runModal() != NSModalResponseOK {
        return None;
    }
    panel.URL()?.path().map(|path| path.to_string().into())
}

#[cfg(windows)]
fn preference(key: &str) -> Option<std::path::PathBuf> {
    let root = std::env::var_os("LOCALAPPDATA")?;
    Some(
        std::path::PathBuf::from(root)
            .join("rnkit")
            .join("studio")
            .join(key),
    )
}

pub(super) fn read(key: &str) -> u16 {
    #[cfg(target_os = "macos")]
    return NSUserDefaults::standardUserDefaults()
        .integerForKey(&NSString::from_str(key))
        .clamp(0, u16::MAX as isize) as u16;
    #[cfg(windows)]
    return preference(key)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or_default();
}

pub(super) fn write(key: &str, value: u16) {
    #[cfg(target_os = "macos")]
    NSUserDefaults::standardUserDefaults()
        .setInteger_forKey(value as isize, &NSString::from_str(key));
    #[cfg(windows)]
    if let Some(path) = preference(key)
        && let Some(parent) = path.parent()
        && let Err(err) =
            std::fs::create_dir_all(parent).and_then(|()| std::fs::write(&path, value.to_string()))
    {
        eprintln!("Unable to save Studio preference {key} ({err})");
    }
}
