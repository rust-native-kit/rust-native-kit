//! The renderer owns the drawable. Callbacks report timestamps or signal a
//! missed final presentation without retaining the native view or render app.
use rnkit_gpu::wgpu;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

/// OS-reported thermal state and low power mode at a capture boundary.
/// These labels describe system pressure, not a temperature or a GPU limit.
pub fn power_conditions() -> (Option<&'static str>, Option<bool>) {
    use objc2_foundation::{NSProcessInfo, NSProcessInfoThermalState as State};
    let info = NSProcessInfo::processInfo();
    let thermal = if objc2::available!(macos = 10.10.3, ios = 11.0) {
        match info.thermalState() {
            State::Nominal => Some("nominal"),
            State::Fair => Some("fair"),
            State::Serious => Some("serious"),
            State::Critical => Some("critical"),
            _ => None,
        }
    } else {
        None
    };
    let low_power = if objc2::available!(macos = 12.0, ios = 9.0) {
        Some(info.isLowPowerModeEnabled())
    } else {
        None
    };
    (thermal, low_power)
}

/// Whether nothing of any window can be seen, because it is covered,
/// minimized or on another space. The system may then slow the display.
/// None outside the main thread.
#[cfg(target_os = "macos")]
pub fn windows_hidden() -> Option<bool> {
    use objc2_app_kit::{NSApplication, NSWindowOcclusionState};
    let main = objc2::MainThreadMarker::new()?;
    let windows = NSApplication::sharedApplication(main).windows();
    Some(
        !windows
            .iter()
            .any(|w| w.occlusionState().contains(NSWindowOcclusionState::Visible)),
    )
}

// A downstream application can use crates.io wgpu-hal instead of RNKit's
// workspace patch. Its texture has no observer. The patched inherent method
// takes precedence; upstream builds report presentation as unavailable.
#[allow(dead_code)]
trait UpstreamTexture {
    fn rnkit_on_presented(&self, _callback: impl Fn(f64) + Send + Sync + 'static) -> bool {
        false
    }
}
impl UpstreamTexture for wgpu::hal::metal::Texture {}
#[allow(dead_code)]
trait UpstreamQueue {
    fn rnkit_observe_gpu(
        &self,
        _observer: Option<(Submitted, Arc<dyn Fn(u64, f64, f64) + Send + Sync>)>,
    ) -> bool {
        false
    }
    fn rnkit_busy(&self) -> Option<f64> {
        None
    }
    fn rnkit_follow_passes(&self, _on: bool) -> bool {
        false
    }
    fn rnkit_take_passes(&self) -> Vec<(String, u64, u64)> {
        Vec::new()
    }
    fn rnkit_on_next_presented(&self, _callback: impl Fn(f64) + Send + Sync + 'static) -> bool {
        false
    }
}
impl UpstreamQueue for wgpu::hal::metal::Queue {}

/// Observe one swapchain image before presentation, or the next one of the
/// queue if none was taken yet. The destination receives Metal host nanoseconds,
/// or zero for a skipped frame. Each index is used once. The callback owns only
/// the bounded array. It never touches a view or world.
pub fn observe_presentation(
    texture: Option<&wgpu::Texture>,
    queue: &wgpu::Queue,
    slots: Arc<[AtomicU64]>,
    index: usize,
) -> bool {
    if index >= slots.len() {
        return false;
    }
    on_presented(texture, queue, move |seconds| {
        if seconds.is_finite() && seconds >= 0. {
            slots[index].store((seconds * 1e9).round() as u64, Ordering::Release);
        }
    })
}

/// Nanoseconds of the clock that Metal uses for execution and presentation.
pub fn host_time() -> u64 {
    (objc2_quartz_core::CACurrentMediaTime() * 1e9) as u64
}
/// The frame that submits right now.
pub type Submitted = Arc<dyn Fn() -> u64 + Send + Sync>;
/// That frame with the start and end of its execution in host nanoseconds.
pub type Completed = Arc<dyn Fn(u64, u64, u64) + Send + Sync>;
/// Follow the graphics work of one renderer, or stop with None. Only one is
/// followed at a time, the latest. False when the system reports no times.
pub fn observe_gpu(queue: &wgpu::Queue, observer: Option<(Submitted, Completed)>) -> bool {
    // SAFETY: the guard borrows the live queue for this call only. Nothing is
    // submitted or destroyed.
    let Some(metal) = (unsafe { queue.as_hal::<wgpu::hal::api::Metal>() }) else {
        return false;
    };
    metal.rnkit_observe_gpu(observer.map(|(submitted, completed)| {
        let seconds: Arc<dyn Fn(u64, f64, f64) + Send + Sync> =
            Arc::new(move |frame, start, end| {
                let ns = |seconds: f64| {
                    if seconds.is_finite() && seconds > 0. {
                        (seconds * 1e9) as u64
                    } else {
                        0
                    }
                };
                completed(frame, ns(start), ns(end));
            });
        (submitted, seconds)
    }))
}

