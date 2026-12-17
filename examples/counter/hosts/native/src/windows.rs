//! Synchronous Windows host ABI. The receiver copies the bytes before returning.
use rust_native::{Command, Connections, encode};

thread_local! {static WINDOWS:Connections=Connections::default();}

type Receive = extern "C" fn(*const u8, usize);

fn deliver(commands: &[Command], receiver: Receive) {
    let bytes = encode(commands);
    receiver(bytes.as_ptr(), bytes.len());
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::home()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_grid(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::calendar_grid()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_levels(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::levels()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_notes(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::notes()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_shares(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::shares()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_dialogs(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::dialogs()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_tints(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::tints()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_regions(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::regions()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_focus(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::focus()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_profile(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::profile()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_covers(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::covers()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_swatches(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::swatches()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_spacing(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::spacing()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_reading(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::reading()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_press(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::pressing()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_adjust(key: u64, id: u64, value: u16, receiver: Receive) {
    if let Some(ops) = WINDOWS.with(|w| w.adjust(key, id, value))
        && !ops.is_empty()
    {
        deliver(&ops, receiver);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_interaction(key: u64, id: u64, code: u8, receiver: Receive) {
    if let Some(change) = rust_native::PressChange::from_wire(code)
        && let Some(ops) = WINDOWS.with(|windows| windows.interaction(key, id, change))
        && !ops.is_empty()
    {
        deliver(&ops, receiver);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_scroll(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::scrolling()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_layers(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::layers()));
    deliver(&commands, receiver);
    key
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_open_fields(receiver: Receive) -> u64 {
    let (key, commands) = WINDOWS.with(|windows| windows.open(counter::fields()));
    deliver(&commands, receiver);
    key
}

/// # Safety
/// A non-null pointer refers to a pinned UTF-16 buffer of at least len units
/// until return. Null denotes an ongoing composition, never a committed edit.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_edit(
    key: u64,
    id: u64,
    text: *const u16,
    len: usize,
    receiver: Receive,
) -> u8 {
    let edit = if text.is_null() {
        rust_native::Edit::Composing
    } else {
        // SAFETY: The managed caller pins the string until this call returns.
        let text = unsafe { std::slice::from_raw_parts(text, len) };
        rust_native::Edit::Commit(String::from_utf16_lossy(text))
    };
    if let Some(ops) = WINDOWS.with(|windows| windows.edit(key, id, edit)) {
        deliver(&ops, receiver);
        1
    } else {
        0
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_scrolled(key: u64, id: u64, offset: u32, max: u32, receiver: Receive) {
    if let Some(ops) = WINDOWS.with(|windows| windows.scrolled(key, id, offset, max)) {
        deliver(&ops, receiver);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_press(key: u64, id: u64, receiver: Receive) -> u8 {
    let commands = WINDOWS.with(|windows| windows.press(key, id));
    if let Some(commands) = commands {
        deliver(&commands, receiver);
        1
    } else {
        0
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn counter_close(key: u64) {
    WINDOWS.with(|windows| windows.close(key));
}

/// The same screens on WinUI controls that Rust creates itself. The host
/// passes a panel of its window and nothing else: no commands cross to it,
/// and no presses come back.
mod native {
    use rnkit_windows_sdk::{
        Microsoft::UI::Xaml::Controls::Panel,
        windows_core::{IInspectable, Interface},
    };
    use rust_native::windows;
    use std::ffi::c_void;

    /// Shows a screen below `root`: the counters, or with `screen` 1 the
    /// switch. Returns the key of the window, or zero when Windows refused.
    ///
    /// # Safety
    /// `root` is null or a WinRT object that stays alive during the call,
    /// and the call is made on the thread of its window.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn counter_open_native(root: *mut c_void, screen: i32) -> u64 {
        // SAFETY: The caller passed null or a live object.
        let Some(root) = (unsafe { IInspectable::from_raw_borrowed(&root) }) else {
            return 0;
        };
        let opened = root
            .cast::<Panel>()
            .and_then(|root| windows::open(&root, || crate::screens::build(screen)));
        opened.unwrap_or_else(|error| {
            eprintln!("the controls were not created: {error}");
            0
        })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_close_native(key: u64) {
        windows::close(key);
    }
}
