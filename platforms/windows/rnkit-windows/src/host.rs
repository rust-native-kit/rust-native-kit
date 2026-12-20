//! Windows whose controls Rust creates. Every function runs on the thread
//! of the window.
use crate::Views;
use rnkit_renderer::commands::Command;
use rnkit_runtime::{Connections, ControlHosts};
use rnkit_view::View;
use rnkit_windows_sdk::Microsoft::UI::Xaml::Controls::Panel;
use windows_core::Result;

thread_local! {
    pub(super) static WINDOWS: Connections = Connections::default();
    pub(super) static VIEWS: ControlHosts<Views> = ControlHosts::default();
}

pub(super) fn deliver(key: u64, commands: Vec<Command>) -> Result<()> {
    VIEWS.with(|all| {
        all.deliver(
            key,
            commands,
            |views, command| {
                views.apply(std::slice::from_ref(command))?;
                #[cfg(all(feature = "live", debug_assertions))]
                if let Command::Create(id, ..) = *command {
                    use windows_core::{IInspectable, Interface};
                    if let Some(view) = views.view(id)
                        && let Ok(native) = view.cast::<IInspectable>()
                        && let Ok(name) = native.GetRuntimeClassName()
                    {
                        WINDOWS.with(|windows| {
                            windows.native_class(key, id, String::from_utf16_lossy(&name))
                        });
                    }
                }
                Ok(())
            },
            |views| {
                let _ = views.clear();
            },
        )
    })
}

/// A change that an event caused has no caller to return an error to.
pub(super) fn changed(result: Result<()>) {
    if let Err(error) = result {
        panic!("a control did not take a change: {error}");
    }
}

/// Shows a screen below `root` and returns the key of its window, for
/// [`close`]. `root` is a panel of the window, such as the `Grid` that is
/// its content.
///
/// An error is what Windows answered to the call that it refused. Nothing of
/// the screen is left below `root` then.
pub fn open<V: View>(root: &Panel, screen: impl FnOnce() -> V) -> Result<u64> {
    open_configured(root, screen, |_| {})
}

pub(super) fn open_configured<V: View>(
    root: &Panel,
    screen: impl FnOnce() -> V,
    configure: impl FnOnce(&mut rnkit_runtime::Runtime<rnkit_renderer::commands::Commands>),
) -> Result<u64> {
    crate::device::connect(root);
    if !rnkit_runtime::dispatch::is_installed() {
        use rnkit_windows_sdk::Microsoft::UI::Dispatching::DispatcherQueueHandler;
        let queue = root.DispatcherQueue()?;
        rnkit_runtime::dispatch::install(move || {
            queue
                .TryEnqueue(&DispatcherQueueHandler::new(|| {
                    rnkit_runtime::dispatch::drain();
                    Ok(())
                }))
                .unwrap_or(false)
        });
    }
    let (key, commands) = WINDOWS.with(|windows| {
        // A handler on a control changed state: show it now.
        let clock = rnkit_renderer::AnimationClock::native(|ms, tick| {
            Some(Box::new(
                crate::pointer::Timer::once(ms, move || tick()).ok()?,
            ))
        });
        windows.open_configured(
            screen(),
            Some(crate::environment::source(root)),
            Some(clock),
            |key| {
                if let Some(commands) = WINDOWS.with(|windows| windows.flush(key)) {
                    changed(deliver(key, commands));
                }
            },
            configure,
        )
    });
    let views = Views::new(root, move |id| {
        // The runtime borrow ends before the controls change.
        if let Some(commands) = WINDOWS.with(|windows| windows.press(key, id)) {
            changed(deliver(key, commands));
        }
    })
    .on_adjust(move |id, n| {
        if let Some(commands) = WINDOWS.with(|windows| windows.adjust(key, id, n))
            && !commands.is_empty()
        {
            changed(deliver(key, commands));
        }
    })
    .on_interaction(move |id, change| {
        if let Some(commands) = WINDOWS.with(|windows| windows.interaction(key, id, change))
            && !commands.is_empty()
        {
            changed(deliver(key, commands));
        }
    })
    .on_scroll(move |id, offset, max| {
        if let Some(commands) = WINDOWS.with(|windows| windows.scrolled(key, id, offset, max)) {
            changed(deliver(key, commands));
        }
    })
    .on_edit(move |id, edit| {
        if let Some(commands) = WINDOWS.with(|windows| windows.edit(key, id, edit)) {
            changed(deliver(key, commands));
        }
    });
    let views = views.on_pointer(move |id, batch| {
        if let Some(commands) = WINDOWS.with(|windows| windows.pointer(key, id, batch))
            && !commands.is_empty()
        {
            changed(deliver(key, commands));
        }
    });
    VIEWS.with(|all| all.insert(key, views));
    if let Err(error) = deliver(key, commands) {
        close(key);
        return Err(error);
    }
    #[cfg(all(debug_assertions, not(doctest)))]
    crate::tools::opened(key, root);
    Ok(key)
}

/// Deliver an activation on the window's dispatcher thread.
pub fn open_url(key: u64, url: &str) -> Result<bool> {
    let Some((handled, commands)) = WINDOWS.with(|windows| windows.open_url(key, url)) else {
        return Ok(false);
    };
    if !commands.is_empty() {
        deliver(key, commands)?;
    }
    Ok(handled)
}

/// Ends a window: its controls and its state.
pub fn close(key: u64) {
    #[cfg(all(debug_assertions, not(doctest)))]
    crate::tools::closed(key);
    crate::desktop::closed(key);
    if let Some(mut views) = VIEWS.with(|all| all.remove(key)) {
        // A window that is going away may refuse; its controls go with it.
        let _ = views.clear();
    }
    WINDOWS.with(|windows| windows.close(key));
}
