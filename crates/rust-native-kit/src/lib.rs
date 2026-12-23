//! Declarative views with scoped state and per-property host updates.
//!
//! A state handle is copyable even when its value is not.
//!
//! ```
//! use rust_native::prelude::*;
//! fn copyable<T: Copy>() {}
//! copyable::<State<String>>();
//! #[screen]
//! fn example() -> impl View {
//!     let name = state(|| String::from("Ada"));
//!     row! { text("Name"), text(name), button("Clear").on_press(move || name.set(String::new())) }
//! }
//! let _screen = example();
//! ```
//!
//! UI state must stay on its own thread.
//!
//! ```compile_fail,E0277
//! use rust_native::State;
//! fn sendable<T: Send>() {}
//! sendable::<State<String>>();
//! ```
//!
//! A result screen provides a typed `navigation()` handle inside its body.
//! Returning the request from a button executes it after the handler returns.
//!
//! ```
//! use rust_native::prelude::*;
//! struct Sticker;
//! #[screen(result = Sticker)]
//! fn picker() -> impl View {
//!     let nav = navigation();
//!     button("Select").on_press(move || nav.finish(Sticker))
//! }
//! fn requires_sticker(_: impl Screen<Output = Sticker>) {}
//! requires_sticker(picker());
//! ```
//!
//! Finishing with a different type is rejected.
//!
//! ```compile_fail,E0308
//! use rust_native::prelude::*;
//! struct Sticker;
//! #[screen(result = Sticker)]
//! fn picker() -> impl View {
//!     let nav = navigation();
//!     button("Select").on_press(move || nav.finish(42))
//! }
//! ```
//!
//! The caller must accept the declared result type.
//!
//! ```compile_fail,E0271
//! use rust_native::prelude::*;
//! #[screen(result = usize)]
//! fn picker() -> impl View { text("Pick") }
//! fn requires_string(_: impl Screen<Output = String>) {}
//! requires_string(picker());
//! ```
//!
//! Deny unused requests to catch accidental semicolons at compile time.
//!
//! ```compile_fail
//! #![deny(unused_must_use)]
//! use rust_native::prelude::*;
//! #[screen(result = usize)]
//! fn picker() -> impl View {
//!     let nav = navigation();
//!     button("Select").on_press(move || { nav.finish(42); })
//! }
//! ```
//!
//! Mounting requires a synchronous view builder.
//!
//! ```compile_fail
//! use rust_native::prelude::*;
//! #[component]
//! async fn invalid() -> impl View { text("No") }
//! ```

#![doc = include_str!("state.md")]

extern crate self as rust_native;

pub use rnkit_animation::{
    Animatable, AnimateTo, Animation, Clip, Curve, MotionTarget, Property, Timeline, Timer,
    Transition, ViewHandle, animatable, animate, timer,
};
#[cfg(feature = "canvas")]
pub use rnkit_canvas::{Canvas, Drawing, Path, canvas};
pub use rnkit_components::{Button, IntoTextStyle, Text, button, text};
pub use rnkit_core::SheetGrabber;
pub use rnkit_core::{Hook, ViewId, WindowId};
pub use rnkit_gesture::{
    Direction, Gesture, GestureEvent, GestureInput, GesturePhase, GestureSet, GestureSignal,
    IntoGesture, PointerEvent, PointerKind, PointerPhase, Recognition, Recognizer, double_tap,
    drag, long_press, pinch, prefer, race, rotation, sequence, swipe, tap, together,
};
pub use rnkit_image::{Image, ImageCache, ImageCacheStats, ImageFit, asset, icon, image};

