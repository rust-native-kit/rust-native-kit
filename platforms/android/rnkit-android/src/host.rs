//! Windows whose views Rust creates. The state of a window outlives its
//! Activity; the views do not. Every function runs on the UI thread.
use crate::Views;
use rnkit_android_sdk::{Env, android::widget::FrameLayout, attach};
use rnkit_renderer::commands::Command;
use rnkit_runtime::{Connections, ControlHosts};
use rnkit_view::View;

thread_local! {
    pub(super) static WINDOWS: Connections = Connections::default();
    pub(super) static VIEWS: ControlHosts<Views> = ControlHosts::default();
}

#[cfg(feature = "ota")]
thread_local! {static OTA_DIR: std::cell::RefCell<Option<std::path::PathBuf>> = const {std::cell::RefCell::new(None)};}
#[cfg(feature = "ota")]
pub fn ota_directory() -> Option<std::path::PathBuf> {
    OTA_DIR.with_borrow(Clone::clone)
}

pub(super) fn deliver(env: Env<'_>, key: u64, commands: Vec<Command>) {
    let Ok(()) = VIEWS.with(|all| {
        all.deliver(
            key,
            commands,
            |views, command| {
                views.apply(env, std::slice::from_ref(command));
                #[cfg(all(feature = "live", debug_assertions))]
                if let Command::Create(id, ..) = *command {
                    let native = env.frame_mut(views, move |env, views| {
                        use rnkit_android_sdk::{Reference, java::lang::Object};
                        let object: &Object = views.view(env, id)?.upcast();
                        Some(object.get_class()?.get_name()?.to_string())
                    });
                    if let Some(name) = native {
                        WINDOWS.with(|windows| windows.native_class(key, id, name));
                    }
                }
                Ok::<(), std::convert::Infallible>(())
            },
            |views| views.disconnect(env),
        )
    });
}

/// Shows a screen below `root` and returns the key of its window.
///
/// With `previous` zero, `screen` is built. Otherwise the window that
/// `previous` names continues below the new root with its state, as after a
/// rotation, and `screen` is not called. Returns zero if no such window exists.
pub fn open<V: View>(root: &FrameLayout, previous: u64, screen: impl FnOnce() -> V) -> u64 {
    // A released app needs this as much as a debug one: the message of a
    // panic and the reason an update was left out are found nowhere else.
    rnkit_jni::output::redirect();
    // Dynamic proxy callbacks may have only the boot loader. Register
    // the host before building any user code, including on first launch.
    if let Some(context) = root.get_context() {
        context.register_class_loader();
        crate::storage::install(context);
        #[cfg(feature = "ota")]
        if let Some(file) = context.get_no_backup_files_dir()
            && let Some(path) = file.get_absolute_path()
        {
            OTA_DIR.set(Some(path.to_string().into()));
        }
        #[cfg(all(debug_assertions, feature = "live"))]
        if let Some(file) = context.get_cache_dir()
            && let Some(path) = file.get_absolute_path()
        {
            rnkit_runtime::set_live_cache(path.to_string());
        }
    }
    crate::motion::install_dispatcher();
    crate::device::connect(root);
    if previous != 0 {
        disconnect(root.env(), previous);
    }
    let source = Some(crate::environment::source(root));
    let opened = WINDOWS.with(|windows| {
        if previous == 0 {
            // A listener on a view changed state: show it now.
            let clock = rnkit_renderer::AnimationClock::native(crate::motion::schedule);
            Some(
                windows.open_with_clock(screen(), source, Some(clock), |key| {
                    if let Some(commands) = WINDOWS.with(|windows| windows.flush(key)) {
                        attach(|env| deliver(env, key, commands));
                    }
                }),
            )
        } else {
            windows.reconnect_in(previous, source)
        }
    });
    let Some((key, commands)) = opened else {
        return 0;
    };
    let views = Views::new(root, move |env, id| {
        // The runtime borrow ends before the views change.
        if let Some(commands) = WINDOWS.with(|windows| windows.press(key, id)) {
            deliver(env, key, commands);
        }
    })
    .on_adjust(move |env, id, value| {
        if let Some(commands) = WINDOWS.with(|windows| windows.adjust(key, id, value))
            && !commands.is_empty()
        {
            deliver(env, key, commands);
        }
    })
    .on_interaction(move |env, id, change| {
        if let Some(commands) = WINDOWS.with(|windows| windows.interaction(key, id, change))
            && !commands.is_empty()
        {
            deliver(env, key, commands);
        }
    })
    .on_scroll(move |env, id, offset, max| {
        if let Some(commands) = WINDOWS.with(|windows| windows.scrolled(key, id, offset, max)) {
            deliver(env, key, commands);
        }
    })
    .on_edit(move |env, id, edit| {
        if let Some(commands) = WINDOWS.with(|windows| windows.edit(key, id, edit)) {
            deliver(env, key, commands);
        }
    });
    let views = views.on_pointer(move |env, id, batch| {
        if let Some(commands) = WINDOWS.with(|windows| windows.pointer(key, id, batch))
            && !commands.is_empty()
        {
            deliver(env, key, commands);
        }
    });
    VIEWS.with(|all| all.insert(key, views));
    deliver(root.env(), key, commands);
    #[cfg(all(debug_assertions, not(doctest)))]
    crate::tools::opened(key, root);
    key
}

/// Lets go of the views of an Activity that is going away. The state stays,
/// and [`open`] continues it with the same key.
pub fn disconnect(env: Env<'_>, key: u64) {
    #[cfg(all(debug_assertions, not(doctest)))]
    crate::tools::closed(key);
    if let Some(mut views) = VIEWS.with(|all| all.remove(key)) {
        WINDOWS.with(|windows| {
            windows.disconnect_window(key);
            views.save_offsets(env, |id, offset| {
                windows.save_scroll(key, id, offset);
            })
        });
        views.disconnect(env);
    }
}

/// Forward a link to the window on this Activity's UI thread.
pub fn open_url(env: Env<'_>, key: u64, url: &str) -> bool {
    let Some((handled, commands)) = WINDOWS.with(|windows| windows.open_url(key, url)) else {
        return false;
    };
    if !commands.is_empty() {
        deliver(env, key, commands);
    }
    handled
}

/// Forward an Activity's legacy onBackPressed callback. Call the superclass
/// only if this returns false. Modern dispatchers are registered automatically.
pub fn system_back(env: Env<'_>, key: u64) -> bool {
    let Some(commands) = WINDOWS.with(|windows| windows.system_back(key)) else {
        return false;
    };
    deliver(env, key, commands);
    true
}

/// Ends a window: its views and its state.
pub fn close(env: Env<'_>, key: u64) {
    disconnect(env, key);
    WINDOWS.with(|windows| windows.close(key));
}
