//! Optional bridge from render-thread pipeline initialization to the game
//! clock. It never blocks the render thread or waits on a device fence.
use bevy::prelude::*;
use std::{
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};

#[derive(Default)]
struct Samples {
    first: OnceLock<Instant>,
    cover: OnceLock<Instant>,
    ready: OnceLock<Instant>,
    failed: OnceLock<Instant>,
    content: std::sync::atomic::AtomicBool,
    loaders: std::sync::atomic::AtomicUsize,
}
#[derive(Resource, Clone)]
pub struct RendererStartup {
    samples: Arc<Samples>,
    gate: Option<Gate>,
}
#[derive(Clone, Copy)]
struct Gate {
    start: Instant,
    timeout: Duration,
    show_on_ready: bool,
    show_loading: bool,
}
/// A pending startup task. The final owner releases its slot on completion,
/// error or cancellation. Each source has an independent lifetime.
#[must_use = "Keep the ticket until the initial asset set is installed"]
pub struct LoadingTicket(Arc<Samples>);
impl Drop for LoadingTicket {
    fn drop(&mut self) {
        self.0
            .loaders
            .fetch_sub(1, std::sync::atomic::Ordering::Release);
    }
}
impl RendererStartup {
    /// Hold pipeline settling while a loader installs its first asset set.
    /// This composes with other loaders and the legacy loading(bool) gate.
    pub fn begin_loading(&self) -> LoadingTicket {
        self.samples
            .loaders
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        LoadingTicket(self.samples.clone())
    }
    /// First observed end of the render schedule. This is a CPU marker, not
    /// a display timestamp and not a claim of GPU completion.
    pub fn first_render(&self) -> Option<Instant> {
        self.samples.first.get().copied()
    }
    /// Host time immediately after submitting the optional loading screen.
    /// This does not include GPU completion or compositor latency.
    pub fn loading_submitted(&self) -> Option<Instant> {
        self.samples.cover.get().copied()
    }
    #[cfg(any(feature = "2d", feature = "3d"))]
    pub(crate) fn mark_loading(&self) {
        self.samples.cover.get_or_init(Instant::now);
    }
    #[cfg(any(feature = "2d", feature = "3d"))]
    pub(crate) fn expect_loading(&mut self) {
        if let Some(gate) = &mut self.gate {
            gate.show_loading = true;
        }
    }
    /// Two successive end-of-render observations with at least one pipeline
    /// and no remaining work. Runtime loading can queue more pipelines later.
    pub fn pipelines_ready(&self) -> Option<Instant> {
        self.samples.ready.get().copied()
    }
    pub fn timed_out(&self) -> bool {
        self.samples.failed.get().is_some()
    }
    /// Prevent settling while the initial set of assets is being installed.
    /// Called before the first update. Does not reset completed measurements.
    pub fn loading(&self, value: bool) {
        self.samples
            .content
            .store(value, std::sync::atomic::Ordering::Release);
    }
    pub fn is_loading(&self) -> bool {
        self.samples
            .content
            .load(std::sync::atomic::Ordering::Acquire)
            || self
                .samples
                .loaders
                .load(std::sync::atomic::Ordering::Acquire)
                != 0
    }
    pub fn blocks_simulation(&self) -> bool {
        self.gate.is_some()
    }
}

/// Observe without pausing simulation. No measurement work is installed
/// unless an app opts into startup measurement or warm-up.
#[cfg(any(feature = "2d", feature = "3d"))]
pub fn observe_renderer(app: &mut App) -> bool {
    use bevy::render::{Render, RenderApp, RenderSystems};
    if app.world().contains_resource::<RendererStartup>() {
        return true;
    }
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return false;
    };
    let mark = RendererStartup {
        samples: Arc::default(),
        gate: None,
    };
    render
        .insert_resource(mark.clone())
        .add_systems(Render, observe.in_set(RenderSystems::Cleanup));
    app.insert_resource(mark).add_systems(First, release);
    true
}

