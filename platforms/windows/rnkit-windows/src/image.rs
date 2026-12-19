//! WinUI keeps its ImageSource objects on the dispatcher thread.
use rnkit_image::{Frame, ImageFit, Lease, Pool, Source, freshness};
use rnkit_windows_sdk::{
    Microsoft::UI::Xaml::{
        Automation::AutomationProperties,
        Controls::{BitmapIcon, Panel},
        FrameworkElement,
        Media::Brush,
    },
    Windows::Foundation::Uri,
};
use std::{cell::Cell, ffi::c_void, ptr};
use windows_core::{HSTRING, IInspectable, Interface, Result};

type Create = extern "C" fn(u16, u16, u8, *const u8, usize) -> *mut c_void;
type Start = extern "C" fn(u64, *const u8, usize, u32, u32, u8);
type Cancel = extern "C" fn(u64);
type Show = extern "C" fn(*mut c_void, *mut c_void);
type Scale = extern "C" fn() -> f64;
#[derive(Clone, Copy)]
struct Driver {
    create: Create,
    start: Start,
    cancel: Cancel,
    show: Show,
    scale: Scale,
}
thread_local! {
    static DRIVER:Cell<Option<Driver>>=const{Cell::new(None)};
    static POOL:Pool<IInspectable>=Pool::default();
}

/// Manage the shared decoded thumbnail cache on the current UI thread.
pub fn image_cache() -> rnkit_image::ImageCache {
    POOL.with(Pool::cache)
}

/// # Safety
/// The application must keep these dispatcher delegates alive. The factory
/// transfers an owned IInspectable reference or returns null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rnkit_win_image_install(
    create: Create,
    start: Start,
    cancel: Cancel,
    show: Show,
    scale: Scale,
) {
    DRIVER.with(|d| {
        d.set(Some(Driver {
            create,
            start,
            cancel,
            show,
            scale,
        }))
    });
}
/// # Safety
/// The WinUI adapter transfers an owned ImageSource on its UI thread, or
/// null on error. The UTF-8 header must be readable until this call returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rnkit_win_image_loaded(
    job: u64,
    raw: *mut c_void,
    bytes: usize,
    cc: *const u8,
    len: usize,
    age: u64,
) {
    let ttl = if cc.is_null() {
        0
    } else {
        // SAFETY: The delegate pins the header until return.
        let header = unsafe { std::slice::from_raw_parts(cc, len) };
        freshness(std::str::from_utf8(header).unwrap_or_default(), age)
    };
    // SAFETY: The caller transfers one reference when non-null.
    let value = (!raw.is_null()).then(|| unsafe { IInspectable::from_raw(raw) });
    POOL.with(|pool| pool.finish(job, value, bytes, ttl));
}
pub struct Binding {
    frame: Frame,
    driver: Driver,
    lease: Option<Lease>,
    /// WinUI's own icon takes only the shape of a picture.
    icon: Option<BitmapIcon>,
}
impl Binding {
    pub fn create(frame: &Frame) -> Result<(Self, FrameworkElement)> {
        let driver = DRIVER
            .with(Cell::get)
            .expect("install RnkitImage on this dispatcher");
        if frame.tint {
            let icon = BitmapIcon::new()?;
            icon.SetShowAsMonochrome(true)?;
            let element = icon.cast::<FrameworkElement>()?;
            element.SetWidth(frame.width.into())?;
            element.SetHeight(frame.height.into())?;
            if !frame.alt.is_empty() {
                AutomationProperties::SetName(&element, &HSTRING::from(&frame.alt))?;
            }
            let binding = Self {
                frame: frame.clone(),
                driver,
                lease: None,
                icon: Some(icon),
            };
            return Ok((binding, element));
        }
        let raw = (driver.create)(
            frame.width,
            frame.height,
            (frame.fit == ImageFit::Cover).into(),
            frame.alt.as_ptr(),
            frame.alt.len(),
        );
        if raw.is_null() {
            return Err(windows_core::Error::from_hresult(windows_core::HRESULT(
                0x80004005u32 as i32,
            )));
        }
        // SAFETY: The installed factory transferred a reference.
        let element = unsafe { IInspectable::from_raw(raw) }.cast::<FrameworkElement>()?;
        Ok((
            Self {
                frame: frame.clone(),
                driver,
                lease: None,
                icon: None,
            },
            element,
        ))
    }
    /// The color of an icon. A picture keeps its own.
    pub fn tint(&self, brush: &Brush) -> Result<()> {
        match &self.icon {
            Some(icon) => icon.SetForeground(brush),
            None => Ok(()),
        }
    }
    pub fn set(&mut self, element: &FrameworkElement, root: &Panel, source: &Source) {
        self.lease.take();
        if let Some(icon) = &self.icon {
            let uri = self.frame.request(source, 1.).and_then(|request| {
                // WinUI loads the shape of an icon by itself and does not tell.
                rnkit_image::status::settle(request.watch, true);
                // A bundled picture lies next to the program.
                let url = if request.url.starts_with("rnkit-images/") {
                    let folder = std::env::current_exe().ok()?.parent()?.join(&request.url);
                    format!("file:///{}", folder.display()).replace('\\', "/")
                } else {
                    request.url
                };
                Uri::CreateUri(&HSTRING::from(url)).ok()
            });
            let _ = icon.SetUriSource(uri.as_ref());
            return;
        }
        let driver = self.driver;
        (driver.show)(element.as_raw(), ptr::null_mut());
        // A process can have windows on different monitors. Prefer the
        // owning XamlRoot to the bridge fallback during initial attachment.
        let scale = root
            .XamlRoot()
            .and_then(|xaml| xaml.RasterizationScale())
            .unwrap_or_else(|_| (driver.scale)());
        let Some(key) = self.frame.request(source, scale) else {
            return;
        };
        let view = element.clone();
        self.lease = Some(POOL.with(|pool| {
            pool.load(
                key,
                |job, r| {
                    (driver.start)(
                        job,
                        r.url.as_ptr(),
                        r.url.len(),
                        r.width,
                        r.height,
                        (r.fit == ImageFit::Cover).into(),
                    )
                },
                move |job| (driver.cancel)(job),
                move |value| {
                    if let Some(v) = value {
                        (driver.show)(view.as_raw(), v.as_raw())
                    }
                },
            )
        }));
    }
}
