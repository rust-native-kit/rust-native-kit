//! Native Apple game views and standalone Metal diagnostics.
#![cfg(any(target_os = "macos", target_os = "ios"))]
#![deny(unsafe_op_in_unsafe_fn)]
#[cfg(feature = "view")]
mod view;
#[cfg(feature = "view")]
pub use view::*;
#[cfg(all(feature = "scene", target_os = "ios"))]
mod refresh;
#[cfg(all(feature = "scene", target_os = "ios"))]
pub use refresh::DisplayRequest;
#[cfg(all(any(feature = "scene", feature = "view"), target_os = "ios"))]
mod heat;
#[cfg(all(any(feature = "scene", feature = "view"), target_os = "ios"))]
pub use heat::overheating;
#[cfg(all(feature = "scene", target_os = "ios"))]
mod feel;
#[cfg(all(feature = "scene", target_os = "ios"))]
pub use feel::{Tap, feel};
#[cfg(feature = "pads")]
mod pads;
#[cfg(feature = "pads")]
pub use pads::{Pad, pad_name, read_pads, shake_current, shake_pad};
#[cfg(all(feature = "scene", target_os = "ios"))]
mod scene;
#[cfg(all(feature = "scene", target_os = "ios"))]
pub use scene::adopt_scene;
#[cfg(feature = "present")]
mod present;
#[cfg(all(feature = "present", target_os = "macos"))]
pub use present::windows_hidden;
#[cfg(feature = "present")]
pub use present::{
    Completed, Submitted, follow_passes, gpu_busy, host_time, observe_gpu, observe_presentation,
    power_conditions, take_passes,
};
