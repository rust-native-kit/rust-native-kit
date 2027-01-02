//! Native tooltips and per-user Studio preferences.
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

/// Ask for a folder. None when the person changes their mind.
#[cfg(target_os = "macos")]
pub(super) fn pick_folder() -> Option<std::path::PathBuf> {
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
