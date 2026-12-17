//! Native entry points for the counter. The screen itself lives in the counter crate.
mod photo_trial;
#[cfg(any(target_os = "android", windows, test))]
mod screens;

#[cfg(target_os = "ios")]
mod ios {
    use rnkit_platform::Registry;
    use rust_native::{Host, ios::UIKit};
    use std::ffi::c_void;

    thread_local! { static WINDOWS: Registry<Host<UIKit>> = Registry::default(); }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::home());
        WINDOWS.with(|windows| windows.insert(host))
    }

    /// The screen with a switch of UIKit itself.
    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_switches() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::switches());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_grid() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::calendar_grid());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_gallery() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::gallery());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_levels() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::levels());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_notes() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::notes());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_shares() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::shares());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_dialogs() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::dialogs());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_ink() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::ink());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_orbit() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::orbit());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_chapters() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::chapters());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_tints() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::tints());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_adaptive() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::adaptive());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_regions() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::regions());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_motion() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::motion());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_dock() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::dock());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_reveal() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::reveal());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_focus() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::focus());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_profile() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::profile());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_covers() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::covers());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_swatches() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::swatches());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_spacing() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::spacing());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_work() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::work());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_reading() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::reading());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_lookup() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::lookup());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_inbox() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::inbox());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_press_list() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::press_list());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_press() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::pressing());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_scroll() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::scrolling());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_layers() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::layers());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_photos() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::photos(counter::photo_urls()));
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_cards() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::cards());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_history() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::history());
        WINDOWS.with(|windows| windows.insert(host))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_open_fields() -> u64 {
        let host = Host::new(UIKit::new);
        host.mount(counter::fields());
        WINDOWS.with(|windows| windows.insert(host))
    }

    /// Borrowed UIView. The host keeps a strong reference until counter_close.
    #[unsafe(no_mangle)]
    pub extern "C" fn counter_view(key: u64) -> *const c_void {
        WINDOWS
            .with(|windows| windows.get(key))
            .map_or(std::ptr::null(), |host| {
                host.with_runtime(|ui| std::ptr::from_ref(ui.renderer().root()).cast())
            })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn counter_close(key: u64) {
        if let Some(host) = WINDOWS.with(|windows| windows.remove(key)) {
            host.close();
        }
    }
}

#[cfg(target_os = "android")]
mod android;

#[cfg(target_os = "android")]
mod android_native;

#[cfg(all(target_os = "android", feature = "jni-probe"))]
mod android_bindings;

#[cfg(target_os = "android")]
mod android_components;

#[cfg(target_os = "windows")]
mod windows;