/// Manage decoded thumbnails on the calling UI thread. HTTP caches remain
/// under the control of each platform. Call from the same thread as the views.
#[cfg(any(
    target_os = "android",
    target_os = "ios",
    target_os = "macos",
    windows,
    all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest))
))]
pub fn image_cache() -> ImageCache {
    #[cfg(target_os = "android")]
    use rnkit_android::image_cache as cache;
    #[cfg(target_os = "ios")]
    use rnkit_ios::image_cache as cache;
    #[cfg(target_os = "macos")]
    use rnkit_macos::image_cache as cache;
    #[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
    use rnkit_web::image_cache as cache;
    #[cfg(windows)]
    use rnkit_windows::image_cache as cache;
    cache()
}
pub use rnkit_input::{
    Checkbox, Edit, IntoLevel, Picker, Progress, Slider, Spinner, Switch, TextField,
    TextFieldHandle, checkbox, date_picker, progress, radio, select, slider, spinner, switch,
    text_area, text_field, time_picker,
};
pub use rnkit_layout::Position as Align;
pub use rnkit_layout::{
    Alignment, AndroidScroll, Axis, Insets, IosScroll, Layout, MacScroll, OverScrollMode, Point,
    WindowsScroll,
};
pub use rnkit_layout::{
    Appearance, ColorScheme, FoldPosture, Locale, SafeArea, WidthClass, WindowFold, WindowMetrics,
    WindowOptions, WindowSize,
};
pub use rnkit_layout::{Around, Refreshing};
pub use rnkit_lifecycle::{Updater, effect, on_appear, on_dispose, updater};
pub use rnkit_macros::{component, model, screen};
pub use rnkit_navigation::{
    Back, Finish, Navigation, NavigationError, Navigator, Open, OpenWindow, PageVisit, Placement,
    PresentationStyle, Response, Route, SheetHeight, Tabs, TabsHandle, VisitKind, WindowError,
    WindowHandle, WindowLease, link_path, modal, navigation, navigation_stack, on_open_url,
    open_window, route, sheet, tabs,
};
#[allow(deprecated)]
#[doc(hidden)]
pub use rnkit_reactive::{Derived, derived};
pub use rnkit_reactive::{
    Memo, Model, State, memo, model, model_by, scoped_model_by, state, transient_state, untracked,
};
pub use rnkit_runtime::Host;
pub use rnkit_style::{Color, ColorToken, FontWeight, Paint, Rgba, TextAlign, TextStyle, Token};
pub use rnkit_style::{GradientDirection, LinearGradient};
#[cfg(not(target_family = "wasm"))]
pub use rnkit_task::Service;
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub use rnkit_task::install_runtime;
pub use rnkit_task::{
    AsyncAction, AsyncState, Callback, ComputeError, Latest, NativeEvent, Resource, Task,
    TaskOutput, TaskStatus, Worker, async_action, callback, compute, latest, resource, sleep, task,
    worker_cancelled,
};
pub use rnkit_task::{TaskQueue, task_queue};

#[cfg(feature = "grpc")]
pub use rnkit_grpc::GrpcError;
#[cfg(all(feature = "grpc", not(rnkit_vm_guest)))]
pub use rnkit_grpc::{GrpcClient, GrpcEndpoint};
#[cfg(all(feature = "http", not(rnkit_vm_guest)))]
pub use rnkit_http::{ApiClient, ApiRequest, ApiResponse, BearerSession};
#[cfg(feature = "http")]
pub use rnkit_http::{ApiError, TransferDirection, TransferProgress};
#[cfg(feature = "network")]
pub use rnkit_network::{
    NetworkEvent, NetworkPage, Operation as NetworkOperation, Outcome as NetworkOutcome,
    Protocol as NetworkProtocol, clear_network_events, network_events,
};
#[cfg(feature = "query")]
pub use rnkit_query::{Pager, Query, QueryCache, QueryPage, pager};
pub use rnkit_view::GestureExt;
pub use rnkit_view::IntoScalar;
#[allow(deprecated)]
#[doc(hidden)]
pub use rnkit_view::keyed;
pub use rnkit_view::{AccessibilityExt, DecorationExt, PaddingExt};
pub use rnkit_view::{
    Action, Boundary, Native, Overlay, Screen, SizeExt, Stack, SurfaceExt, View, col, fit_box, row,
    spacer, stack, view,
};
pub use rnkit_view::{ButtonColors, ButtonStyle};
pub use rnkit_view::{CommandHandle, CommandReceiver, command_handle};
pub use rnkit_view::{Conditional, Region, switch_view, when};
pub use rnkit_view::{Environment, Theme, Themed, environment};
pub use rnkit_view::{InScrollExt, ScrollHandle, ScrollMetrics, ScrollView, scroll_view};
pub use rnkit_view::{IntoFace, PressState, WebOptions};
#[cfg(all(feature = "websocket", not(rnkit_vm_guest)))]
pub use rnkit_websocket::{Socket, SocketConnection};
#[cfg(feature = "websocket")]
pub use rnkit_websocket::{SocketError, SocketMessage, SocketState};