/// Keep drawing the initial state until the current shader set finishes
/// compiling. The host advances normally on timeout and exposes the failure.
/// For desktop windows constructed with visible=false, pass show_on_ready.
/// With loading_screen, reveal the window at the first render attempt, even
/// on compositors that withhold drawables for hidden windows. The game clock
/// stays paused. Without a cover, reveal the first ready game frame.
/// Embedded views should use their owning UI's loading feedback instead.
#[cfg(any(feature = "2d", feature = "3d"))]
pub fn warm_up(app: &mut App, timeout: Duration, show_on_ready: bool) -> bool {
    if !observe_renderer(app) {
        return false;
    }
    app.world_mut().resource_mut::<RendererStartup>().gate = Some(Gate {
        start: Instant::now(),
        timeout,
        show_on_ready,
        show_loading: false,
    });
    true
}
#[derive(Default)]
struct Settling {
    count: usize,
    stable: usize,
}
impl Settling {
    fn sample(&mut self, count: usize, pending: bool) -> bool {
        if pending || count == 0 {
            self.stable = 0;
        } else if count != self.count {
            self.stable = 1;
        } else {
            self.stable += 1;
        }
        self.count = count;
        self.stable >= 2
    }
}
#[cfg(any(feature = "2d", feature = "3d"))]
fn observe(
    mark: Res<RendererStartup>,
    cache: Res<bevy::render::render_resource::PipelineCache>,
    screen: Option<Res<super::curtain::LoadingScreen>>,
    mut stable: Local<Settling>,
) {
    use bevy::render::render_resource::CachedPipelineState;
    if mark.pipelines_ready().is_some() || mark.timed_out() {
        return;
    }
    mark.samples.first.get_or_init(Instant::now);
    let pending = mark.is_loading()
        || (screen.is_some() && mark.loading_submitted().is_none())
        || cache.waiting_pipelines().next().is_some()
        || cache
            .pipelines()
            .any(|p| !matches!(p.state, CachedPipelineState::Ok(_)));
    if stable.sample(cache.pipelines().count(), pending) {
        mark.samples.ready.get_or_init(Instant::now);
    }
}
#[cfg(any(feature = "2d", feature = "3d"))]
fn release(
    mut mark: ResMut<RendererStartup>,
    mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
) {
    let Some(gate) = mark.gate else {
        return;
    };
    if mark.pipelines_ready().is_none() {
        if gate.start.elapsed() < gate.timeout {
            // Metal can withhold the first drawable until the window is visible.
            let reveal = mark.loading_submitted().is_some()
                || (gate.show_loading && mark.first_render().is_some());
            if gate.show_on_ready
                && reveal
                && let Ok(mut window) = windows.single_mut()
            {
                if !window.visible {
                    window.visible = true;
                }
                // Only reveal once. Do not override a later user hide.
                mark.gate = Some(Gate {
                    show_on_ready: false,
                    ..gate
                });
            }
            return;
        }
        mark.samples.failed.get_or_init(Instant::now);
        warn!(
            "Pipeline warm-up exceeded {:?}, starting simulation",
            gate.timeout
        );
    }
    if gate.show_on_ready
        && let Ok(mut window) = windows.single_mut()
    {
        window.visible = true;
    }
    mark.gate = None;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_loaders_cannot_release_one_another() {
        let app = RendererStartup {
            samples: Arc::default(),
            gate: None,
        };
        let render = app.clone();
        assert!(!render.is_loading());
        let image = app.begin_loading();
        let model = app.begin_loading();
        drop(image);
        assert!(render.is_loading());
        app.loading(true);
        drop(model);
        assert!(render.is_loading());
        app.loading(false);
        assert!(!render.is_loading());
        let last = app.begin_loading();
        app.loading(false);
        assert!(render.is_loading());
        drop(last);
        assert!(!render.is_loading());
    }
    #[cfg(any(feature = "2d", feature = "3d"))]
    #[test]
    fn reveal_loading_without_releasing_simulation_or_reopening_the_window() {
        use bevy::window::PrimaryWindow;
        let mut app = App::new();
        let id = app
            .world_mut()
            .spawn((
                Window {
                    visible: false,
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        let samples = Arc::new(Samples::default());
        app.insert_resource(RendererStartup {
            samples: samples.clone(),
            gate: Some(Gate {
                start: Instant::now(),
                timeout: Duration::from_secs(10),
                show_on_ready: true,
                show_loading: false,
            }),
        })
        .add_systems(First, release);
        app.update();
        assert!(!app.world().get::<Window>(id).unwrap().visible);
        app.world().resource::<RendererStartup>().mark_loading();
        app.update();
        assert!(app.world().get::<Window>(id).unwrap().visible);
        assert!(
            app.world()
                .resource::<RendererStartup>()
                .blocks_simulation()
        );
        app.world_mut().get_mut::<Window>(id).unwrap().visible = false;
        samples.ready.set(Instant::now()).unwrap();
        app.update();
        assert!(
            !app.world()
                .resource::<RendererStartup>()
                .blocks_simulation()
        );
        assert!(!app.world().get::<Window>(id).unwrap().visible);
    }
    #[cfg(any(feature = "2d", feature = "3d"))]
    #[test]
    fn a_cover_can_obtain_its_first_drawable_without_releasing_gameplay() {
        use bevy::window::PrimaryWindow;
        let mut app = App::new();
        let id = app
            .world_mut()
            .spawn((
                Window {
                    visible: false,
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        let samples = Arc::new(Samples::default());
        let mut startup = RendererStartup {
            samples: samples.clone(),
            gate: Some(Gate {
                start: Instant::now(),
                timeout: Duration::from_secs(10),
                show_on_ready: true,
                show_loading: false,
            }),
        };
        samples.first.set(Instant::now()).unwrap();
        app.insert_resource(startup.clone())
            .add_systems(First, release);
        app.update();
        assert!(!app.world().get::<Window>(id).unwrap().visible);
        startup.expect_loading();
        app.insert_resource(startup);
        app.update();
        assert!(app.world().get::<Window>(id).unwrap().visible);
        assert!(
            app.world()
                .resource::<RendererStartup>()
                .blocks_simulation()
        );
        app.world_mut().get_mut::<Window>(id).unwrap().visible = false;
        app.world().resource::<RendererStartup>().mark_loading();
        app.update();
        assert!(!app.world().get::<Window>(id).unwrap().visible);
    }
    #[test]
    fn empty_cache_and_late_jobs_do_not_release_early() {
        let mut state = Settling::default();
        for (count, busy) in [
            (0, false),
            (0, false),
            (1, true),
            (1, false),
            (3, false),
            (3, true),
            (3, false),
        ] {
            assert!(!state.sample(count, busy));
        }
        assert!(state.sample(3, false));
    }
}