/// Measure every pass of a renderer from now on, or stop. False when the card
/// or the build cannot. It costs a little, so leave it off in a game.
pub fn follow_passes(queue: &wgpu::Queue, on: bool) -> bool {
    // SAFETY: the guard borrows the live queue for this call only. Nothing is
    // submitted or destroyed.
    let metal = unsafe { queue.as_hal::<wgpu::hal::api::Metal>() };
    metal.is_some_and(|metal| metal.rnkit_follow_passes(on))
}
/// Name, start and end of each pass since the last call, in nanoseconds of the
/// card. Wait until its work is done. Passes can overlap.
pub fn take_passes(queue: &wgpu::Queue) -> Vec<(String, u64, u64)> {
    // SAFETY: as above.
    let metal = unsafe { queue.as_hal::<wgpu::hal::api::Metal>() };
    metal.map_or_else(Vec::new, |metal| metal.rnkit_take_passes())
}

/// Seconds that the card has worked for this renderer since the first call.
pub fn gpu_busy(queue: &wgpu::Queue) -> Option<f64> {
    // SAFETY: the guard borrows the live queue for this call only. Nothing is
    // submitted or destroyed.
    unsafe { queue.as_hal::<wgpu::hal::api::Metal>() }?.rnkit_busy()
}

fn on_presented(
    texture: Option<&wgpu::Texture>,
    queue: &wgpu::Queue,
    callback: impl Fn(f64) + Send + Sync + 'static,
) -> bool {
    let Some(texture) = texture else {
        // SAFETY: the guard borrows the live queue for this call only.
        return unsafe { queue.as_hal::<wgpu::hal::api::Metal>() }
            .is_some_and(|queue| queue.rnkit_on_next_presented(callback));
    };
    // SAFETY: the guard borrows the live texture during registration only.
    // No native handle is moved, destroyed or used by the callback.
    let Some(metal) = (unsafe { texture.as_hal::<wgpu::hal::api::Metal>() }) else {
        return false;
    };
    metal.rnkit_on_presented(callback)
}

/// The UI clock can park before Metal reports a dropped drawable. Signal
/// that same clock once, without advancing gameplay or polling every vsync.
#[cfg(feature = "view")]
pub(crate) struct FinalFrame {
    missed: Arc<AtomicU64>,
    _subscription: Option<rnkit_dispatch::Subscription>,
}
#[cfg(feature = "view")]
impl FinalFrame {
    pub fn attach(app: &mut bevy::prelude::App, clock: &rnkit_gpu::FrameControl) -> Option<Self> {
        use bevy::{
            prelude::*,
            render::{Render, RenderApp, RenderSystems, view::window::ExtractedWindow},
            window::PrimaryWindow,
        };
        let render = app.get_sub_app_mut(RenderApp)?;
        let missed = Arc::new(AtomicU64::new(0));
        let subscription = rnkit_dispatch::is_installed().then(|| {
            let pending = missed.clone();
            let clock = clock.clone();
            rnkit_dispatch::Subscription::new(move || Self::consume(&pending, &clock))
        });
        let wake = subscription
            .as_ref()
            .map(rnkit_dispatch::Subscription::waker);
        let signal = missed.clone();
        let timing = clock.clone();
        let observe = move |windows: Query<&ExtractedWindow, With<PrimaryWindow>>,
                            queue: Res<bevy::render::renderer::RenderQueue>| {
            let Some(id) = timing.presentation_to_watch() else {
                return;
            };
            let Ok(window) = windows.single() else { return };
            if window.swap_chain_texture_view.is_none() {
                return;
            }
            let output = window.swap_chain_texture.as_ref().map(|t| &t.texture);
            let pending = signal.clone();
            let wake = wake.clone();
            // Upstream wgpu builds without the observer simply keep their
            // existing demand-driven schedule.
            on_presented(output, &queue, move |time| {
                if time == 0.
                    && pending.fetch_max(id, Ordering::Release) < id
                    && let Some(wake) = &wake
                {
                    wake.wake_by_ref();
                }
            });
        };
        render.add_systems(
            Render,
            observe
                .after(RenderSystems::PrepareViews)
                .before(RenderSystems::Render),
        );
        Some(Self {
            missed,
            _subscription: subscription,
        })
    }

    fn consume(pending: &AtomicU64, clock: &rnkit_gpu::FrameControl) {
        let missed = pending.swap(0, Ordering::AcqRel);
        if missed != 0 {
            clock.retry_presentation(missed);
        }
    }
    // A manually pumped FrameDriver may have no installed UI dispatcher.
    pub fn before_poll(&self, clock: &rnkit_gpu::FrameControl) {
        if self.missed.load(Ordering::Acquire) != 0 {
            Self::consume(&self.missed, clock);
        }
    }
}