// Parts for a renderer or a host. They are outside the promise in
// docs/start/stability.md and can change in any release.
#[doc(hidden)]
pub use rnkit_animation::PagePose;
#[doc(hidden)]
pub use rnkit_core::LevelSpec;
#[doc(hidden)]
pub use rnkit_core::ScopeId;
#[doc(hidden)]
pub use rnkit_gesture::PointerBatch;
#[doc(hidden)]
pub use rnkit_layout::LIVE_SIZING;
#[doc(hidden)]
pub use rnkit_layout::PULLED;
#[doc(hidden)]
pub use rnkit_layout::{FoldReport, WindowReport, WindowSource};
#[doc(hidden)]
pub use rnkit_navigation::{PresentationSpec, WindowRequest};
#[doc(hidden)]
pub use rnkit_renderer::{Kind, Renderer, ScrollSpec, ScrollTarget};
#[doc(hidden)]
pub use rnkit_runtime::{EventSink, LiveCounts, Runtime, ScopeInfo, Stats};
#[doc(hidden)]
pub use rnkit_runtime::{PressChange, dispatch};
#[doc(hidden)]
pub use rnkit_view::{InsetLayer, Layer, NativeHook, Node, StackItem};

/// Development helpers keep the same source usable in normal and release builds.
pub mod dev {
    /// HTTP endpoint on the development computer for simulators and the
    /// standard Android emulator. Use an explicit URL on a physical device.
    pub fn local_server(port: u16) -> String {
        server_for(crate::device::platform(), "http", port)
    }

    /// WebSocket endpoint on the development computer. Use an explicit
    /// address on a physical device, just as with [local_server].
    pub fn local_socket(port: u16) -> String {
        server_for(crate::device::platform(), "ws", port)
    }

    fn server_for(platform: crate::device::Platform, scheme: &str, port: u16) -> String {
        let host = match platform {
            crate::device::Platform::Android => "10.0.2.2",
            _ => "127.0.0.1",
        };
        format!("{scheme}://{host}:{port}")
    }

    #[test]
    fn development_address_uses_the_host_platform() {
        use crate::device::Platform::*;
        assert_eq!(server_for(Android, "http", 8080), "http://10.0.2.2:8080");
        assert_eq!(server_for(Android, "ws", 8080), "ws://10.0.2.2:8080");
        for platform in [Ios, MacOs, Windows, Web] {
            assert_eq!(server_for(platform, "http", 3000), "http://127.0.0.1:3000");
        }
    }

    /// Preserve a small, non-sensitive value across an rnkit dev restart.
    /// Keys must be unique among mounted instances. Increment the version
    /// whenever the format or meaning changes. Uses Display and FromStr.
    /// Ordinary launches always run the initializer.
    pub fn state<T: std::fmt::Display + std::str::FromStr + 'static>(
        key: &str,
        version: u32,
        init: impl FnOnce() -> T,
    ) -> crate::State<T> {
        #[cfg(rnkit_vm_guest)]
        {
            rnkit_reactive::vm_state::restorable(key, version, init)
        }
        #[cfg(all(not(rnkit_vm_guest), debug_assertions, feature = "live"))]
        {
            rnkit_live::restorable(key, version, init)
        }
        #[cfg(all(not(rnkit_vm_guest), not(all(debug_assertions, feature = "live"))))]
        {
            let _ = (key, version);
            crate::state(init)
        }
    }
}

// Cargo can build a consumer and the kit with different assertion settings
// (notably release doctests). Expand diagnostic code only when both sides
// support it, even if another dependency enabled the procedural macro feature.
#[doc(hidden)]
#[macro_export]
#[cfg(any(
    all(feature = "live", debug_assertions),
    all(rnkit_vm_guest, feature = "guest-live")
))]
macro_rules! __rnkit_live_body {
    ($observed:block, $plain:block) => {{
        #[cfg(debug_assertions)]
        $observed
        #[cfg(not(debug_assertions))]
        $plain
    }};
}
#[doc(hidden)]
#[macro_export]
#[cfg(not(any(
    all(feature = "live", debug_assertions),
    all(rnkit_vm_guest, feature = "guest-live")
)))]
macro_rules! __rnkit_live_body {
    ($observed:block, $plain:block) => {
        $plain
    };
}

mod native_view;
mod toolbar;
pub use native_view::NativeProp;
pub use rnkit_macros::{api, native_view, worker};
#[cfg(not(rnkit_vm_guest))]
pub use rnkit_platform::api::ReloadGuard;
pub use toolbar::{
    ToolbarAction, ToolbarButton, back_button, bar_material, toolbar_action, toolbar_button,
};

