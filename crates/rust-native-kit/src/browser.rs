//! A document has one public route owner. Native apps share the same routes
//! without compiling DOM dependencies or receiving browser events.
use crate::{BrowserAddress, BrowserHistory, Tabs};

pub trait BrowserHistoryExt: Sized {
    /// Connect this deck to browser navigation. Declare all tabs and the link
    /// resolver before calling this method. Other platforms keep their own stacks.
    fn browser_history(self, history: BrowserHistory, address: BrowserAddress) -> Self;
}

impl<K: Eq + Clone + 'static> BrowserHistoryExt for Tabs<K> {
    fn browser_history(self, history: BrowserHistory, address: BrowserAddress) -> Self {
        #[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
        crate::web::bind_history(self.handle(), history, address)
            .expect("only one tab group can own browser history");
        #[cfg(rnkit_vm_guest)]
        if rnkit_platform::browser::guest::enabled() {
            return bind_guest(self, history, address);
        }
        let _ = (history, address);
        self
    }
}

#[cfg(rnkit_vm_guest)]
fn bind_guest<K: Eq + Clone + 'static>(
    mut pages: Tabs<K>,
    mode: BrowserHistory,
    address: BrowserAddress,
) -> Tabs<K> {
    use crate::{NativeHook, SizeExt};
    use rnkit_core::Hook;
    use rnkit_platform::browser::{Update, guest::ROUTES};
    let tabs = pages.handle();
    let wake = rnkit_lifecycle::updater();
    // A refused link leaves the current page unchanged. Notify the document
    // anyway so it replaces the rejected address with the committed path.
    let rejected = rnkit_reactive::state(|| 0u32);
    let owner = ROUTES.with(|callbacks| {
        callbacks.insert(Box::new(move |path| {
            wake.run(|| {
                if !tabs.restore_path(path) {
                    rejected.set(rejected.get().wrapping_add(1));
                }
            });
        }))
    });
    rnkit_lifecycle::on_dispose(move || {
        ROUTES.with(|callbacks| callbacks.remove(owner));
    });
    pages.attributes().native.push(NativeHook::bound(
        move || (tabs.visit(), rejected.get()),
        move |value| {
            Hook::new(Update {
                owner,
                mode,
                address,
                visit: value.0.clone(),
            })
        },
    ));
    pages
}
