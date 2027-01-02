//! Per-view diagnostics, optional and never part of frame scheduling.
use bevy::{ecs as bevy_ecs, prelude::Resource};
use std::time::Instant;
use windows_dxgi::Win32::Graphics::Dxgi::{DXGI_FRAME_STATISTICS, IDXGISwapChain2};

/// Register with `app.init_resource::<PresentationStats>()` at mount to poll
/// DXGI after each successful submit. No history or swap chain reference is
/// retained. On the next update, `latest` describes the previous present.
/// The compositor may still be displaying an earlier image.
#[derive(Resource, Default, Debug)]
pub struct PresentationStats {
    /// Absent until the first query or while the chain is unavailable.
    pub latest: Option<PresentationSample>,
}

#[derive(Debug, Clone, Copy)]
pub struct PresentationSample {
    /// Swap chain configuration number, local to this view. Start a new
    /// series on a change, a disjoint query, a reset or a remount.
    pub generation: u64,
    /// CPU observation time. This is not a display timestamp.
    pub observed_at: Instant,
    /// GetLastPresentCount or the native HRESULT.
    pub submitted: Result<u32, i32>,
    /// Most recently displayed frame or the native HRESULT. A successful
    /// query can return the same frame repeatedly or skip observations.
    pub displayed: Result<DisplayedFrame, i32>,
}

/// Raw counters from DXGI_FRAME_STATISTICS. Zeroes before the first valid
/// observation carry no timing information. Counter values may wrap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayedFrame {
    pub present_count: u32,
    pub present_refresh_count: u32,
    pub sync_refresh_count: u32,
    /// QueryPerformanceCounter ticks for the sync refresh sample.
    pub sync_qpc_time: i64,
}

impl PresentationStats {
    pub(crate) fn poll(&mut self, chain: Option<&IDXGISwapChain2>, generation: u64) {
        self.latest = chain.map(|chain| {
            // SAFETY: The composition chain belongs to the calling UI thread.
            // No back buffer is acquired. All outputs are copied by value.
            let submitted = unsafe { chain.GetLastPresentCount() }.map_err(|e| e.code().0);
            let mut raw = DXGI_FRAME_STATISTICS::default();
            // SAFETY: A writable, initialized statistics struct outlives this
            // synchronous call. No data is interpreted on failure.
            let displayed = unsafe { chain.GetFrameStatistics(&mut raw) }
                .map(|()| DisplayedFrame {
                    present_count: raw.PresentCount,
                    present_refresh_count: raw.PresentRefreshCount,
                    sync_refresh_count: raw.SyncRefreshCount,
                    sync_qpc_time: raw.SyncQPCTime,
                })
                .map_err(|e| e.code().0);
            PresentationSample {
                generation,
                observed_at: Instant::now(),
                submitted,
                displayed,
            }
        });
    }
}
