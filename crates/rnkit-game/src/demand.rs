//! Keep a demand-driven view rendering while Bevy's asynchronous pipeline
//! compiler needs more render schedules. A broken shader must not spin forever.
use crate::{FrameControl, RenderMode};
use std::time::{Duration, Instant};

#[derive(Default)]
struct PipelineWatch {
    since: Option<Instant>,
}
impl PipelineWatch {
    const LIMIT: Duration = Duration::from_secs(15);
    fn update(&mut self, clock: &FrameControl, waiting: bool, now: Instant) {
        if clock.mode() != RenderMode::OnDemand {
            self.since = None;
            return;
        }
        if waiting {
            let start = *self.since.get_or_insert(now);
            if now.saturating_duration_since(start) < Self::LIMIT {
                clock.warm_up(1);
            }
        } else if self.since.take().is_some() {
            // Give the first ready material and any dependent pass a chance
            // to present. A settled window returns to its parked native clock.
            clock.warm_up(2);
        }
    }
}

#[cfg(all(
    feature = "native",
    any(feature = "2d", feature = "3d"),
    any(target_os = "macos", target_os = "ios", target_os = "android", windows)
))]
pub(super) fn attach(app: &mut bevy::app::App) {
    use bevy::{
        prelude::*,
        render::{Render, RenderApp, RenderSystems, render_resource::PipelineCache},
    };
    let clock = app.world().resource::<FrameControl>().clone();
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render.add_systems(
        Render,
        (move |cache: Res<PipelineCache>, mut state: Local<PipelineWatch>| {
            let pending = cache.waiting_pipelines().next().is_some();
            if pending || state.since.is_some() {
                state.update(&clock, pending, Instant::now());
            }
        })
        .in_set(RenderSystems::Cleanup),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slow_and_later_pipeline_work_resumes_and_parks_again() {
        let clock = FrameControl::new(RenderMode::OnDemand);
        let mut state = PipelineWatch::default();
        let start = Instant::now();
        clock.warm_up(12);
        let time = |i: u64| start + Duration::from_millis(i * 8);
        for i in 0..90 {
            assert!(clock.poll(time(i)).is_some());
            state.update(&clock, true, time(i));
        }
        assert!(clock.poll(time(90)).is_some());
        state.update(&clock, false, time(90));
        assert!(clock.poll(time(91)).is_some());
        assert!(clock.poll(time(92)).is_some());
        assert!(clock.poll(time(93)).is_none());
        clock.request();
        assert!(clock.poll(time(100)).is_some());
        state.update(&clock, true, time(100));
        assert!(clock.poll(time(101)).is_some());
    }
    #[test]
    fn a_missing_shader_and_a_paused_view_cannot_force_continuous_frames() {
        let clock = FrameControl::new(RenderMode::OnDemand);
        let start = Instant::now();
        let mut state = PipelineWatch::default();
        assert!(clock.poll(start).is_some());
        state.update(&clock, true, start);
        let end = start + PipelineWatch::LIMIT;
        assert!(clock.poll(end).is_some());
        state.update(&clock, true, end);
        assert!(clock.poll(end + Duration::from_millis(10)).is_none());
        clock.set_mode(RenderMode::Paused);
        state.update(&clock, true, end);
        assert!(clock.poll(end + Duration::from_secs(1)).is_none());
        assert!(state.since.is_none());
    }
}
