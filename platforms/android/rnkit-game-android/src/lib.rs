//! Embed Bevy in an Android RNKit screen without replacing the host Activity.
#![deny(unsafe_op_in_unsafe_fn)]
#[cfg(all(target_os = "android", feature = "view"))]
mod activity;
#[cfg(all(target_os = "android", feature = "pads"))]
mod pads;
#[cfg(all(target_os = "android", feature = "present"))]
mod present;
#[cfg(all(target_os = "android", feature = "pads"))]
pub use pads::{Pad, Tap, feel, pad_name, read_pads, shake_pad};
#[cfg(target_os = "android")]
mod refresh;
#[cfg(all(target_os = "android", feature = "present"))]
pub use present::{
    Completed, Submitted, host_time, observe_gpu, observe_presentation, thermal_status,
};
#[cfg(target_os = "android")]
pub use refresh::{DisplayRequest, RefreshSupport};
#[cfg(all(target_os = "android", feature = "view"))]
mod surface;
#[cfg(any(
    all(target_os = "android", feature = "view"),
    all(not(target_os = "android"), test)
))]
mod worker;
#[cfg(all(target_os = "android", feature = "view"))]
pub use surface::{GameViewHandle, game_view, game_view_scoped, game_view_with_handle};
