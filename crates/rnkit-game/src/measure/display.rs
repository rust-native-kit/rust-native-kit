//! Report primary-window presentations from Metal or Vulkan. The processor can be
//! several updates ahead of the compositor, so never mark the current update
//! based on a callback that happened to arrive during this update.
use super::Sampling;
use crate::inspect::{DisplayFrame, DisplayTrace, MAX_SAMPLES, PresentationSource};
use bevy::{
    prelude::*,
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderSystems, view::window::ExtractedWindow,
    },
    window::PrimaryWindow,
};
#[cfg(target_os = "android")]
use rnkit_game_android as platform;
#[cfg(not(target_os = "android"))]
use rnkit_game_apple as platform;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

const UNAVAILABLE: u64 = u64::MAX;
const PENDING: u64 = u64::MAX - 1;

#[derive(Clone)]
pub(super) struct Slots(Arc<[AtomicU64]>);

#[derive(Resource)]
struct Probe {
    slots: Slots,
    frame: Option<usize>,
    last: Option<usize>,
}

pub(super) fn attach(app: &mut App, frames: usize) -> Option<Slots> {
    let render = app.get_sub_app_mut(RenderApp)?;
    let slots = Slots(
        (0..frames.clamp(1, MAX_SAMPLES))
            .map(|_| AtomicU64::new(UNAVAILABLE))
            .collect(),
    );
    render
        .insert_resource(Probe {
            slots: slots.clone(),
            frame: None,
            last: None,
        })
        .add_systems(ExtractSchedule, extract)
        .add_systems(
            Render,
            observe
                .after(RenderSystems::PrepareViews)
                .before(RenderSystems::Render),
        );
    Some(slots)
}

fn extract(source: Extract<Res<Sampling>>, probe: Option<ResMut<Probe>>, mut commands: Commands) {
    let Some(mut probe) = probe else {
        return;
    };
    if source.finished {
        commands.remove_resource::<Probe>();
        return;
    }
    let frame = source.trace.frames.len().checked_sub(1);
    probe.frame = if frame != probe.last { frame } else { None };
    probe.last = frame;
}

fn observe(
    #[cfg(target_os = "android")] device: Res<bevy::render::renderer::RenderDevice>,
    #[cfg(not(target_os = "android"))] queue: Res<bevy::render::renderer::RenderQueue>,
    probe: Option<Res<Probe>>,
    windows: Query<&ExtractedWindow, With<PrimaryWindow>>,
) {
    #[cfg(target_os = "android")]
    if !device
        .features()
        .contains(rnkit_gpu::wgpu::Features::VULKAN_GOOGLE_DISPLAY_TIMING)
    {
        return;
    }
    let Some(probe) = probe else {
        return;
    };
    let Some(n) = probe.frame else {
        return;
    };
    let slots = &probe.slots.0;
    let Some(slot) = slots.get(n) else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let output = window.swap_chain_texture.as_ref().map(|t| &t.texture);
    // On iOS the picture of the display is taken after the drawing.
    if output.is_none() && (cfg!(target_os = "android") || window.swap_chain_texture_view.is_none())
    {
        return;
    }
    if slot
        .compare_exchange(UNAVAILABLE, PENDING, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    #[cfg(target_os = "android")]
    let observed = output.is_some_and(|t| platform::observe_presentation(t, slots.clone(), n));
    #[cfg(not(target_os = "android"))]
    let observed = platform::observe_presentation(output, &queue, slots.clone(), n);
    if !observed {
        slot.store(UNAVAILABLE, Ordering::Release);
    }
}

impl Slots {
    pub(super) fn waiting(&self, elapsed: std::time::Duration) -> bool {
        if elapsed >= std::time::Duration::from_millis(250) {
            return false;
        }
        let mut seen = false;
        let mut missing = false;
        for slot in self.0.iter().rev().take(64) {
            match slot.load(Ordering::Acquire) {
                PENDING => return true,
                UNAVAILABLE => missing = true,
                _ => seen = true,
            }
        }
        // Unsupported backends do not need a quarter-second drain period.
        missing && (seen || elapsed < std::time::Duration::from_millis(34))
    }
    /// Host time of the earliest picture, the origin of the snapshot.
    pub(super) fn first(&self) -> Option<u64> {
        let times = self.0.iter().map(|t| t.load(Ordering::Acquire));
        times.filter(|t| *t > 0 && *t < PENDING).min()
    }
    pub(super) fn snapshot(&self) -> Option<DisplayTrace> {
        // Take one non-blocking snapshot. A callback may arrive while another
        // slot is read. No absolute host-clock value is written to disk.
        let raw = self
            .0
            .iter()
            .map(|t| t.load(Ordering::Acquire))
            .collect::<Vec<_>>();
        if raw.iter().all(|&v| v == UNAVAILABLE) {
            return None;
        }
        let origin = raw
            .iter()
            .copied()
            .filter(|t| *t > 0 && *t < PENDING)
            .min()
            .unwrap_or_default();
        let frames = raw
            .into_iter()
            .map(|t| match t {
                UNAVAILABLE => DisplayFrame::Unavailable,
                PENDING => DisplayFrame::Pending,
                0 => DisplayFrame::Skipped,
                v => DisplayFrame::Presented(v - origin),
            })
            .collect();
        Some(DisplayTrace {
            #[cfg(not(target_os = "android"))]
            source: PresentationSource::MetalDrawable,
            #[cfg(target_os = "android")]
            source: PresentationSource::VulkanGoogle,
            frames,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn final_presentations_have_a_bounded_nonblocking_drain() {
        let slots = Slots([UNAVAILABLE; 3].into_iter().map(AtomicU64::new).collect());
        let elapsed = std::time::Duration::from_millis;
        assert!(slots.waiting(elapsed(0)));
        assert!(!slots.waiting(elapsed(35)));
        slots.0[0].store(11, Ordering::Release);
        slots.0[1].store(0, Ordering::Release);
        slots.0[2].store(PENDING, Ordering::Release);
        assert!(slots.waiting(elapsed(80)));
        assert!(!slots.waiting(elapsed(250)));
        slots.0[2].store(13, Ordering::Release);
        assert!(!slots.waiting(elapsed(80)));
    }
    #[test]
    fn releasing_a_probe_does_not_relabel_pending_frames() {
        let slots = Slots(
            [UNAVAILABLE, PENDING, 0, 888, 900]
                .into_iter()
                .map(AtomicU64::new)
                .collect(),
        );
        let snap = slots.snapshot().unwrap();
        slots.0[1].store(820, Ordering::Release);
        use DisplayFrame::*;
        assert_eq!(
            snap.frames,
            vec![Unavailable, Pending, Skipped, Presented(0), Presented(12)]
        );
        let none = Slots([UNAVAILABLE; 3].into_iter().map(AtomicU64::new).collect());
        assert!(none.snapshot().is_none());
    }
}