/// What `#[api]` leaves of a function: the function itself in the app, or
/// the call to it in a screen that runs in the interpreter.
#[cfg(not(rnkit_vm_guest))]
#[doc(hidden)]
#[macro_export]
macro_rules! __api_item {
    (app { $($app:tt)* } screen { $($screen:tt)* }) => { $($app)* };
}
#[cfg(rnkit_vm_guest)]
#[doc(hidden)]
#[macro_export]
macro_rules! __api_item {
    (app { $($app:tt)* } screen { $($screen:tt)* }) => { $($screen)* };
}

/// Give the build tool the exact keys used by this target, including
/// registered functions that the bundled screens never call.
#[cfg(all(feature = "ota", not(target_family = "wasm")))]
#[doc(hidden)]
#[macro_export]
macro_rules! __rnkit_registered_key {
    ($key:expr, $run:expr) => {{
        static RECORD: $crate::__private::api::Record<{ $key.len() }> =
            $crate::__private::api::Record::new(
                match $run {
                    $crate::__private::api::Run::View(_) => b'V',
                    _ => b'A',
                },
                $key,
            );
        RECORD.text()
    }};
}
#[cfg(any(not(feature = "ota"), target_family = "wasm"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __rnkit_registered_key {
    ($key:expr, $run:expr) => {
        $key
    };
}

/// A build that carries the interpreter lists its `#[api]` functions as the
/// program loads, the way a linker runs the constructors of C++. Every other
/// build has nothing to list.
#[cfg(all(not(rnkit_vm_guest), any(feature = "ota", feature = "dev-vm")))]
#[doc(hidden)]
#[macro_export]
macro_rules! __api_register {
    ($key:expr, $run:expr) => {
        #[allow(non_upper_case_globals)]
        const _: () = {
            const RUN: $crate::__private::api::Run = $run;
            static FUNCTION: $crate::__private::api::Function =
                $crate::__private::api::Function::new(
                    $crate::__rnkit_registered_key!($key, RUN),
                    RUN,
                );
            extern "C" fn __rnkit_native() {
                $crate::__private::api::add(&FUNCTION)
            }
            #[used]
            #[cfg_attr(
                any(target_os = "linux", target_os = "android", target_family = "wasm"),
                unsafe(link_section = ".init_array")
            )]
            #[cfg_attr(
                any(target_os = "macos", target_os = "ios"),
                unsafe(link_section = "__DATA,__mod_init_func")
            )]
            #[cfg_attr(windows, unsafe(link_section = ".CRT$XCU"))]
            static LISTED: extern "C" fn() = __rnkit_native;
        };
    };
}
#[cfg(not(all(not(rnkit_vm_guest), any(feature = "ota", feature = "dev-vm"))))]
#[doc(hidden)]
#[macro_export]
macro_rules! __api_register {
    ($key:expr, $run:expr) => {};
}

#[cfg(rnkit_vm_guest)]
#[doc(hidden)]
pub mod vm_app;
#[doc(hidden)]
pub mod __private {
    /// What `#[api]` writes.
    pub mod api {
        #[cfg(all(not(rnkit_vm_guest), any(feature = "dev-vm", feature = "ota")))]
        pub use crate::native_view::build_view;
        #[cfg(rnkit_vm_guest)]
        pub use crate::native_view::request_view;
        #[cfg(all(feature = "ota", not(target_family = "wasm")))]
        pub use rnkit_ota::catalog::Record;
        #[cfg(rnkit_vm_guest)]
        pub use rnkit_task::calls::guest::{later, now};
        #[cfg(not(rnkit_vm_guest))]
        pub use rnkit_task::calls::{Function, Run, add, make_view};
        pub use rnkit_task::calls::{Owned, Wire, decode, encode};
    }

