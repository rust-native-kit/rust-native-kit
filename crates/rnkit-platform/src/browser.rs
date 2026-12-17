//! History settings are portable. Only a browser host can request a restore.

/// Which app actions create entries when browser history is enabled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum History {
    /// Keep all tabs and details in one browser entry. Browser Back can
    /// leave the app. The in-app Back action still closes one detail.
    #[default]
    SingleEntry,
    /// Record each detail opened in the app. Browser Back can restore an
    /// older address in another tab. Tab selections replace the current URL.
    Details,
}

/// The part of the URL owned by a linked tab group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum Address {
    /// Use #/path. Works on static hosting and under a subdirectory.
    #[default]
    Fragment,
    /// Use /path. The host must serve the application at each public path.
    Path,
}

#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Update {
    pub owner: u64,
    pub mode: History,
    pub address: Address,
    pub visit: Option<rnkit_core::PageVisit>,
}

impl Update {
    pub fn valid(&self) -> bool {
        self.owner != 0
            && self
                .visit
                .as_ref()
                .is_none_or(|v| rnkit_core::valid_page_path(&v.path))
    }
}

#[cfg(rnkit_vm_guest)]
pub mod guest {
    type Restore = Box<dyn Fn(&str)>;
    thread_local! {
        static BROWSER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        pub static ROUTES: crate::Registry<Restore> = crate::Registry::default();
    }
    pub fn enable() {
        BROWSER.set(true);
    }
    pub fn enabled() -> bool {
        BROWSER.get()
    }
}
