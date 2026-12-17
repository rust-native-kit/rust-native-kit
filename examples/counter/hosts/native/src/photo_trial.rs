// Each trial has a fresh HTTP namespace. Both scroll directions share it.
#[cfg(any(
    test,
    target_os = "macos",
    target_os = "ios",
    target_os = "windows",
    target_os = "android"
))]
pub(super) fn trial_photos() -> impl rust_native::prelude::View {
    let epoch = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let urls = counter::photo_urls()
        .into_iter()
        .map(|url| format!("{url}?rnkit={epoch}"))
        .collect();
    counter::photos(urls)
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
mod apple {
    use rnkit_platform::Registry;
    use rust_native::Host;
    #[cfg(target_os = "ios")]
    use rust_native::ios::UIKit as Platform;
    #[cfg(target_os = "macos")]
    use rust_native::macos::AppKit as Platform;
    use std::ffi::c_void;

    thread_local! { static TRIALS: Registry<Host<Platform>> = Registry::default(); }

    fn open(view: impl rust_native::prelude::View) -> u64 {
        #[cfg(target_os = "macos")]
        let host = Host::new(|events| Platform::new("Photo trial", events));
        #[cfg(target_os = "ios")]
        let host = Host::new(Platform::new);
        host.mount(view);
        TRIALS.with(|trials| trials.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn trial_open() -> u64 {
        open(super::trial_photos())
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn trial_open_history() -> u64 {
        open(counter::history())
    }

    // The benchmark borrows the window on macOS and the root view on iOS.
    #[unsafe(no_mangle)]
    pub extern "C" fn trial_root(key: u64) -> *const c_void {
        TRIALS
            .with(|trials| trials.get(key))
            .map_or(std::ptr::null(), |host| {
                host.with_runtime(|ui| {
                    #[cfg(target_os = "macos")]
                    let root = ui.renderer().window();
                    #[cfg(target_os = "ios")]
                    let root = ui.renderer().root();
                    std::ptr::from_ref(root).cast()
                })
            })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn trial_close(key: u64) {
        if let Some(host) = TRIALS.with(|trials| trials.remove(key)) {
            host.close();
        }
    }

    // Diagnostic fixture only. The SDK's public cache API stays entirely in Rust.
    #[unsafe(no_mangle)]
    pub extern "C" fn trial_cache_bytes() -> usize {
        rust_native::image_cache().stats().bytes
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn trial_cache_count() -> usize {
        rust_native::image_cache().stats().entries
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn trial_cache_pending() -> usize {
        rust_native::image_cache().stats().pending
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn trial_cache_limit(limit: usize) {
        rust_native::image_cache().set_budget(limit);
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn trial_cache_clear() {
        rust_native::image_cache().clear();
    }
}