    // Called from the generated, user-editable host on the UI thread.
    // The parameter lives in that crate so only the host depends on its value.
    #[inline]
    pub fn host_entry<V>(build: Option<&'static str>, app: fn() -> V) -> fn() -> V {
        // The interpreter of this build finds the `#[api]` functions of the app.
        #[cfg(all(not(rnkit_vm_guest), any(feature = "ota", feature = "dev-vm")))]
        {
            crate::device::register_host_info();
            crate::device::register_local_date();
            crate::app::register_fact();
            #[cfg(feature = "crash")]
            {
                crate::crash::register_start();
                crate::crash::register_pending();
                crate::crash::register_forget();
            }
            crate::toolbar::register_glass_action();
            crate::toolbar::register_glass_title();
            crate::toolbar::register_thin_material();
            rnkit_task::calls::serve();
        }
        #[cfg(all(feature = "ota", not(target_family = "wasm")))]
        if build.is_none() && option_env!("RNKIT_OTA_CONFIG").is_some() {
            const CONFIG: &str = match option_env!("RNKIT_OTA_CONFIG") {
                Some(text) => text,
                None => "",
            };
            static BUNDLED: rnkit_ota::catalog::Record<{ CONFIG.len() }> =
                rnkit_ota::catalog::Record::new(b'H', CONFIG);
            rnkit_runtime::preview::prepare_on_mount(|| {
                #[cfg(target_os = "android")]
                let dir = rnkit_android::ota_directory();
                #[cfg(not(target_os = "android"))]
                let dir = rnkit_ota::automatic::data_directory();
                rnkit_ota::automatic::prepare(BUNDLED.text(), dir?)
            });
        }
        #[cfg(all(feature = "live", debug_assertions))]
        rnkit_live::host_build(build);
        #[cfg(all(feature = "dev-vm", debug_assertions))]
        if build.is_some() {
            rnkit_vm_embedded::register();
        }
        #[cfg(not(all(feature = "live", debug_assertions)))]
        let _ = build;
        app
    }

    #[cfg(rnkit_vm_guest)]
    pub use super::drawer::enable_mobile_drawer;
    #[cfg(rnkit_vm_guest)]
    pub use super::vm_app;
    #[cfg(any(
        all(feature = "live", debug_assertions),
        all(rnkit_vm_guest, feature = "guest-live")
    ))]
    pub use rnkit_live as live;
    #[cfg(rnkit_vm_guest)]
    pub use rnkit_navigation::guest;
    pub use rnkit_navigation::screen;
    #[cfg(rnkit_vm_guest)]
    pub use rnkit_platform::bars::guest::enable as enable_system_tabs;
    #[cfg(rnkit_vm_guest)]
    pub use rnkit_platform::browser::guest::enable as enable_browser_history;
    #[cfg(rnkit_vm_guest)]
    pub use rnkit_reactive::vm_state;
    #[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
    pub use rnkit_task::process as process_worker;
    pub use rnkit_view::component;
    #[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
    pub use wasm_bindgen;
}

pub use rnkit_list::{
    CellKey, Follow, Grid, GridHandle, GridItems, Items, Keyed, List, ListError, ListHandle, grid,
    list,
};

pub mod app;
mod browser;
#[cfg(feature = "crash")]
pub mod crash;
pub mod device;
#[cfg(feature = "translations")]
pub mod language;
#[cfg(feature = "translations")]
pub use rnkit_macros::translations;
pub mod splash;
#[cfg(not(target_family = "wasm"))]
mod storage;
mod toast;
pub use browser::BrowserHistoryExt;
pub use rnkit_platform::browser::{Address as BrowserAddress, History as BrowserHistory};
pub use rnkit_view::Attributes;
pub use toast::{ToastMotion, Toaster, toaster};
mod drawer;
pub use drawer::{Drawer, DrawerMode, drawer, system_back};
mod bars;
mod haptic;
mod status_bar;
pub use bars::{BarIcon, TabItem, TabScaffold, press_feedback, press_motion, tab_scaffold};
pub use haptic::Haptic;
pub use status_bar::StatusBar;

