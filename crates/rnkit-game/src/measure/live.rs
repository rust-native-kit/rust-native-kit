//! Optional rolling measurements for editor and in-game tools.
//! No GPU timestamp, frame readback or file I/O is performed here.
use super::{Controls, Frame, Game, Profile, Session, Stage, Trace, us};
use crate::{FrameControl, inspect::FrameWindow};
use bevy::{prelude::*, window::PrimaryWindow};
use std::time::Instant;

/// Order a Last observer after this set to see the latest completed frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, SystemSet)]
pub struct ProfileReady;

/// Attach to the same App as the game. A rolling recording has bounded storage.
/// Read snapshot() outside the frame loop or at UI cadence; call interrupt()
/// before intentionally parking a view if its input epoch does not change.
#[derive(Resource)]
pub struct LiveProfiler {
    history: FrameWindow,
    profile: Profile,
    frame: Frame,
    phase: Instant,
    first: Instant,
    previous: Option<Instant>,
    press: Option<Instant>,
    discarded: u64,
    epoch: Option<u64>,
}
impl Default for LiveProfiler {
    fn default() -> Self {
        Self::new(240)
    }
}
impl LiveProfiler {
    pub fn new(capacity: usize) -> Self {
        let now = Instant::now();
        Self {
            history: FrameWindow::new(capacity),
            profile: Profile {
                os: std::env::consts::OS.into(),
                arch: std::env::consts::ARCH.into(),
                workload: "live".into(),
                ..Default::default()
            },
            frame: Frame::default(),
            phase: now,
            first: now,
            previous: None,
            press: None,
            discarded: 0,
            epoch: None,
        }
    }
    /// Attaches only once. The game must have a Session and host Controls.
    pub fn attach<G: Game>(self, app: &mut App) {
        if app.world().contains_resource::<Self>() {
            return;
        }
        app.insert_resource(self)
            .add_systems(First, begin)
            .add_systems(
                Update,
                (
                    start::<G>.after(Stage::Input).before(Stage::Simulate),
                    simulated::<G>.after(Stage::Simulate).before(Stage::Present),
                    presented.after(Stage::Present),
                ),
            )
            .add_systems(Last, finish::<G>.in_set(ProfileReady));
    }
    pub fn frames(&self) -> &FrameWindow {
        &self.history
    }
    pub fn interrupt(&mut self) {
        self.previous = None;
        self.press = None;
        self.history.interrupt();
    }
    pub fn clear(&mut self) {
        self.interrupt();
        self.history.clear();
    }
    /// This target is a comparison budget only. It does not change clocks.
    pub fn snapshot(&self, name: impl Into<String>, target_hz: u32) -> Trace {
        let mut profile = self.profile.clone();
        profile.name = name.into();
        profile.target_hz = target_hz.max(1);
        self.history.snapshot(profile)
    }
}
fn begin(mut live: ResMut<LiveProfiler>, clock: Option<Res<FrameControl>>) {
    let now = Instant::now();
    let epoch = clock.as_deref().map(FrameControl::input_epoch);
    if live.epoch != epoch {
        live.interrupt();
        live.epoch = epoch;
    }
    let interval = live
        .previous
        .replace(now)
        .map_or(0, |t| us(now.saturating_duration_since(t)));
    live.first = now;
    live.frame = Frame {
        interval,
        ..Default::default()
    };
}
fn start<G: Game>(
    mut live: ResMut<LiveProfiler>,
    controls: Res<Controls>,
    session: Res<Session<G>>,
) {
    let now = Instant::now();
    if controls.pressed.is_some()
        || controls.input.action
        || controls.input.secondary
        || controls.input.reset
    {
        live.press.get_or_insert(now);
    }
    live.profile.simulation_hz = Some(session.tick_rate().hz());
    live.frame.tick = session.ticks;
    live.phase = now;
}
fn simulated<G: Game>(mut live: ResMut<LiveProfiler>, session: Res<Session<G>>) {
    let now = Instant::now();
    let steps = session.ticks.saturating_sub(live.frame.tick) as u32;
    live.frame.simulation = us(now.duration_since(live.phase));
    live.frame.steps = steps;
    if steps > 0 {
        live.frame.input_to_tick = live.press.take().map(|t| us(now.duration_since(t)));
    }
    let lost = us(session.discarded_time());
    live.frame.dropped = lost.saturating_sub(live.discarded);
    live.discarded = lost;
    live.frame.tick = session.ticks;
    live.phase = now;
}
fn presented(mut live: ResMut<LiveProfiler>) {
    live.frame.presentation = us(live.phase.elapsed());
}
fn finish<G: Game>(
    mut live: ResMut<LiveProfiler>,
    session: Res<Session<G>>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    if session.paused() || session.ticks == 0 {
        live.interrupt();
        return;
    }
    let mut frame = live.frame;
    frame.main = us(live.first.elapsed());
    if let Ok(w) = windows.single() {
        let pixels = [w.physical_width(), w.physical_height()];
        if live.profile.pixels != pixels {
            // Comparing two captures assumes that all their samples have the
            // advertised size. This also discards the interval spent resizing.
            live.history.clear();
            live.profile.pixels = pixels;
        }
    }
    live.history.record(frame);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Example;
    impl Game for Example {
        fn tick(&mut self, _: crate::Input) {}
    }
    #[test]
    fn captures_resumes_and_counts_real_steps_without_a_gpu() {
        let mut app = App::new();
        app.insert_resource(Session::new(Example))
            .init_resource::<Controls>()
            .configure_sets(
                Update,
                (Stage::Input, Stage::Simulate, Stage::Present).chain(),
            )
            .add_systems(
                Update,
                (|mut session: ResMut<Session<Example>>| {
                    if !session.paused() {
                        session.step(crate::Input::default());
                    }
                })
                .in_set(Stage::Simulate),
            );
        LiveProfiler::new(3).attach::<Example>(&mut app);
        LiveProfiler::default().attach::<Example>(&mut app);
        for _ in 0..5 {
            app.update();
        }
        let snap = app.world().resource::<LiveProfiler>().snapshot("run", 120);
        assert_eq!(
            (snap.profile.simulation_hz, snap.profile.target_hz),
            (Some(60), 120)
        );
        assert_eq!(
            snap.frames
                .iter()
                .map(|f| (f.tick, f.steps))
                .collect::<Vec<_>>(),
            [(3, 1), (4, 1), (5, 1)]
        );
        app.world_mut()
            .resource_mut::<Session<Example>>()
            .pause(true);
        app.update();
        app.world_mut()
            .resource_mut::<Session<Example>>()
            .pause(false);
        app.update();
        let mut profiler = app.world_mut().resource_mut::<LiveProfiler>();
        let last = profiler.frames().latest().unwrap();
        assert_eq!((last.tick, last.number, last.interval), (6, 5, 0));
        profiler.clear();
        assert!(profiler.frames().is_empty());
    }

    #[test]
    fn resizing_starts_a_new_set_of_intervals_at_the_reported_size() {
        let mut app = App::new();
        app.insert_resource(Session::new(Example))
            .init_resource::<Controls>();
        app.world_mut()
            .resource_mut::<Session<Example>>()
            .step(crate::Input::default());
        let id = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        LiveProfiler::default().attach::<Example>(&mut app);
        app.update();
        app.update();
        assert_eq!(app.world().resource::<LiveProfiler>().frames().len(), 2);
        app.world_mut()
            .entity_mut(id)
            .get_mut::<Window>()
            .unwrap()
            .resolution
            .set_physical_resolution(910, 539);
        app.update();
        let snap = app.world().resource::<LiveProfiler>().snapshot("live", 120);
        assert_eq!(snap.profile.pixels, [910, 539]);
        assert_eq!(snap.frames.len(), 1);
        assert_eq!(snap.frames[0].interval, 0);
    }
}
