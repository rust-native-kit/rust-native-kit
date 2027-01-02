//! When the graphics processor worked, for DirectX and Vulkan.
use rnkit_gpu::wgpu;
use std::sync::Arc;
use wgpu::hal::{dx12::Queue as DirectX, vulkan::Queue as Vulkan};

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
impl UpstreamQueue for DirectX {}
impl UpstreamQueue for Vulkan {}

/// Follow the graphics work of one renderer, or stop with None. Only one is
/// followed at a time, the latest. Nothing arrives from a Vulkan device that
/// cannot tell. False for any other kind of device.
pub fn observe_gpu(queue: &wgpu::Queue, observer: Option<(Submitted, Completed)>) -> bool {
    // SAFETY: the guard borrows the live queue for this call only. Nothing is
    // submitted or destroyed.
    if let Some(queue) = unsafe { queue.as_hal::<wgpu::hal::api::Dx12>() } {
        return queue.rnkit_observe_gpu(observer);
    }
    // SAFETY: as above.
    unsafe { queue.as_hal::<wgpu::hal::api::Vulkan>() }
        .is_some_and(|queue| queue.rnkit_observe_gpu(observer))
}
/// Nanoseconds of the clock of those times.
pub fn host_time() -> u64 {
    DirectX::rnkit_host_time()
}
