//! Non-blocking frame observations on Android Vulkan devices.
use rnkit_gpu::wgpu;
use std::sync::{Arc, atomic::AtomicU64};

/// Query only at capture boundaries. Older NDKs and devices without thermal
/// service support produce no sample. There is no persistent listener.
pub fn thermal_status() -> Option<&'static str> {
    use libloading::Library;
    use std::ffi::{c_int, c_void};
    type Acquire = unsafe extern "C" fn() -> *mut c_void;
    type Read = unsafe extern "C" fn(*mut c_void) -> c_int;
    type Release = unsafe extern "C" fn(*mut c_void);
    // SAFETY: these signatures are the NDK android/thermal.h API 30 ABI.
    // Resolve all three symbols before acquiring a non-null manager. Release
    // that same reference exactly once before the library goes out of scope.
    let state = unsafe {
        let android = Library::new("libandroid.so").ok()?;
        let acquire = android.get::<Acquire>(b"AThermal_acquireManager\0").ok()?;
        let read = android
            .get::<Read>(b"AThermal_getCurrentThermalStatus\0")
            .ok()?;
        let release = android.get::<Release>(b"AThermal_releaseManager\0").ok()?;
        let manager = std::ptr::NonNull::new(acquire())?;
        let result = read(manager.as_ptr());
        release(manager.as_ptr());
        result
    };
    match state {
        0 => Some("none"),
        1 => Some("light"),
        2 => Some("moderate"),
        3 => Some("severe"),
        4 => Some("critical"),
        5 => Some("emergency"),
        6 => Some("shutdown"),
        _ => None,
    }
}

// Third-party hosts may resolve an unpatched upstream HAL.
#[allow(dead_code)]
trait UpstreamTexture {
    fn rnkit_on_presented(&self, _slots: Arc<[AtomicU64]>, _index: usize) -> bool {
        false
    }
}
impl UpstreamTexture for wgpu::hal::vulkan::Texture {}

/// Register one bounded slot on the current surface texture. Before calling,
/// verify that VULKAN_GOOGLE_DISPLAY_TIMING is enabled on the render device.
pub fn observe_presentation(
    texture: &wgpu::Texture,
    slots: Arc<[AtomicU64]>,
    index: usize,
) -> bool {
    if index >= slots.len() {
        return false;
    }
    // SAFETY: only register an observer on the live borrowed texture. No
    // native handle leaves the guard. The swapchain handles its own query.
    let Some(vk) = (unsafe { texture.as_hal::<wgpu::hal::api::Vulkan>() }) else {
        return false;
    };
    vk.rnkit_on_presented(slots, index)
}

/// The frame that submits right now.
pub type Submitted = Arc<dyn Fn() -> u64 + Send + Sync>;
/// That frame with the start and end of its execution in host nanoseconds.
pub type Completed = Arc<dyn Fn(u64, u64, u64) + Send + Sync>;

// A downstream application can use crates.io wgpu-hal instead of RNKit's
// patch. The patched inherent methods take precedence over these.
#[allow(dead_code)]
trait UpstreamQueue {
    fn rnkit_observe_gpu(&self, _observer: Option<(Submitted, Completed)>) -> bool {
        false
    }
    fn rnkit_host_time() -> u64 {
        0
    }
}
impl UpstreamQueue for wgpu::hal::vulkan::Queue {}

/// Follow the graphics work of one renderer, or stop with None. Only one is
/// followed at a time, the latest. Nothing arrives from a device that cannot
/// tell.
pub fn observe_gpu(queue: &wgpu::Queue, observer: Option<(Submitted, Completed)>) -> bool {
    // SAFETY: the guard borrows the live queue for this call only. Nothing is
    // submitted or destroyed.
    unsafe { queue.as_hal::<wgpu::hal::api::Vulkan>() }
        .is_some_and(|queue| queue.rnkit_observe_gpu(observer))
}
/// Nanoseconds of the clock of those times.
pub fn host_time() -> u64 {
    wgpu::hal::vulkan::Queue::rnkit_host_time()
}
