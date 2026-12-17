//! Inject the WinUI factory once on the dispatcher thread. Managed code
//! constructs a repeater. The element and its callback live in one entry.
use rnkit_windows_sdk::Microsoft::UI::Xaml::FrameworkElement;
use std::{cell::Cell, ffi::c_void};
use windows_core::{IInspectable, Interface, Result};

type Create = extern "C" fn(u64, u16, u16) -> *mut c_void;
type Notify = extern "C" fn(*mut c_void, i32, i32, i64, i32, u8);
thread_local! {static FACTORY:Cell<Option<(Create,Notify)>>=const{Cell::new(None)};}

/// # Safety
/// Both callbacks must remain valid on this thread for the host lifetime.
/// The factory must return a new IInspectable reference or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rnkit_win_list_install(create: Create, notify: Notify) {
    FACTORY.with(|slot| slot.set(Some((create, notify))));
}

pub fn create(source: &rnkit_list::Source) -> Result<(rnkit_list::Mount, FrameworkElement)> {
    let (factory, notify) = FACTORY
        .with(Cell::get)
        .expect("install the WinUI list adapter first");
    let mut mount = source.mount();
    let ptr = factory(mount.token(), source.width, source.viewport_height);
    if ptr.is_null() {
        return Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            0x80004005u32 as i32,
        )));
    }
    // SAFETY: The installed factory transfers one IInspectable reference.
    let view = unsafe { IInspectable::from_raw(ptr) };
    let element = view.cast::<FrameworkElement>()?;
    mount.listen(move |change| {
        let (kind, index, offset, delta, flag) = rnkit_list_bridge::encode(change);
        notify(view.as_raw(), kind, index, offset, delta, flag.into());
    });
    Ok((mount, element))
}

/// # Safety
/// The caller lends a live WinUI Grid on its dispatcher thread until return.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rnkit_win_list_bind(token: u64, index: i32, ptr: *mut c_void) -> u64 {
    use rnkit_windows_sdk::Microsoft::UI::Xaml::Controls::Panel;
    // SAFETY: The managed adapter retains the panel through this call.
    let Some(view) = (unsafe { IInspectable::from_raw_borrowed(&ptr) }) else {
        return 0;
    };
    let Ok(root) = view.cast::<Panel>() else {
        return 0;
    };
    rnkit_list::bind_row(token, index as usize, |row| {
        let key = crate::open(&root, || row).ok()?;
        Some(Box::new(move || crate::close(key)))
    })
}
