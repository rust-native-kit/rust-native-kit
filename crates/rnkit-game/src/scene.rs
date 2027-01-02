//! One game type for deterministic tests, native screens and a standalone app.
mod recording;
mod replay;
pub use crate::bridge::GameHandle;
#[cfg(test)]
use crate::bridge::Inbox;
use crate::bridge::{Link, Mount};
use crate::{
    Game, Input, Session,
    input::{Actions, Contact, PointerBuffer, PointerEvent, PointerStats},
};
use bevy::prelude::*;
pub use recording::RecordingStatus;
use std::sync::{
    Arc,
    atomic::{AtomicU8, Ordering::Relaxed},
};

pub use crate::curtain::Curtain;
#[cfg(all(feature = "3d", feature = "window"))]
pub use crate::host::DirectSceneDrawing;
pub use crate::instantiate::{ComponentRegistry, SceneInstance, SceneNode, SceneRecipe};
pub use crate::levels::Levels;
pub use crate::playback::{
    AnimationEvent, BrainEvent, CharacterState, ColliderGeometry, Collision, ContactPoint,
    FloorPath, FloorPathError, FloorPathState, FloorPathStats, FloorSurface, NodeVisible,
    PatrolIntent, PoseLayer, Primitive, RenderNode, SceneAmbient2D, SceneAnimator, SceneBody,
    SceneBodyStats, SceneBrain, SceneCharacter, SceneCollisionMesh, SceneCollisions, SceneDecal,
    SceneDrawDistance, SceneEmitter, SceneEnvironment, SceneInput, SceneJoint, SceneLight,
    SceneLight2D, SceneLink, SceneModel, SceneParticleStats, ScenePatrol, ScenePicture,
    ScenePlayer, SceneProbe, SceneReach, SceneScatter, SceneSprite, SceneSurface, SceneTerrain,
    SceneTileMap, SceneTileStats, SceneTween, SceneVehicle, SceneWater, SceneWaypoint, SceneWidget,
    Shape, Surface, TilePath, TilePathError, TilePathState, TilePathStats, Velocity, WheelState,
};
pub use crate::scene_frame::SceneFrame;
#[cfg(feature = "2d")]
pub use crate::scene_lens::TileDrawStats;
pub use crate::scene_lens::{SceneCamera, SceneLens, TileProjection};
#[cfg(all(feature = "3d", feature = "window"))]
pub use crate::scene_render::{
    ModelDetail, SceneLighting, SceneQuality, SceneResolution, SceneScale, SceneSource,
    install_scene_renderer,
};
pub use crate::scene_sound::{
    DuckBy, ReverbZone, SceneReverb, SceneSoundZone, SoundAsset, SoundBus, SoundGroup,
    SoundListener, SoundSettings, SoundSource, SoundZone,
};
#[cfg(feature = "audio")]
pub use crate::scene_sound::{SceneSounds, SoundRay};
pub use rnkit_game_scene::{
    Ambient2D, AnimatorCondition, AnimatorEvent, AnimatorGraph, AnimatorMix, AnimatorPart,
    AnimatorRepeat, AnimatorState, AnimatorTest, AnimatorTransition, AssetId, Body, BodyKind,
    BodyShape, BodySpace, Brain, BrainLine, BrainOp, BrainStep, BrainTest, ChangeStyle, Character,
    CharacterControl, CharacterMode, CharacterView, Collider, CollisionMesh, ComponentCatalog,
    ComponentSpec, ConflictPolicy, CutLine, CutStep, Cutscene, Decal3D, DrawDistance, Drive, Ease,
    Edit, Environment, ExitTrigger, FieldKind, FieldSpec, FloorNavigation, Hierarchy,
    HistoryBudget, Instance, Joint, JointKind, LevelExit, Light2D, Light3D, LightKind, LinkKind,
    LocalTransform, Model3D, ModelAsset, ModelBounds, ModelClip, ModelInfo, ModelPlayback,
    ModelScene, ModelSelection, NavigationLink, Node, NodeId, Patrol, PatrolDrive, Picture, Prefab,
    PrefabChanges, PrefabLink, PrefabRevision, Preserve, Probe3D, ProbeDetail, Puppet, PuppetClip,
    Reach, ReachKind, Scatter3D, SceneChange, SceneDocument, SceneError, SceneHistory,
    ScenePhysicsSummary, SceneResult, Sculpt, Smoothing, Spatial, Sprite2D, SpriteImage,
    SpritePlayback, SupportIssue, Surface3D, TalkStart, Talker, Terrain, TerrainLayer,
    TerrainPatch, TileArchive, TileArchiveBuilder, TileChunk, TileEdge, TileGrid, TileLoadStats,
    TileMap2D, TileNavigation, TileRect, TileRoute, TileSheet, TileStream, TileStyle, TileWindow,
    Tone, Tween, TweenRepeat, Value, Vehicle, Water3D, Waypoint, asset_reference, json,
};