pub mod prelude {
    #[cfg(feature = "grpc")]
    pub use crate::GrpcError;
    pub use crate::PointerKind::{Mouse, Pen, Touch};
    #[cfg(not(target_family = "wasm"))]
    pub use crate::Service;
    pub use crate::device;
    pub use crate::{
        AccessibilityExt, Align, BrowserAddress, BrowserHistory, BrowserHistoryExt, DecorationExt,
        GradientDirection, LinearGradient, PaddingExt,
    };
    pub use crate::{
        Action, Alignment, Button, ButtonColors, ButtonStyle, Color, Follow, Grid, GridHandle,
        InScrollExt, List, ListError, ListHandle, Model, Native, Navigation, NavigationError,
        Navigator, OverScrollMode, Overlay, Point, PointerEvent, PointerKind, PointerPhase,
        PressState, Progress, Rgba, Screen, ScrollHandle, ScrollMetrics, ScrollView, SheetHeight,
        SizeExt, Slider, Spinner, Stack, State, SurfaceExt, Switch, Text, TextField,
        TextFieldHandle, Updater, View, button, col, component, fit_box, grid, list, modal, model,
        model_by, navigation, on_appear, on_dispose, progress, row, scoped_model_by, screen,
        scroll_view, sheet, slider, spacer, spinner, stack, state, switch, text, text_area,
        text_field, transient_state, updater, view,
    };
    pub use crate::{
        Animatable, Animation, Clip, Curve, MotionTarget, Property, Timeline, Timer, Transition,
        ViewHandle, animatable, animate, timer,
    };
    #[cfg(all(feature = "http", not(rnkit_vm_guest)))]
    pub use crate::{ApiClient, BearerSession};
    #[cfg(feature = "http")]
    pub use crate::{ApiError, TransferDirection, TransferProgress};
    pub use crate::{
        Appearance, Axis, ColorScheme, ColorToken, Conditional, Environment, FoldPosture, Locale,
        Region, SafeArea, Theme, Token, WidthClass, WindowFold, WindowSize, environment,
        switch_view, when,
    };
    pub use crate::{AsyncAction, AsyncState, Resource, async_action, resource};
    pub use crate::{
        BarIcon, Haptic, StatusBar, TabItem, TabScaffold, press_feedback, tab_scaffold,
    };
    pub use crate::{
        Callback, ComputeError, Latest, Task, TaskStatus, callback, compute, latest, sleep, task,
        worker_cancelled,
    };
    #[cfg(feature = "canvas")]
    pub use crate::{Canvas, Drawing, canvas};
    pub use crate::{Checkbox, Picker, checkbox, date_picker, radio, select, time_picker};
    #[allow(deprecated)]
    #[doc(hidden)]
    pub use crate::{Derived, derived, keyed};
    pub use crate::{
        Direction, Gesture, GestureEvent, GestureExt, GestureInput, GesturePhase, GestureSet,
        GestureSignal, IntoGesture, Recognition, Recognizer, double_tap, drag, long_press, pinch,
        prefer, race, rotation, sequence, swipe, tap, together,
    };
    pub use crate::{Drawer, DrawerMode, drawer};
    pub use crate::{FontWeight, TextAlign, TextStyle};
    #[cfg(all(feature = "grpc", not(rnkit_vm_guest)))]
    pub use crate::{GrpcClient, GrpcEndpoint};
    pub use crate::{Image, ImageFit, asset, icon, image};
    pub use crate::{Memo, effect, memo, untracked};
    pub use crate::{NativeEvent, NativeProp, api, native_view, worker};
    pub use crate::{
        OpenWindow, PageVisit, Route, Tabs, TabsHandle, VisitKind, WindowError, WindowHandle,
        link_path, navigation_stack, on_open_url, open_window, route, tabs,
    };
    #[cfg(feature = "query")]
    pub use crate::{Pager, Query, QueryCache, QueryPage, pager};
    #[cfg(all(feature = "websocket", not(rnkit_vm_guest)))]
    pub use crate::{Socket, SocketConnection};
    #[cfg(feature = "websocket")]
    pub use crate::{SocketError, SocketMessage, SocketState};
    pub use crate::{TaskQueue, task_queue};
    pub use crate::{ToastMotion, Toaster, toaster};
    pub use crate::{
        ToolbarAction, ToolbarButton, back_button, bar_material, toolbar_action, toolbar_button,
    };

    /// `with_native`, for the view types of the platform being built for.
    #[cfg(target_os = "android")]
    pub use rnkit_android::NativeExt;
    #[cfg(target_os = "ios")]
    pub use rnkit_ios::NativeExt;
    #[cfg(target_os = "macos")]
    pub use rnkit_macos::NativeExt;
    #[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
    pub use rnkit_web::NativeExt;
    #[cfg(windows)]
    pub use rnkit_windows::NativeExt;
}

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(all(feature = "swift-crypto", any(target_os = "ios", target_os = "macos")))]
pub use rnkit_swift as swift;
#[cfg(all(feature = "swift-sdk", any(target_os = "ios", target_os = "macos")))]
pub use rnkit_swift_sdk as swift_sdk;

#[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
pub mod web;

#[cfg(target_os = "ios")]
pub use rnkit_ios as ios;

#[cfg(target_os = "android")]
pub use rnkit_android as android;

#[cfg(windows)]
pub use rnkit_windows as windows;

pub use rnkit_renderer::commands::{Command, encode};
pub use rnkit_runtime::Connections;
