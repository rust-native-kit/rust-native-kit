//! Bridge a Rust window request to a host-owned WinUI Window. A numeric
//! ticket crosses managed code, never a Rust object or an application pointer.
use crate::host::open_configured;
use rnkit_layout::WindowOptions;
use rnkit_platform::Registry;
use rnkit_runtime::{WindowError, WindowLease, WindowRequest};
use rnkit_view::{Node, View};
use rnkit_windows_sdk::Microsoft::UI::Xaml::Controls::Panel;
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use windows_core::{Error, Result};

/// The host creates and mounts the window synchronously, returning its key.
/// A title is optional borrowed UTF-8. Zero dimensions request the defaults.
pub type CreateWindow = extern "C" fn(u64, *const u8, usize, u16, u16) -> u64;
/// Request activation (0) or close (1) of an existing host window.
pub type WindowAction = extern "C" fn(u64, u8) -> u8;

thread_local! {
    static PENDING: Registry<Node> = Registry::default();
    static OPEN: RefCell<HashMap<u64, WindowLease>> = RefCell::default();
}

pub(super) fn closed(key: u64) {
    OPEN.with_borrow_mut(|windows| windows.remove(&key));
}

/// Like [`crate::open`], with support for additional windows. A host uses
/// ticket zero for its initial window and consumes other tickets exactly once.
/// Both callbacks run on the same dispatcher and must remain valid until all
/// windows close. Notify [`crate::close`] on every native close.
pub fn mount_window<V: View>(
    root: &Panel,
    ticket: u64,
    create: CreateWindow,
    action: WindowAction,
    home: impl FnOnce() -> V,
) -> Result<u64> {
    mount_window_with_options(
        root,
        ticket,
        move |id, title, options| {
            if options.has_resize_limits() {
                return Err(WindowError::Unsupported);
            }
            let (ptr, length) = title.map_or((std::ptr::null(), 0), |s| (s.as_ptr(), s.len()));
            let (width, height) = options.size.unwrap_or_default();
            Ok(create(id, ptr, length, width, height))
        },
        action,
        home,
    )
}

/// Like [`mount_window`], passing the full size and resize policy of each
/// child to the host. The callback must consume the ticket by mounting the
/// child synchronously, or return an error. The title lives only for this call.
pub fn mount_window_with_options<V: View>(
    root: &Panel,
    ticket: u64,
    create: impl Fn(u64, Option<&str>, WindowOptions) -> std::result::Result<u64, WindowError> + 'static,
    action: WindowAction,
    home: impl FnOnce() -> V,
) -> Result<u64> {
    let content = if ticket == 0 {
        home().into_node()
    } else {
        PENDING
            .with(|all| all.remove(ticket))
            .and_then(Rc::into_inner)
            .ok_or_else(|| Error::from_hresult(windows_core::HRESULT(0x80070057u32 as i32)))?
    };
    let key = open_configured(
        root,
        move || content,
        move |ui| {
            ui.set_window_opener(move |request: WindowRequest| {
                let options = request.options();
                let id = PENDING.with(|all| all.insert(request.content));
                let result = create(id, request.title.as_deref(), options);
                // Always release a ticket declined before the native mount.
                let pending = PENDING.with(|all| all.remove(id)).is_some();
                let key = result?;
                if pending {
                    return Err(WindowError::Denied);
                }
                OPEN.with_borrow(|windows| windows.get(&key).map(WindowLease::handle))
                    .ok_or(WindowError::Denied)
            });
        },
    )?;
    if ticket != 0 {
        let lease = WindowLease::new(move || action(key, 0) != 0, move || action(key, 1) != 0);
        OPEN.with_borrow_mut(|windows| windows.insert(key, lease));
    }
    Ok(key)
}
