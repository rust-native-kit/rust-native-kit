//! Shared logical-to-physical mapping and access to the renderer's device.
pub mod viewport;
#[cfg(feature = "native-window")]
mod window;
#[cfg(feature = "render")]
pub use bevy::render::renderer::{RenderDevice, RenderQueue};
pub use viewport::{GameViewport, ViewFit};
#[cfg(feature = "render")]
pub use wgpu;
#[cfg(feature = "native-window")]
pub use window::resize_native_window;
/// Ranchu crashes in vk_common_SetDebugUtilsObjectNameEXT for some emulated
/// Vulkan objects. Keep validation but skip driver debug labels.
#[cfg(all(target_os = "android", feature = "render"))]
pub fn android_renderer() -> bevy::render::RenderPlugin {
    use bevy::render::{
        RenderPlugin,
        settings::{InstanceFlags, WgpuSettings},
    };
    let mut gpu = WgpuSettings::default();
    gpu.instance_flags.remove(InstanceFlags::DEBUG);
    gpu.instance_flags.insert(InstanceFlags::DISCARD_HAL_LABELS);
    RenderPlugin {
        render_creation: gpu.into(),
        ..Default::default()
    }
}

#[cfg(feature = "render")]
mod image_target;
#[cfg(feature = "render")]
pub use image_target::NativeImageTarget;

mod frame;
pub use frame::{FrameControl, FrameStats, RenderMode};
