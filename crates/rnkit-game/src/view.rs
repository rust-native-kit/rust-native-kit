//! A regular RNKit view with typed, per-mount communication.
use crate::{GameHandle, GameScene, SceneRunner, bridge::Link, scene::DeliveryError};
use bevy::app::App;
use rust_native::{Attributes, Native, Node, SizeExt, View};
use std::sync::{Arc, OnceLock};

type Setup = Arc<dyn Fn(&mut App) + Send + Sync>;
/// A native view owned by a screen. All ordinary RNKit sizing, accessibility
/// and layout modifiers apply. Property updates keep the current world.
#[must_use]
pub struct GameView<S: GameScene> {
    native: Native,
    handle: GameHandle<S::Command>,
    link: Arc<Link<S>>,
    setup: Vec<Setup>,
    installed: Arc<OnceLock<Vec<Setup>>>,
}
impl<S: GameScene> GameView<S> {
    /// Select the sample count for the built-in 2D camera before startup.
    #[cfg(feature = "2d")]
    pub fn canvas_samples(self, samples: crate::CanvasSamples) -> Self {
        self.configure(move |app| {
            app.insert_resource(samples);
        })
    }
    pub fn render_mode(self, mode: rnkit_gpu::RenderMode) -> Self {
        self.handle.set_render_mode(mode);
        self
    }
    /// Follows this view across remounts. Use handle.pinned() for replies
    /// tied to the current instance, e.g. a save or a network response.
    pub fn handle(&self) -> GameHandle<S::Command> {
        self.handle.clone()
    }

    /// Configure the ECS app once per mount, in registration order, after
    /// the scene is installed and before plugins finish. Never runs on resize.
    pub fn configure(mut self, setup: impl Fn(&mut App) + Send + Sync + 'static) -> Self {
        self.setup.push(Arc::new(setup));
        self
    }

    /// Drain one bounded queue on the UI thread. Only the generation ID is
    /// passed through RNKit's callback, so game events need no serialization.
    pub fn on_event(self, mut receive: impl FnMut(S::Event) + 'static) -> Self {
        let inbox = self.link.queue.clone();
        let queued = Arc::downgrade(&inbox);
        let mut batch = Vec::new();
        let wake = rust_native::callback(move |generation: u64| {
            if let Some(events) = queued.upgrade() {
                events.deliver(generation, &mut batch, &mut receive);
            }
        });
        let installed = self.link.events.set(Arc::new(move |id, event| {
            if wake.is_closed() {
                return Err(DeliveryError::Closed(event));
            }
            if inbox.put(id, event)? {
                wake.call(id);
            }
            Ok(())
        }));
        assert!(
            installed.is_ok(),
            "register one game event receiver per view"
        );
        self
    }
}
impl<S: GameScene> SizeExt for GameView<S> {
    fn attributes(&mut self) -> &mut Attributes {
        self.native.attributes()
    }
}
impl<S: GameScene> View for GameView<S> {
    fn into_node(self) -> Node {
        let _ = self.installed.set(self.setup);
        self.native.into_node()
    }
}

/// Build a fresh scene for each native mount. The native display clock
/// drives the same fixed-step game as SceneRunner::run.
pub fn game_view<S: GameScene>(make: impl Fn() -> S + Send + Sync + 'static) -> GameView<S> {
    build(Arc::default(), move || Ok(make()), |_, _| {})
}

/// Build a fallible scene on each native mount. If loading fails, no game
/// systems, audio or configuration callbacks run. The failed mount is
/// parked and its commands are closed. The UI owner receives the message
/// unless the view was already disposed or replaced. Handle the error by
/// showing a recovery action or replacing the view.
pub fn try_game_view<S: GameScene, E: std::fmt::Display>(
    make: impl Fn() -> Result<S, E> + Send + Sync + 'static,
    mut failed: impl FnMut(String) + 'static,
) -> GameView<S> {
    let link = Arc::new(Link::<S>::default());
    let weak = Arc::downgrade(&link);
    let report = rust_native::callback(move |(generation, error): (u64, String)| {
        if weak.upgrade().is_some_and(|link| link.latest(generation)) {
            failed(error);
        }
    });
    build(
        link,
        move || make().map_err(|e| e.to_string()),
        move |id, error| {
            report.call((id, error));
        },
    )
}

fn build<S: GameScene>(
    link: Arc<Link<S>>,
    make: impl Fn() -> Result<S, String> + Send + Sync + 'static,
    failed: impl Fn(u64, String) + Send + Sync + 'static,
) -> GameView<S> {
    let failed = Arc::new(failed);
    let handle = link.handle();
    let installed = Arc::new(OnceLock::<Vec<Setup>>::new());
    let configure = installed.clone();
    let route = link.clone();
    let make = Arc::new(make);
    let prepare = move || {
        let mount = route.open();
        let cleanup = mount.clone();
        let make = make.clone();
        let failed = failed.clone();
        let configure = configure.clone();
        let install = move |app: &mut App| {
            if !mount.active() {
                return;
            }
            let scene = match make() {
                Ok(scene) if mount.active() => scene,
                Ok(_) => return,
                Err(error) => {
                    mount.close();
                    // Keep the requested render mode in the link so a later
                    // remount can recover without inheriting this pause.
                    app.insert_resource(rnkit_gpu::FrameControl::new(
                        rnkit_gpu::RenderMode::Paused,
                    ));
                    failed(mount.id, error);
                    return;
                }
            };
            // Before the game, which may choose differently.
            crate::host::use_single_threaded_schedules(app);
            // GameScene::install and GameView::configure must see the same
            // audio services as the standalone host before they add a bank.
            #[cfg(feature = "audio")]
            crate::audio::prepare_view(app, mount.timing.pause_signal());
            SceneRunner::bind(scene, mount.clone()).mount(app);
            #[cfg(any(feature = "2d", feature = "3d"))]
            crate::cover_until_ready(app);
            mount.install_keyboard(app);
            if let Some(list) = configure.get() {
                for setup in list {
                    setup(app);
                }
            }
            #[cfg(any(feature = "2d", feature = "3d"))]
            crate::demand::attach(app);
        };
        (install, move || cleanup.close())
    };
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    let native = crate::apple::game_view_scoped(
        move |app| {
            let (install, retire) = prepare();
            install(app);
            retire
        },
        |_| {},
    );
    #[cfg(windows)]
    let native = crate::windows::game_view_scoped(move |app| {
        let (install, retire) = prepare();
        install(app);
        retire
    });
    #[cfg(target_os = "android")]
    let native =
        crate::android::game_view_scoped(&crate::android::GameViewHandle::default(), move || {
            let (install, retire) = prepare();
            (
                move |app: &mut App, _: &std::path::Path| install(app),
                retire,
            )
        });
    GameView {
        native,
        handle,
        link,
        setup: vec![],
        installed,
    }
}
