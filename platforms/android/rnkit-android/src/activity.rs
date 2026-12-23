//! The Activity of a screen, as a class that Rust writes. Android makes an
//! Activity itself, from a name in the manifest, and `sdk::components!` hands
//! it this one. No Kotlin class stands for the name. Android calls every
//! function here on the UI thread.
use crate::host::{close, disconnect, open};
use rnkit_android_sdk::{
    Env, Reference, Subclass,
    android::{
        app::Activity,
        content::{Intent, pm::PackageManager},
        os::Build_VERSION,
        view::{
            View_OnApplyWindowInsetsListener as ApplyInsets, Window as AndroidWindow,
            WindowInsets_Type as Insets, WindowManager_LayoutParams,
        },
        widget::FrameLayout,
    },
    extend_local,
    java::lang::Long,
};
use rnkit_view::View;
use std::cell::Cell;

type OpenScreen = dyn Fn(&FrameLayout, u64) -> u64;

/// What one Activity holds: how to show its screen below a root, and the key
/// of its window while it shows one.
struct Window {
    open: Box<OpenScreen>,
    key: Cell<u64>,
}

/// FrameLayout places the page edge to edge. Only the IME occludes the
/// whole page. Controls can opt into system bars and cutout insets.
/// An embedded host that calls open() manages its own insets instead.
pub(super) fn fit_content(root: &FrameLayout, window: &AndroidWindow, overlay: bool) {
    let env = root.env();
    let sdk = Build_VERSION::sdk_int(env);
    if sdk < 30 {
        #[allow(deprecated)] // The pre-WindowInsets.Type.ime resize API.
        window.set_soft_input_mode(if overlay {
            WindowManager_LayoutParams::SOFT_INPUT_ADJUST_NOTHING
        } else {
            WindowManager_LayoutParams::SOFT_INPUT_ADJUST_RESIZE
        });
        return;
    }
    // The target-36 template is edge-to-edge by default on Android 15+.
    if sdk < 35 {
        #[allow(deprecated)]
        window.set_decor_fits_system_windows(false);
    }
    crate::views::show_outside(root.upcast());
    let mask = Insets::ime(env);
    // Capture only a bit mask. The listener owns no Activity or view.
    let listener = ApplyInsets::from_fn(env, move |_, view, insets| {
        // Android also sends the IME insets of a focused dialog to the
        // Activity behind it. The sheet already avoids that keyboard.
        if !overlay && (view.has_window_focus() || view.has_focus()) {
            let visible = insets.get_insets(mask);
            view.set_padding(
                visible.left(),
                visible.top(),
                visible.right(),
                visible.bottom(),
            );
        } else {
            view.set_padding(0, 0, 0, 0);
        }
        insets
    });
    root.set_on_apply_window_insets_listener(listener);
    root.request_apply_insets();
}

/// The manifest starts the activity in the theme of the launch screen and
/// names the one of the app beside it.
fn leave_splash(activity: &Activity) {
    let theme = || -> Option<i32> {
        let info = activity
            .get_package_manager()?
            .get_activity_info(
                activity.get_component_name()?,
                PackageManager::GET_META_DATA,
            )
            .ok()?;
        let theme = info.meta_data()?.get_int_string("dev.rnkit.theme");
        (theme != 0).then_some(theme)
    };
    if let Some(theme) = theme() {
        activity.set_theme(theme);
    }
}

fn forward_link(key: u64, intent: &Intent) {
    if intent
        .get_action()
        .is_some_and(|action| action.to_string() == "android.intent.action.VIEW")
        && let Some(data) = intent.get_data_string()
    {
        crate::open_url(intent.env(), key, &data.to_string());
    }
}

/// The class below `android.app.Activity`. Every screen uses the same class:
/// the screen is in the value of the object.
fn class(env: Env<'_>) -> Subclass<Activity, Window> {
    extend_local::<Activity, Window>(env, |class| {
        class.on_create_bundle(|window, this, saved| {
            leave_splash(this.object());
            this.above().on_create_bundle(saved);
            let root = crate::outside::root(this.env(), this.object());
            if let Some(native_window) = this.get_window() {
                fit_content(root, native_window, false);
            }
            this.set_content_view_view(root);
            // After a rotation Android makes a new Activity. The one before
            // left the key of its window, and the state continues from it.
            let previous = this
                .get_last_non_configuration_instance()
                .and_then(|kept| kept.cast::<Long>())
                .map_or(0, |key| key.long_value() as u64);
            let restored = (previous != 0)
                .then(|| (window.open)(root, previous))
                .filter(|key| *key != 0);
            let key = restored.unwrap_or_else(|| (window.open)(root, 0));
            window.key.set(key);
            // Reconnecting deliberately issues a new key to invalidate old
            // callbacks. Only a fresh runtime needs the launch Intent.
            if restored.is_none()
                && key != 0
                && let Some(intent) = this.get_intent()
            {
                forward_link(key, intent);
            }
        });
        class.on_new_intent_intent(|window, this, intent| {
            this.above().on_new_intent_intent(intent);
            if let Some(intent) = intent {
                this.set_intent(intent);
                forward_link(window.key.get(), intent);
            }
        });
        class.on_activity_result_int_int_intent(|_, this, code, result, intent| {
            if !crate::device::finished(this.object(), code, result, intent) {
                this.above()
                    .on_activity_result_int_int_intent(code, result, intent);
            }
        });
        class.on_request_permissions_result(|_, this, code, _, results| {
            crate::device::granted(this.object(), code, results);
        });
        class.on_retain_non_configuration_instance(|window, this| {
            // The views go away with this Activity. The state stays for the next one.
            let key = window.key.replace(0);
            if key == 0 {
                return None;
            }
            disconnect(this.env(), key);
            Long::value_of_long(this.env(), key as i64).map(|key| key.upcast())
        });
        class.on_back_pressed(|window, this| {
            if !crate::system_back(this.env(), window.key.get()) {
                // The super call is only reached on the legacy dispatch path.
                #[allow(deprecated)]
                this.above().on_back_pressed();
            }
        });
        class.on_destroy(|window, this| {
            // Still zero after a rotation: the next Activity has the window.
            let key = window.key.replace(0);
            if key != 0 {
                close(this.env(), key);
            }
            this.above().on_destroy();
        });
    })
}

thread_local! {
    static MADE: Cell<bool> = const { Cell::new(false) };
}
/// Whether the kit wrote the class of this Activity.
pub(super) fn own(activity: &Activity) -> bool {
    MADE.get() && class(activity.env()).state(activity).is_some()
}

/// A new Activity that shows `screen`.
///
/// The object is for Android to take, as the answer of
/// [`components!`](rnkit_android_sdk::components!) to a name of the manifest:
///
/// ```ignore
/// rust_native::android::sdk::components! {
///     "app.Main" => |env| rust_native::android::activity(env, app::home),
/// }
/// ```
///
/// The Activity fits content inside the system bars, display cutout and
/// docked keyboard. Use [`crate::open`] with an existing frame to own the
/// insets yourself. When Android makes a new
/// Activity for a new configuration, as after a rotation, the state of the
/// screen continues in it and `screen` is not called again. The state ends
/// when the Activity is destroyed for good.
pub fn activity<'env, V: View>(env: Env<'env>, screen: impl Fn() -> V + 'static) -> &'env Activity {
    let window = Window {
        open: Box::new(move |root, previous| open(root, previous, &screen)),
        key: Cell::new(0),
    };
    MADE.set(true);
    class(env).new(env, window)
}