/// Sampling for the built-in 2D canvas. Set before Startup. A 2D overlay
/// shares a composited surface with the scene and always uses one sample.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum CanvasSamples {
    Single,
    #[default]
    Four,
}
impl CanvasSamples {
    pub const fn count(self) -> u32 {
        match self {
            Self::Single => 1,
            Self::Four => 4,
        }
    }
    pub const fn from_count(n: u32) -> Option<Self> {
        match n {
            1 => Some(Self::Single),
            4 => Some(Self::Four),
            _ => None,
        }
    }
}

/// The 2D camera can have a different render target *format* from the 3D
/// camera (e.g. when bloom enables HDR). Loading its scratch attachment then
/// accumulates last frame's HUD. Clear the scratch color to transparent on
/// every frame and composite its premultiplied result onto the final image.
#[cfg(all(feature = "window", feature = "2d"))]
pub fn overlay_camera(order: isize) -> Camera {
    use bevy::{camera::CameraOutputMode, render::render_resource::BlendState};
    Camera {
        order,
        clear_color: ClearColorConfig::Custom(Color::NONE),
        output_mode: CameraOutputMode::Write {
            blend_state: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            clear_color: ClearColorConfig::None,
        },
        ..default()
    }
}
/// The game can be simulated without a window. Commands originate in the host,
/// and emitted events always travel back to the owner of this particular scene.
pub trait GameScene: Send + Sync + Sized + 'static {
    type Command: Send + Sync + 'static;
    type Event: Send + 'static;
    /// Bound each direction independently. A stalled UI or paused game must
    /// never turn into an unbounded grow-only queue.
    const QUEUE_LIMIT: usize = 1024;
    /// Maximum number of ordered pointer samples or taps between simulation ticks. Must be positive.
    const POINTER_LIMIT: usize = PointerBuffer::DEFAULT_LIMIT;
    /// Fixed gameplay and physics frequency. Does not cap screen refresh.
    const TICK_RATE: crate::TickRate = crate::TickRate::HZ_60;
    fn update(&mut self, ctx: &mut GameContext<'_, Self>);
    /// Optional project measurements sampled by Studio's live profiler.
    /// Keep this read-only and inexpensive. See [crate::inspect::Counters::LIMIT].
    fn counters(&self, _values: &mut crate::inspect::Counters) {}
    /// React even on a display frame with no fixed tick. Coordinates in the
    /// scene, input events and drawing always cover the entire view.
    fn viewport_changed(&mut self, _size: Vec2, _insets: crate::ui::Insets) {}

    /// Register GameTick systems, physics and resources shared by the
    /// window, native view and headless server. Never touches the GPU.
    fn install_simulation(_app: &mut App) {}

    /// Prepare a single bank once per interactive mount. Prefer preloaded clips.
    /// Leave it empty for a silent scene or if installing your own output.
    /// Headless simulation never calls this hook.
    #[cfg(feature = "audio")]
    fn prepare_audio(&mut self, _bank: &mut crate::audio::SoundBank) -> std::io::Result<()> {
        Ok(())
    }
    /// Maximum number of voices for the automatic bank, clamped to 1..=256.
    #[cfg(feature = "audio")]
    const VOICE_LIMIT: usize = 32;

    /// Hide the mouse and keep it in the window, for a view that the mouse
    /// turns. Begins with a click into the game. Escape gives it back.
    fn captures_cursor(&self) -> bool {
        false
    }
    /// Called once between simulation and presentation, including frames
    /// with zero ticks. Use only to sample visual state such as ScenePlayer.
    fn prepare_frame(&mut self, _frame: FrameTime) {}

    /// Override for a game that supplies its own cameras and ECS presentation.
    const CANVAS: bool = true;
    /// Composite Draw2D after a user-installed 3D camera without erasing it.
    const OVERLAY: bool = false;
    #[cfg(feature = "2d")]
    fn draw(&self, _draw: &mut crate::sprites::Draw2D) {}
    /// Override for interpolated painting. Only presentation should consume
    /// the interpolant. Logic and damage stay on the simulation clock.
    #[cfg(feature = "2d")]
    fn present(&self, draw: &mut crate::sprites::Draw2D, _frame: FrameTime) {
        self.draw(draw);
    }
    /// Add ECS systems for assets, physics or presentation. The scene has
    /// already been registered as Session<SceneRunner<Self>> at this point.
    #[cfg(feature = "window")]
    fn install(_app: &mut App) {}
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct FrameTime {
    pub rate: crate::TickRate,
    pub insets: crate::ui::Insets,
    pub tick: u64,
    pub alpha: f32,
}
impl FrameTime {
    pub fn between<T>(self, last: T, current: T) -> T
    where
        T: Copy
            + std::ops::Sub<Output = T>
            + std::ops::Mul<f32, Output = T>
            + std::ops::Add<Output = T>,
    {
        last + (current - last) * self.alpha
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeliveryError<T> {
    Closed(T),
    Full(T),
}
impl<T> DeliveryError<T> {
    pub fn into_inner(self) -> T {
        match self {
            Self::Closed(v) | Self::Full(v) => v,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueueStats {
    pub pending: usize,
    pub capacity: usize,
    pub rejected: u64,
}

pub struct GameContext<'a, S: GameScene> {
    pub input: Input,
    device_input: Option<Input>,
    direction_pointer: Option<u64>,
    pub actions: Actions,
    pub pointers: &'a [PointerEvent],
    /// Pressure between the previous and current simulation ticks.
    pub pointer_stats: PointerStats,
    /// Clear drag or touch capture before processing the new events after a
    /// suspension, a surface change or an input overflow.
    pub resumed: bool,
    /// Logical coordinates in the same space as Draw2D, in arrival order.
    pub taps: &'a [Vec2],
    pub size: Vec2,
    pub insets: crate::ui::Insets,
    /// The mouse belongs to the game and only looks around. See
    /// [`GameScene::captures_cursor`].
    pub cursor_captured: bool,
    pub tick: u64,
    pub commands: std::vec::Drain<'a, S::Command>,
    mount: &'a Mount<S>,
    feel: &'a AtomicU8,
    #[cfg(feature = "audio")]
    audio: &'a SceneAudio,
}
#[cfg(feature = "audio")]
#[derive(Default)]
struct SceneAudio {
    control: Option<crate::audio::Audio>,
    error: Option<Box<str>>,
}
impl<S: GameScene> GameContext<'_, S> {
    /// Read after forwarding pointer events to a HUD. An explicit stick
    /// replaces automatic drag and tap zones, even while hidden or after
    /// capture is cancelled. Other HUDs only consume the pointers they claim.
    /// Independent keyboard and controller inputs work in both modes.
    pub fn input_after_ui(&self, ui: &crate::ui::WidgetTree) -> Input {
        let Some(direct) = self.device_input else {
            return self.input;
        };
        if ui.is_empty() {
            return self.input;
        }
        let mut filtered = self.input;
        if ui.has_stick() {
            // Never add a new edge after the session has drained it.
            filtered.direction = direct.direction;
            filtered.action &= direct.action;
            filtered.secondary &= direct.secondary;
            return filtered;
        }
        if self.direction_pointer.is_some_and(|id| ui.claimed(id)) {
            filtered.direction = direct.direction;
        }
        if filtered.action || filtered.secondary {
            let mut allowed = direct;
            for p in self.pointers {
                if p.phase == Contact::Down && !ui.claimed(p.id) {
                    allowed.tap(p.position / self.size);
                }
            }
            filtered.action &= allowed.action;
            filtered.secondary &= allowed.secondary;
        }
        filtered
    }

    /// Control this mount's sound output. Silent scenes and headless sessions
    /// do not acquire a device.
    #[cfg(feature = "audio")]
    pub fn audio(&self) -> Option<&crate::audio::Audio> {
        self.audio.control.as_ref()
    }
    /// A failure preparing the bank does not stop the game.
    #[cfg(feature = "audio")]
    pub fn audio_error(&self) -> Option<&str> {
        self.audio.error.as_deref()
    }
    /// Queue a sound on this mount without reaching into the ECS world.
    #[cfg(feature = "audio")]
    pub fn play(
        &self,
        request: crate::audio::Play,
    ) -> Result<crate::audio::Voice, crate::audio::AudioError> {
        self.audio()
            .ok_or(crate::audio::AudioError::Offline)?
            .play(request)
    }
    /// Let the player feel something in the hand. Several in one picture give
    /// the strongest. A phone follows its own setting for vibration.
    pub fn feel(&self, feel: crate::ui::Feel) {
        self.feel.fetch_max(feel as u8, Relaxed);
    }
    pub fn tick_rate(&self) -> crate::TickRate {
        S::TICK_RATE
    }
    pub fn delta(&self) -> f32 {
        S::TICK_RATE.delta()
    }
    pub fn seconds(&self) -> f64 {
        self.tick as f64 / S::TICK_RATE.hz() as f64
    }
    /// Best-effort notification. Use try_emit for events that need an acknowledgement.
    pub fn emit(&self, event: S::Event) {
        if let Err(DeliveryError::Full(_)) = self.try_emit(event) {
            eprintln!("RNKit game event queue is full");
        }
    }
    pub fn try_emit(&self, event: S::Event) -> Result<(), DeliveryError<S::Event>> {
        self.mount.emit(event)
    }
    /// Limited to the current mount. Useful for IO and other background work.
    pub fn handle(&self) -> GameHandle<S::Command> {
        self.mount.handle()
    }
}

/// A scene and its transient input. A Session controls the fixed clock.
pub struct SceneRunner<S: GameScene> {
    pub scene: S,
    mount: Arc<Mount<S>>,
    /// The strongest `Feel` that has not been played yet.
    feel: AtomicU8,
    #[cfg(feature = "audio")]
    audio: SceneAudio,
    commands: Vec<S::Command>,
    taps: Vec<Vec2>,
    pointers: PointerBuffer,
    replay: Option<Box<replay::Replay>>,
    recording: Option<Box<recording::Recorder>>,
    actions: Actions,
    device_input: Option<Input>,
    direction_pointer: Option<u64>,
    resumed: bool,
    size: Vec2,
    insets: crate::ui::Insets,
    cursor_captured: bool,
    tick: u64,
}
impl<S: GameScene> SceneRunner<S> {
    pub fn new(scene: S) -> Self {
        Self::bind(scene, Arc::new(Link::default()).open())
    }
    pub(crate) fn bind(scene: S, mount: Arc<Mount<S>>) -> Self {
        Self {
            scene,
            mount,
            feel: AtomicU8::new(0),
            #[cfg(feature = "audio")]
            audio: SceneAudio::default(),
            commands: Vec::new(),
            taps: Vec::new(),
            pointers: PointerBuffer::new(S::POINTER_LIMIT),
            replay: None,
            recording: None,
            actions: Actions::default(),
            device_input: None,
            direction_pointer: None,
            resumed: false,
            size: Vec2::ZERO,
            insets: Default::default(),
            cursor_captured: false,
            tick: 0,
        }
    }
    pub fn handle(&self) -> GameHandle<S::Command> {
        self.mount.handle()
    }
    /// What `GameContext::feel` was asked for since the last call. The window
    /// does this for every picture.
    pub fn take_feel(&self) -> crate::ui::Feel {
        crate::ui::Feel::ALL[self.feel.swap(0, Relaxed) as usize]
    }
    pub fn on_event(self, send: impl Fn(S::Event) + Send + Sync + 'static) -> Self {
        let installed = self.mount.link.events.set(Arc::new(move |_, value| {
            send(value);
            Ok(())
        }));
        assert!(installed.is_ok(), "register one event receiver per scene");
        self
    }
    pub fn resize(&mut self, size: Vec2) {
        self.viewport(size, Default::default());
    }
    /// Returns false if the view is empty or the safe rectangle is invalid.
    pub fn viewport(&mut self, size: Vec2, insets: crate::ui::Insets) -> bool {
        if crate::ui::Hud::new(size, insets, 1.).is_none() {
            return false;
        }
        if self.size != size || self.insets != insets {
            self.size = size;
            self.insets = insets;
            self.scene.viewport_changed(size, insets);
        }
        true
    }
    pub fn sample(&mut self, actions: Actions) {
        self.actions.buffer(actions);
    }
    #[cfg(any(feature = "window", test))]
    fn devices(&mut self, sample: Option<Input>, pointer: Option<u64>) {
        self.direction_pointer = pointer;
        self.device_input = sample.map(|mut input| {
            if let Some(old) = self.device_input {
                input.action |= old.action;
                input.secondary |= old.secondary;
                input.reset |= old.reset;
            }
            input
        });
    }
    pub fn pointer(&mut self, event: PointerEvent) {
        let before = self.pointers.stats().resets;
        if event.phase == Contact::Down && self.taps.len() == S::POINTER_LIMIT {
            self.pointers.cancel();
        }
        let retained = self.pointers.push(event);
        if self.pointers.stats().resets != before {
            self.taps.clear();
            self.resumed = true;
        }
        if retained && event.phase == Contact::Down {
            self.tap(event.position);
        }
    }
    pub fn tap(&mut self, point: Vec2) {
        if point.cmpge(Vec2::ZERO).all() && point.cmplt(self.size).all() {
            if self.taps.len() == S::POINTER_LIMIT {
                self.taps.clear();
                self.pointers.cancel();
                self.resumed = true;
            }
            self.taps.push(point);
        }
    }
    pub fn session(self) -> Session<Self> {
        Session::new(self)
    }
    pub fn simulation(self) -> crate::Simulation<Self> {
        crate::Simulation::new(self).configure(S::install_simulation)
    }

    #[cfg(feature = "window")]
    pub fn mount(self, app: &mut App) {
        use crate::host::{self, Stage};
        app.insert_resource(self.mount.timing.clone())
            .init_resource::<crate::ActionMap>();
        #[cfg(any(feature = "2d", feature = "3d"))]
        app.insert_resource(crate::measure::ReadCounters::<Self> {
            read: |game, values| {
                game.scene.counters(values);
                game.input_report().cloned()
            },
            start: Some(Self::capture_input),
        });
        host::mount(app, self).add_systems(Update, collect::<S>.in_set(Stage::Input));
        app.add_systems(
            Update,
            prepare_frame::<S>
                .after(Stage::Simulate)
                .before(Stage::Present),
        );
        app.add_systems(Update, capture_cursor::<S>.before(Stage::Input));
        app.add_systems(
            Update,
            (|session: Res<Session<Self>>, mut felt: MessageWriter<host::Felt>| {
                let feel = session.game.take_feel();
                if feel != crate::ui::Feel::None {
                    felt.write(host::Felt(feel));
                }
            })
            .after(Stage::Simulate),
        );
        #[cfg(feature = "2d")]
        if S::CANVAS {
            app.init_resource::<CanvasSamples>()
                .add_systems(
                    Startup,
                    |mut commands: Commands, samples: Res<CanvasSamples>| {
                        if S::OVERLAY {
                            commands.spawn((Camera2d, overlay_camera(1), Msaa::Off));
                        } else {
                            commands.spawn((Camera2d, Msaa::from_samples(samples.count())));
                        }
                    },
                )
                .add_systems(Update, draw::<S>.in_set(Stage::Present));
            if !app.is_plugin_added::<crate::sprites::LightingPlugin>() {
                app.add_plugins(crate::sprites::LightingPlugin);
            }
            app.configure_sets(
                Update,
                crate::sprites::LightingSystems.after(Stage::Present),
            );
        }
        S::install_simulation(app);
        #[cfg(feature = "audio")]
        configure_audio::<S>(app);
        S::install(app);
    }

    #[cfg(feature = "window")]
    pub fn run(self, title: &str) -> AppExit {
        let mut app = crate::host::window(title);
        self.mount(&mut app);
        app.run()
    }
}
#[cfg(all(feature = "window", feature = "audio"))]
fn configure_audio<S: GameScene>(app: &mut App) {
    use crate::audio::{self, SoundBank};
    let mut bank = SoundBank::default();
    let prepared = app
        .world_mut()
        .resource_mut::<Session<SceneRunner<S>>>()
        .game
        .scene
        .prepare_audio(&mut bank);
    let prepared = prepared.and_then(|()| {
        if !bank.is_empty() {
            audio::install(app, bank, S::VOICE_LIMIT)?;
        }
        Ok(())
    });
    if let Err(error) = prepared {
        eprintln!("RNKit audio setup failed: {error}");
        app.world_mut()
            .resource_mut::<Session<SceneRunner<S>>>()
            .game
            .audio
            .error = Some(error.to_string().into_boxed_str());
    }
    // All scene and native configure hooks have run by the time PreStartup
    // executes. Clone only the lightweight controller, once per mount.
    app.add_systems(
        PreStartup,
        |mut session: ResMut<Session<SceneRunner<S>>>, output: Option<Res<audio::Audio>>| {
            session.game.audio.control = output.as_deref().cloned();
        },
    );
}

impl<S: GameScene> Game for SceneRunner<S> {
    fn tick_rate(&self) -> crate::TickRate {
        S::TICK_RATE
    }
    fn cancel_input(&mut self) {
        self.actions = Actions::default();
        self.device_input = None;
        self.direction_pointer = None;
        self.taps.clear();
        self.pointers.clear();
        self.resumed = true;
    }
    fn tick(&mut self, input: Input) {
        if !self.mount.active() {
            return;
        }
        let input = self.sample_input(input);
        if let Some(mut recorder) = self.recording.take() {
            recorder.sample(self, input);
            self.recording = Some(recorder);
        }
        self.mount.take(&mut self.commands);
        self.scene.update(&mut GameContext {
            input,
            device_input: self.device_input,
            direction_pointer: self.direction_pointer,
            actions: self.actions,
            pointers: self.pointers.events(),
            pointer_stats: self.pointers.stats(),
            resumed: self.resumed,
            taps: &self.taps,
            size: self.size,
            insets: self.insets,
            cursor_captured: self.cursor_captured,
            tick: self.tick,
            commands: self.commands.drain(..),
            mount: &self.mount,
            feel: &self.feel,
            #[cfg(feature = "audio")]
            audio: &self.audio,
        });
        self.taps.clear();
        self.pointers.clear();
        self.actions.finish_tick();
        if let Some(direct) = &mut self.device_input {
            direct.action = false;
            direct.secondary = false;
            direct.reset = false;
        }
        self.resumed = false;
        self.tick += 1;
    }
}

#[cfg(feature = "window")]
fn collect<S: GameScene>(
    mut session: ResMut<Session<SceneRunner<S>>>,
    controls: Res<crate::host::Controls>,
    startup: Option<Res<crate::host::RendererStartup>>,
    devices: crate::controls::ActionDevices,
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    let game = &mut session.game;
    let Ok(view) = window.single() else {
        game.cancel_input();
        return;
    };
    let valid = game.viewport(view.size(), controls.insets);
    if !valid
        || controls.paused
        || controls.suspended
        || startup.is_some_and(|r| r.blocks_simulation())
    {
        game.cancel_input();
        return;
    }
    game.sample(devices.read());
    game.devices(controls.device_input, controls.direction_pointer);
    for pointer in &controls.pointers {
        use bevy::input::touch::TouchPhase;
        let phase = match pointer.phase {
            TouchPhase::Started => Contact::Down,
            TouchPhase::Moved => Contact::Move,
            TouchPhase::Ended => Contact::Up,
            TouchPhase::Canceled => Contact::Cancel,
        };
        game.pointer(PointerEvent {
            id: pointer.id,
            position: pointer.uv * game.size,
            phase,
        });
    }
}

#[cfg(feature = "window")]
fn capture_cursor<S: GameScene>(
    mut session: ResMut<Session<SceneRunner<S>>>,
    mut windows: Query<
        (&Window, &mut bevy::window::CursorOptions),
        With<bevy::window::PrimaryWindow>,
    >,
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
) {
    use bevy::window::CursorGrabMode;
    let Ok((window, mut cursor)) = windows.single_mut() else {
        return;
    };
    let wanted = session.game.scene.captures_cursor() && window.focused;
    let given_back = keys.is_some_and(|keys| keys.just_pressed(KeyCode::Escape));
    let clicked = buttons.is_some_and(|buttons| buttons.just_pressed(MouseButton::Left));
    let captured = session.game.cursor_captured;
    let now = wanted && !given_back && (captured || clicked);
    if now == captured {
        return;
    }
    session.game.cursor_captured = now;
    cursor.visible = !now;
    cursor.grab_mode = if now {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
}

#[cfg(feature = "window")]
fn prepare_frame<S: GameScene>(mut session: ResMut<Session<SceneRunner<S>>>) {
    let frame = FrameTime {
        rate: S::TICK_RATE,
        insets: session.game.insets,
        tick: session.ticks,
        alpha: session.display_alpha(),
    };
    session.game.scene.prepare_frame(frame);
}

#[cfg(all(feature = "2d", feature = "window"))]
fn draw<S: GameScene>(
    clear: Option<Res<crate::measure::ClearCanvas>>,
    session: Res<Session<SceneRunner<S>>>,
    mut layer: Local<crate::sprites::DrawingLayer>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut images: ResMut<Assets<Image>>,
    bank: Option<Res<crate::assets::ImageBank>>,
    sprites: Option<Res<crate::sprites::SpriteImages>>,
    mut lighting: ResMut<crate::sprites::Lighting>,
) {
    let runner = &session.game;
    let frame = FrameTime {
        rate: S::TICK_RATE,
        insets: runner.insets,
        tick: session.ticks,
        alpha: session.display_alpha(),
    };
    layer.draw(runner.size, |draw| {
        if clear.is_some() {
            draw.clear(Color::srgb_u8(24, 30, 44));
        } else {
            runner.scene.present(draw, frame);
        }
    });
    lighting.submit(layer.illumination());
    layer.show_with_images(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
        bank.as_deref(),
        sprites.as_deref(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Farm(u32);

    use crate::ui::{Hud, Widget, WidgetNode, WidgetTree};
    struct HudProbe {
        ui: WidgetTree,
        seen: Input,
    }
    impl GameScene for HudProbe {
        type Command = ();
        type Event = ();
        fn update(&mut self, ctx: &mut GameContext<Self>) {
            self.ui.begin_tick();
            self.ui
                .layout(Hud::new(ctx.size, ctx.insets, 1.).unwrap())
                .unwrap();
            for &p in ctx.pointers {
                self.ui.pointer(p);
            }
            self.seen = ctx.input_after_ui(&self.ui);
        }
    }
    #[test]
    fn explicit_touch_controls_replace_implicit_zones_even_after_rotation() {
        let mut game = SceneRunner::new(HudProbe {
            ui: WidgetTree::new([WidgetNode::new(1, Widget::stick())]).unwrap(),
            seen: Input::default(),
        });
        assert!(game.scene.ui.has_stick());
        game.resize(Vec2::new(800., 400.));
        let drag = Input {
            direction: Vec2::X,
            ..Default::default()
        };
        game.devices(Some(Input::default()), Some(7));
        game.pointer(PointerEvent {
            id: 7,
            phase: Contact::Down,
            position: Vec2::new(120., 326.),
        });
        game.tick(drag);
        assert!(game.scene.ui.captured(7));
        assert_eq!(game.scene.seen, Input::default());

        game.resize(Vec2::new(400., 800.));
        game.tick(drag);
        assert!(!game.scene.ui.captured(7));
        assert_eq!(game.scene.seen, Input::default());
        game.scene.ui.set_visible(1, false).unwrap();
        let key = Input {
            action: true,
            direction: Vec2::NEG_Y,
            ..Default::default()
        };
        game.devices(Some(key), Some(7));
        game.pointer(PointerEvent {
            id: 8,
            phase: Contact::Down,
            position: Vec2::new(360., 770.),
        });
        game.tick(Input {
            action: true,
            secondary: true,
            ..drag
        });
        assert_eq!(game.scene.seen, key);
        game.tick(drag);
        assert_eq!(
            game.scene.seen,
            Input {
                direction: Vec2::NEG_Y,
                ..Default::default()
            }
        );

        game.scene
            .ui
            .replace([WidgetNode::new(2, Widget::default())])
            .unwrap();
        assert!(!game.scene.ui.has_stick());
        game.tick(drag);
        assert_eq!(game.scene.seen, drag);
    }

    #[test]
    fn hud_claims_only_its_pointer_and_keeps_simultaneous_device_presses() {
        let ui = WidgetTree::new([WidgetNode::new(1, Widget::default())]).unwrap();
        let mut game = SceneRunner::new(HudProbe {
            ui,
            seen: Input::default(),
        });
        game.resize(Vec2::new(800., 400.));
        let pointer = |id, phase, p| PointerEvent {
            id,
            phase,
            position: p,
        };
        let button = Vec2::new(720., 355.);
        let other = Vec2::new(539., 212.);
        game.devices(Some(Input::default()), None);
        game.pointer(pointer(2, Contact::Down, button));
        game.pointer(pointer(2, Contact::Up, button));
        game.pointer(pointer(3, Contact::Down, other));
        game.tick(Input {
            secondary: true,
            action: true,
            ..Default::default()
        });
        assert!(game.scene.ui.clicked(1));
        assert!(game.scene.seen.action);
        assert!(!game.scene.seen.secondary);

        let keyboard = Input {
            secondary: true,
            direction: Vec2::X,
            ..Default::default()
        };
        game.devices(Some(keyboard), Some(4));
        game.devices(
            Some(Input {
                direction: Vec2::X,
                ..Default::default()
            }),
            Some(4),
        );
        game.pointer(pointer(4, Contact::Down, button));
        game.tick(Input {
            secondary: true,
            direction: Vec2::NEG_Y,
            ..Default::default()
        });
        assert_eq!(game.scene.seen, keyboard);
        // A second simulation tick in the same frame still knows who owns
        // the stick, but must not fire the key edge twice.
        game.tick(Input {
            direction: Vec2::NEG_Y,
            ..Default::default()
        });
        assert_eq!(
            game.scene.seen,
            Input {
                direction: Vec2::X,
                ..Default::default()
            }
        );
        game.devices(Some(keyboard), Some(4));
        game.cancel_input();
        game.tick(Input::default());
        assert_eq!(game.scene.seen, Input::default());
    }
    impl GameScene for Farm {
        type Event = u32;
        type Command = u32;
        fn update(&mut self, ctx: &mut GameContext<Self>) {
            let amount = ctx.commands.by_ref().sum::<u32>() + ctx.taps.len() as u32;
            self.0 += amount;
            if amount > 0 {
                ctx.emit(self.0);
            }
        }
    }
    #[test]
    fn delayed_ticks_bound_taps_and_cancel_stale_contacts() {
        #[derive(Default)]
        struct Probe(u32);
        impl GameScene for Probe {
            type Command = ();
            type Event = ();
            const POINTER_LIMIT: usize = 3;
            fn update(&mut self, ctx: &mut GameContext<Self>) {
                match self.0 {
                    0 => {
                        assert!(ctx.resumed);
                        assert_eq!(ctx.pointer_stats.resets, 1);
                        assert_eq!(ctx.pointers.len(), 1);
                        assert_eq!(ctx.pointers[0].id, 4);
                        assert_eq!(ctx.taps, &[vec2(4., 1.)]);
                    }
                    1 => {
                        assert!(ctx.resumed);
                        assert!(ctx.taps.len() <= 3 && ctx.pointers.is_empty());
                    }
                    _ => assert!(!ctx.resumed && ctx.taps.is_empty()),
                }
                self.0 += 1;
            }
        }
        let mut runner = SceneRunner::new(Probe::default());
        runner.resize(Vec2::splat(10.));
        for id in 1..=4 {
            runner.pointer(PointerEvent {
                id,
                phase: Contact::Down,
                position: vec2(id as f32, 1.),
            });
        }
        runner.tick(Input::default());
        for _ in 0..10_000 {
            runner.tap(Vec2::ONE);
        }
        runner.tick(Input::default());
        runner.tick(Input::default());
    }
    #[test]
    fn viewport_is_atomic_and_preserves_full_touch_space() {
        #[derive(Default)]
        struct Responsive(u32);
        impl GameScene for Responsive {
            type Command = ();
            type Event = ();
            fn viewport_changed(&mut self, _: Vec2, _: crate::ui::Insets) {
                self.0 += 1;
            }
            fn update(&mut self, ctx: &mut GameContext<Self>) {
                assert_eq!(ctx.size, vec2(870., 400.));
                assert_eq!(ctx.insets.left, 56.);
                assert_eq!(ctx.taps, &[vec2(14., 34.)]);
            }
        }
        let mut game = SceneRunner::new(Responsive::default());
        let size = vec2(870., 400.);
        let insets = crate::ui::Insets {
            left: 56.,
            ..Default::default()
        };
        assert!(game.viewport(size, insets));
        assert!(game.viewport(size, insets));
        assert!(!game.viewport(Vec2::splat(33.), insets));
        assert_eq!(game.scene.0, 1);
        game.tap(vec2(14., 34.));
        game.tick(Input::default());
    }
    #[test]
    fn full_queue_returns_the_original_command_and_preserves_order() {
        let queue = Inbox::new(2);
        assert_eq!(queue.put(1, 100), Ok(true));
        assert_eq!(queue.put(1, 200), Ok(false));
        assert_eq!(queue.put(1, 300), Err(DeliveryError::Full(300)));
        assert_eq!(
            queue.stats(1).unwrap(),
            QueueStats {
                pending: 2,
                capacity: 2,
                rejected: 1
            }
        );
        let mut out = vec![];
        queue.take(1, &mut out);
        assert_eq!(out, vec![100, 200]);
        assert_eq!(queue.put(1, 300), Ok(true));
    }
    #[test]
    fn pause_discards_transient_controls_but_preserves_commands() {
        let mut s = SceneRunner::new(Farm::default()).session();
        s.game.resize(Vec2::splat(100.));
        s.game.tap(Vec2::ONE);
        s.game.handle().send(9).unwrap();
        s.pause(true);
        s.pause(false);
        s.step(Input::default());
        assert_eq!(s.game.scene.0, 9);
    }
    #[test]
    fn taps_and_native_commands_survive_subtick_frames_exactly_once() {
        use std::time::Duration;
        let (tx, rx) = std::sync::mpsc::channel();
        let mut session = SceneRunner::new(Farm::default())
            .on_event(move |n| tx.send(n).unwrap())
            .session();
        let handle = session.game.handle();
        let other = handle.clone();
        std::thread::spawn(move || other.send(10).unwrap())
            .join()
            .unwrap();
        session.game.resize(Vec2::splat(320.));
        session.game.tap(Vec2::splat(100.));
        session.game.tap(Vec2::splat(320.));
        session.advance(Duration::from_millis(5), Input::default());
        assert!(rx.try_recv().is_err());
        session.advance(Duration::from_millis(60), Input::default());
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![11]);
        drop(session);
        assert!(handle.is_closed());
        assert_eq!(handle.send(5), Err(5));
    }
}
