//! What belongs to the window or the shell of Windows: picking files, photos,
//! sharing and notifications. They need no package identity.
use super::{Once, answer, later};
use rnkit_platform::{
    device::Response,
    files::{Source, collect},
};
use rnkit_windows_sdk::Microsoft::{
    UI::{WindowId, Xaml::FrameworkElement},
    Windows::{
        AppNotifications::{AppNotification, AppNotificationManager, AppNotificationSetting},
        Media::Capture::{CameraCaptureUI, CameraCaptureUIMode},
        Storage::Pickers::{FileOpenPicker, PickerLocationId},
    },
};
use std::{path::PathBuf, sync::Mutex};
use windows::{
    ApplicationModel::DataTransfer::{DataRequestedEventArgs, DataTransferManager},
    Foundation::{TypedEventHandler, Uri},
    Win32::{Foundation::HWND, UI::Shell::IDataTransferManagerInterop},
};
use windows_core::{HSTRING, Result};

fn window(root: Option<&FrameworkElement>) -> Result<WindowId> {
    root.ok_or_else(windows_core::Error::empty)?
        .XamlRoot()?
        .ContentIslandEnvironment()?
        .AppWindowId()
}

/// The endings that the dialog of Windows knows for a kind of file.
fn endings(types: &[String]) -> Vec<String> {
    let mut all = Vec::new();
    for name in types {
        let known: &[&str] = match name.as_str() {
            "image/*" => &["png", "jpg", "jpeg", "gif", "webp", "bmp", "heic", "svg"],
            "audio/*" => &["mp3", "m4a", "aac", "wav", "flac", "ogg", "wma"],
            "video/*" => &["mp4", "mov", "m4v", "webm", "avi", "mkv", "wmv"],
            "text/*" => &["txt", "md", "csv", "html", "json", "xml"],
            "text/plain" => &["txt"],
            "image/jpeg" => &["jpg", "jpeg"],
            "audio/mpeg" => &["mp3"],
            "video/quicktime" => &["mov"],
            other => &[other.rsplit('/').next().unwrap_or(other)],
        };
        for ending in known {
            let ending = ending.trim_start_matches('.');
            let plain = !ending.is_empty() && ending.bytes().all(|b| b.is_ascii_alphanumeric());
            let ending = format!(".{ending}");
            if plain && !all.contains(&ending) {
                all.push(ending);
            }
        }
    }
    // The dialog refuses to open without an entry.
    if all.is_empty() {
        all.push("*".into());
    }
    all
}

pub(super) fn pick_file(
    root: Option<&FrameworkElement>,
    types: &[String],
    copy: bool,
    reply: &Once,
) -> Result<()> {
    let picker = FileOpenPicker::CreateInstance(window(root)?)?;
    picker.SetSuggestedStartLocation(PickerLocationId::DocumentsLibrary)?;
    let filter = picker.FileTypeFilter()?;
    for ending in endings(types) {
        filter.Append(&HSTRING::from(ending))?;
    }
    let done = Mutex::new(Some(later(reply.clone())));
    picker.PickSingleFileAsync()?.when(move |picked| {
        let Some(done) = done.lock().ok().and_then(|mut d| d.take()) else {
            return;
        };
        // Without an error there is also no file after Cancel.
        let Some(path) = picked
            .and_then(|file| file.Path())
            .ok()
            .filter(|p| !p.is_empty())
        else {
            return done(Response::Nothing);
        };
        let path = PathBuf::from(path.to_os_string());
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        // This is not the thread of the screen, but one that Windows waits for.
        std::thread::spawn(move || {
            let folder = copy.then(|| std::env::temp_dir().join("rnkit-files"));
            done(collect(name, Source::Path(path), folder.as_deref()));
        });
    })
}

pub(super) fn take_photo(root: Option<&FrameworkElement>, reply: &Once) -> Result<()> {
    let camera = CameraCaptureUI::CreateInstance(window(root)?)?;
    let done = Mutex::new(Some(later(reply.clone())));
    camera
        .CaptureFileAsync(CameraCaptureUIMode::Photo)?
        .when(move |taken| {
            let Some(done) = done.lock().ok().and_then(|mut d| d.take()) else {
                return;
            };
            let Some(path) = taken
                .and_then(|file| file.Path())
                .ok()
                .filter(|p| !p.is_empty())
            else {
                return done(Response::Nothing);
            };
            let path = PathBuf::from(path.to_os_string());
            std::thread::spawn(move || done(collect("photo.jpg".into(), Source::Copy(path), None)));
        })
}

