//! The launch screen, the connection and notifications for later.
use rnkit_android_sdk::{
    Env, Exception, Global, Reference,
    android::{
        app::Activity,
        content::{Context, Intent, pm::PackageManager},
        net::{
            ConnectivityManager, ConnectivityManager_NetworkCallback as Callback,
            NetworkCapabilities, Uri,
        },
        os::{Handler, Looper},
        view::{View, ViewTreeObserver_OnPreDrawListener as PreDraw},
    },
    catch, extend_local,
};
use rnkit_platform::device::{Connection, network};
use std::cell::{Cell, RefCell};

thread_local! {
    static KEPT: RefCell<Option<Global<View>>> = const { RefCell::new(None) };
    static HOLDING: Cell<bool> = const { Cell::new(false) };
    static WATCHED: RefCell<Option<Global<Callback>>> = const { RefCell::new(None) };
}

/// Android shows the launch screen until the window draws for the first
/// time, so that drawing waits.
pub(super) fn keep_splash(activity: &Activity) -> bool {
    let Some(window) = activity.get_window() else {
        return false;
    };
    let view = window.get_decor_view();
    if view.is_laid_out() || HOLDING.get() {
        return HOLDING.get();
    }
    let Some(observer) = view.get_view_tree_observer() else {
        return false;
    };
    HOLDING.set(true);
    KEPT.set(Some(view.global()));
    observer.add_on_pre_draw_listener(PreDraw::from_fn(activity.env(), |_| !HOLDING.get()));
    true
}
pub(super) fn hide_splash(env: Env<'_>) {
    HOLDING.set(false);
    if let Some(view) = KEPT.take() {
        view.get(env).invalidate();
    }
}

fn kind(of: &NetworkCapabilities) -> Connection {
    if !of.has_capability(NetworkCapabilities::NET_CAPABILITY_INTERNET) {
        Connection::Offline
    } else if of.has_transport(NetworkCapabilities::TRANSPORT_WIFI) {
        Connection::Wifi
    } else if of.has_transport(NetworkCapabilities::TRANSPORT_CELLULAR) {
        Connection::Cellular
    } else if of.has_transport(NetworkCapabilities::TRANSPORT_ETHERNET) {
        Connection::Wired
    } else {
        Connection::Other
    }
}

/// Start once. False without the permission to read the state of the network.
pub(super) fn watch_network(env: Env<'_>, context: &Context) -> bool {
    if WATCHED.with_borrow(Option::is_some) {
        return true;
    }
    let start = || -> Option<()> {
        let manager = context
            .get_system_service(Context::CONNECTIVITY_SERVICE)?
            .as_any()
            .cast::<ConnectivityManager>()?;
        let class = extend_local::<Callback, ()>(env, |class| {
            class.on_capabilities_changed(|_, _, _, now| network::changed(kind(now)));
            class.on_lost(|_, _, _| network::changed(Connection::Offline));
        });
        let callback = class.new(env, ());
        // The main thread also owns the requests that wait for a change.
        let handler = Handler::new_looper(env, Looper::get_main_looper(env)?);
        manager.register_default_network_callback_network_callback_handler(callback, handler);
        WATCHED.set(Some(callback.global()));
        // Without a network there is nothing for Android to report.
        if manager.get_active_network().is_none() {
            network::changed(Connection::Offline);
        }
        Some(())
    };
    let started: Result<Option<()>, Exception> = catch(start);
    if !matches!(started, Ok(Some(()))) {
        eprintln!(
            "rnkit: add connection = true to [package.metadata.rnkit.permissions] in Cargo.toml"
        );
        return false;
    }
    true
}

/// Opens the app, at a link when there is one.
pub(super) fn launch<'a>(
    env: Env<'a>,
    context: &'a Context,
    link: Option<&str>,
) -> Option<&'a Intent> {
    let intent = context
        .get_package_manager()?
        .get_launch_intent_for_package(context.get_package_name()?)?;
    if let Some(link) = link {
        intent.set_action(Intent::ACTION_VIEW);
        intent.set_data(Uri::parse(env, link));
    }
    Some(intent)
}

/// Send a request to the receiver that outlives the app. False when the
/// manifest has none.
pub(super) fn notice(
    env: Env<'_>,
    context: &Context,
    action: &str,
    id: &str,
    fill: impl FnOnce(&Intent),
) -> bool {
    const RECEIVER: &str = "dev.rnkit.RnkitNotices";
    let sent = catch(|| -> Option<()> {
        let intent = Intent::new_string(env, action);
        intent.set_class_name_context_string(context, RECEIVER);
        context
            .get_package_manager()?
            .get_receiver_info(intent.get_component()?, PackageManager::GET_META_DATA)
            .ok()?;
        // The identifier is part of the address, which tells alarms apart.
        intent.set_data(Uri::from_parts(
            env,
            "rnkit-notice",
            id,
            rnkit_android_sdk::Null,
        ));
        fill(intent);
        context.send_broadcast_intent(intent);
        Some(())
    });
    matches!(sent, Ok(Some(())))
}
