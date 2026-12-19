//! UI-thread owner for an ImageIO thumbnail. Swift copies the URL at start.
use rnkit_image::{Frame, ImageFit, Lease, Pool, Source, freshness};
use std::{ffi::c_void, ptr};

type Done = extern "C" fn(u64, *mut c_void, usize, *const u8, usize, u64);
unsafe extern "C" {
    fn rnkit_image_new(
        w: u16,
        h: u16,
        cover: bool,
        tint: bool,
        alt: *const u8,
        len: usize,
    ) -> *mut c_void;
    fn rnkit_image_tint(view: *mut c_void, argb: u32);
    #[cfg(target_os = "macos")]
    fn rnkit_image_resize(view: *mut c_void, w: u16, h: u16);
    fn rnkit_image_scale(view: *mut c_void) -> f64;
    fn rnkit_image_show(view: *mut c_void, image: *mut c_void);
    fn rnkit_image_start(
        job: u64,
        url: *const u8,
        len: usize,
        w: u32,
        h: u32,
        cover: bool,
        done: Done,
        pressure: extern "C" fn(),
    );
    fn rnkit_image_cancel(job: u64);
    fn rnkit_image_release(image: *mut c_void);
}
struct Thumbnail(*mut c_void);
impl Drop for Thumbnail {
    fn drop(&mut self) {
        // SAFETY: The completion transfers one owned CGImage.
        unsafe { rnkit_image_release(self.0) }
    }
}
thread_local! {static POOL:Pool<Thumbnail>=Pool::default();}

/// Manage the shared decoded thumbnail cache on the current UI thread.
pub fn image_cache() -> rnkit_image::ImageCache {
    POOL.with(Pool::cache)
}

// A single process-wide observer runs on the main queue. It captures no
// view, host or Rust state, including after the last screen closes.
extern "C" fn memory_pressure() {
    image_cache().clear();
}

extern "C" fn completed(
    job: u64,
    image: *mut c_void,
    bytes: usize,
    cc: *const u8,
    len: usize,
    age: u64,
) {
    let ttl = if cc.is_null() {
        0
    } else {
        // SAFETY: Swift lends this UTF-8 header only for this callback.
        let slice = unsafe { std::slice::from_raw_parts(cc, len) };
        freshness(std::str::from_utf8(slice).unwrap_or_default(), age)
    };
    let asset = (!image.is_null()).then(|| Thumbnail(image));
    POOL.with(|pool| pool.finish(job, asset, bytes, ttl));
}

pub struct Binding {
    frame: Frame,
    view: *mut c_void,
    lease: Option<Lease>,
    #[cfg(target_os = "macos")]
    source: String,
    /// The number of the source, for the load that follows a new size.
    #[cfg(target_os = "macos")]
    watch: u64,
}
impl Binding {
    /// # Safety
    /// Run on the main thread. The caller owns the returned +1 view and
    /// must drop this binding before releasing the view.
    pub unsafe fn create(frame: &Frame) -> (*mut c_void, Self) {
        // SAFETY: The caller guarantees the main thread, Swift copies alt.
        let view = unsafe {
            rnkit_image_new(
                frame.width,
                frame.height,
                frame.fit == ImageFit::Cover,
                frame.tint,
                frame.alt.as_ptr(),
                frame.alt.len(),
            )
        };
        (
            view,
            Self {
                frame: frame.clone(),
                view,
                lease: None,
                #[cfg(target_os = "macos")]
                source: String::new(),
                #[cfg(target_os = "macos")]
                watch: 0,
            },
        )
    }
    /// Dimensions and fit belong to the native view. A compatible cell
    /// only needs to update its accessibility information and source.
    pub fn rebind(&mut self, next: &Frame) -> bool {
        let old = &mut self.frame;
        if (old.width, old.height, old.fit, old.tint)
            != (next.width, next.height, next.fit, next.tint)
        {
            return false;
        }
        old.alt.clone_from(&next.alt);
        true
    }

    pub fn tint(&self, argb: u32) {
        // SAFETY: The enclosing control retains the view longer than the binding.
        unsafe { rnkit_image_tint(self.view, argb) }
    }

    /// Cancel the old subscriber even if the cell is never displayed again.
    pub fn clear(&mut self) {
        self.lease.take();
        // SAFETY: The enclosing control retains the view longer than the binding.
        unsafe { rnkit_image_show(self.view, ptr::null_mut()) }
    }

    #[cfg(target_os = "macos")]
    pub fn resize(&mut self, width: u16, height: Option<u16>) {
        let height = height.unwrap_or(self.frame.height);
        if (self.frame.width, self.frame.height) == (width, height) {
            return;
        }
        self.frame.width = width;
        self.frame.height = height;
        // SAFETY: Called on the UI thread with the binding's retained view.
        unsafe {
            rnkit_image_resize(self.view, width, height);
        }
        self.lease.take();
        self.load(&Source(self.source.clone(), self.watch), true);
    }
    pub fn set(&mut self, source: &Source) {
        self.clear();
        #[cfg(target_os = "macos")]
        {
            self.source.clone_from(&source.0);
            self.watch = source.1;
        }
        self.load(source, false);
    }
    fn load(&mut self, source: &Source, _keep: bool) {
        let view = self.view;
        // SAFETY: The enclosing control retains the view longer than the lease.
        let scale = unsafe { rnkit_image_scale(view) };
        let Some(key) = self.frame.request(source, scale) else {
            return;
        };
        self.lease = Some(POOL.with(|pool| {
            #[cfg(target_os = "macos")]
            if !_keep && let Some(preview) = pool.resize_preview(&key) {
                // SAFETY: The binding owns a live view and Swift retains its contents.
                unsafe { rnkit_image_show(view, preview.0) }
            }
            pool.load(
                key,
                |job, req| {
                    // SAFETY: URL bytes live through start, which copies them.
                    unsafe {
                        rnkit_image_start(
                            job,
                            req.url.as_ptr(),
                            req.url.len(),
                            req.width,
                            req.height,
                            req.fit == ImageFit::Cover,
                            completed,
                            memory_pressure,
                        )
                    }
                },
                |job| {
                    // SAFETY: Called on the same UI thread as start.
                    unsafe { rnkit_image_cancel(job) }
                },
                move |value| {
                    if let Some(value) = value {
                        // SAFETY: Both the subscription and the thumbnail are live.
                        unsafe { rnkit_image_show(view, value.0) }
                    }
                },
            )
        }));
    }
}