/// The share sheet of Windows. A web address is shared as a link.
pub(super) fn share(
    root: Option<&FrameworkElement>,
    title: &str,
    text: String,
    reply: &Once,
) -> Result<()> {
    let hwnd = HWND(window(root)?.Value as usize as *mut _);
    let sheet = windows_core::factory::<DataTransferManager, IDataTransferManagerInterop>()?;
    // SAFETY: The window belongs to this thread and is open.
    let manager: DataTransferManager = unsafe { sheet.GetForWindow(hwnd)? };
    let title = HSTRING::from(title);
    let token = std::sync::Arc::new(Mutex::new(None));
    let own = token.clone();
    let shown = manager.DataRequested(&TypedEventHandler::new(
        move |manager: windows_core::Ref<DataTransferManager>,
              args: windows_core::Ref<DataRequestedEventArgs>| {
            if let Some(args) = args.as_ref() {
                let data = args.Request()?.Data()?;
                data.Properties()?.SetTitle(&title)?;
                let link = text.starts_with("http://") || text.starts_with("https://");
                match Uri::CreateUri(&HSTRING::from(text.as_str())) {
                    Ok(address) if link => data.SetWebLink(&address)?,
                    _ => data.SetText(&HSTRING::from(text.as_str()))?,
                }
            }
            // The next share brings its own text.
            let _ = (&manager, own.lock().ok().and_then(|mut token| token.take()));
            Ok(())
        },
    ))?;
    if let Ok(mut token) = token.lock() {
        *token = Some(shown);
    }
    // SAFETY: As above.
    unsafe { sheet.ShowShareUIForWindow(hwnd)? };
    answer(reply, Response::Done);
    Ok(())
}

fn notices() -> Result<AppNotificationManager> {
    thread_local! { static READY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) } }
    let manager = AppNotificationManager::Default()?;
    if !READY.get() {
        manager.Register()?;
        READY.set(true);
    }
    Ok(manager)
}

/// Whether Windows shows the notifications of this app. It has no question for
/// the person; the settings of Windows decide.
pub(super) fn notices_allowed() -> Result<bool> {
    Ok(notices()?.Setting()? == AppNotificationSetting::Enabled)
}

fn escape(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .fold(String::new(), |mut all, c| {
            match c {
                '&' => all.push_str("&amp;"),
                '<' => all.push_str("&lt;"),
                '>' => all.push_str("&gt;"),
                '"' => all.push_str("&quot;"),
                c => all.push(c),
            }
            all
        })
}
fn payload(title: &str, body: &str, link: Option<&str>) -> String {
    let open = link.map_or_else(String::new, |link| {
        format!(" activationType=\"protocol\" launch=\"{}\"", escape(link))
    });
    format!(
        "<toast{open}><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual></toast>",
        escape(title),
        escape(body)
    )
}
/// A tag holds 64 characters at most.
fn tag(id: &str) -> HSTRING {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hash = DefaultHasher::new();
    id.hash(&mut hash);
    HSTRING::from(format!("{:016x}", hash.finish()))
}

pub(super) fn notify(
    id: Option<&str>,
    title: &str,
    body: &str,
    link: Option<&str>,
    reply: &Once,
) -> Result<()> {
    if !notices_allowed()? {
        answer(reply, Response::Denied);
        return Ok(());
    }
    let notice = AppNotification::CreateInstance(&HSTRING::from(payload(title, body, link)))?;
    if let Some(id) = id {
        // The same name takes the place of the one before.
        notice.SetTag(&tag(id))?;
    }
    notices()?.Show(&notice)?;
    answer(reply, Response::Done);
    Ok(())
}

pub(super) fn cancel_notice(id: &str) -> Result<()> {
    notices()?.RemoveByTagAsync(&tag(id))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_of_file_becomes_the_endings_of_windows() {
        let of = |types: &[&str]| endings(&types.iter().map(|t| t.to_string()).collect::<Vec<_>>());
        assert_eq!(of(&[]), ["*"]);
        assert_eq!(of(&["pdf", ".docx", "pdf"]), [".pdf", ".docx"]);
        assert_eq!(of(&["image/png", "image/jpeg"]), [".png", ".jpg", ".jpeg"]);
        assert!(of(&["image/*"]).contains(&".webp".to_owned()));
        // A name that would end the list of the dialog.
        assert_eq!(of(&["a;b"]), ["*"]);
    }
    #[test]
    fn words_cannot_end_the_notification() {
        let text = payload("<b>", "a & \"b\"", Some("app://x?a=1&b=2"));
        assert!(text.contains("<text>&lt;b&gt;</text><text>a &amp; &quot;b&quot;</text>"));
        assert!(text.contains("launch=\"app://x?a=1&amp;b=2\""));
    }
}
