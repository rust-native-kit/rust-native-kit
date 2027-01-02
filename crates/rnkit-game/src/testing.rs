//! Exercise the same fixed schedule and typed queues as an embedded game.
use crate::{
    GameHandle, GameScene, Input, QueueStats, SceneRunner, Simulation,
    bridge::{Inbox, Link},
    input::{Contact, PointerEvent},
    ui::{Hud, Insets, WidgetTree},
};
use bevy::math::{Vec2, vec2};
use std::{fmt, sync::Arc};

/// Invalid test input is rejected before the simulation advances.
#[derive(Debug, PartialEq, Eq)]
pub enum SceneTestError {
    InvalidViewport,
    InvalidPoint,
    LayoutPending,
    Button(String),
}

impl fmt::Display for SceneTestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidViewport => f.write_str("Choose a finite viewport with a nonempty safe area."),
            Self::InvalidPoint => f.write_str("Tap inside the current viewport in logical points."),
            Self::LayoutPending => f.write_str("The HUD has no current layout. Step once after opening or resizing the scene and call step_context in update."),
            Self::Button(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for SceneTestError {}

/// Drive a game without opening a window or an audio device. Creates a
/// private world, installs the game's simulation systems, and collects typed
/// events with the same capacity as a native view. Project code still runs.
///
/// ```
/// use rnkit_game::prelude::*;
///
/// struct Counter(u32);
/// impl GameScene for Counter {
///     type Command = ();
///     type Event = u32;
///     fn update(&mut self, ctx: &mut GameContext<Self>) {
///         self.0 += 1;
///         if ctx.input.action { ctx.emit(self.0); }
///     }
/// }
/// let mut game = SceneTest::new(Counter(0));
/// game.step(Input { action: true, ..Default::default() });
/// assert_eq!(game.scene().0, 1);
/// assert_eq!(game.take_events(), [1]);
/// ```
pub struct SceneTest<S: GameScene> {
    game: Simulation<SceneRunner<S>>,
    events: Arc<Inbox<S::Event>>,
    generation: u64,
    size: Vec2,
    insets: Insets,
    viewport_tick: u64,
}

impl<S: GameScene> SceneTest<S> {
    /// Use the same 1280 × 720 viewport as the Studio project check.
    pub fn new(scene: S) -> Self {
        Self::with_viewport(scene, vec2(1280., 720.), Insets::default())
            .expect("the default viewport has a valid safe area")
    }

    /// Restore the logical game area from a Studio recording. An authored
    /// script or a recording without a viewport uses the default 1280 × 720.
    /// Call [Self::play_input] to advance exactly one cycle.
    pub fn for_input(scene: S, script: &crate::InputScript) -> Result<Self, SceneTestError> {
        let Some(area) = script.viewport() else {
            return Ok(Self::new(scene));
        };
        let [left, top, right, bottom] = area.insets;
        Self::with_viewport(
            scene,
            Vec2::from_array(area.size),
            Insets {
                left,
                top,
                right,
                bottom,
            },
        )
    }

    /// Call the scene's viewport hook before the first simulation tick.
    pub fn with_viewport(scene: S, size: Vec2, insets: Insets) -> Result<Self, SceneTestError> {
        let link = Arc::new(Link::<S>::default());
        let events = Arc::clone(&link.queue);
        let sink = Arc::clone(&events);
        let installed = link
            .events
            .set(Arc::new(move |id, e| sink.put(id, e).map(|_| ())));
        assert!(installed.is_ok(), "register one event receiver per scene");
        let mount = link.open();
        let generation = mount.id;
        let mut runner = SceneRunner::bind(scene, mount);
        if !runner.viewport(size, insets) {
            return Err(SceneTestError::InvalidViewport);
        }
        Ok(Self {
            game: runner.simulation(),
            events,
            generation,
            size,
            insets,
            viewport_tick: 0,
        })
    }

    /// Keep the last valid size on error. Advance a tick to lay out the HUD.
    pub fn viewport(&mut self, size: Vec2, insets: Insets) -> Result<(), SceneTestError> {
        if self.size != size || self.insets != insets {
            if !self.game.session_mut().game.viewport(size, insets) {
                return Err(SceneTestError::InvalidViewport);
            }
            self.size = size;
            self.insets = insets;
            self.viewport_tick = self.ticks();
        }
        Ok(())
    }

    pub fn scene(&self) -> &S {
        &self.game.session().game.scene
    }
    pub fn ticks(&self) -> u64 {
        self.game.session().ticks
    }
    /// A handle becomes invalid when this test is dropped.
    pub fn handle(&self) -> GameHandle<S::Command> {
        self.game.session().game.handle()
    }
    pub fn event_stats(&self) -> QueueStats {
        self.events
            .stats(self.generation)
            .expect("test owns its mount")
    }
    /// Drain events in order. A second call returns only new events.
    pub fn take_events(&mut self) -> Vec<S::Event> {
        let mut events = Vec::new();
        self.events.take(self.generation, &mut events);
        events
    }
    pub fn step(&mut self, input: Input) {
        self.game.step(input);
    }
    /// Start a reproducible input recording on a new test scene.
    pub fn start_recording(&mut self) -> std::io::Result<()> {
        self.game.session_mut().game.start_recording()
    }
    /// Convert this test's movement, button and touch input to a script.
    /// Commands and game state are outside the recording.
    pub fn finish_recording(&mut self) -> std::io::Result<crate::InputScript> {
        self.game.session_mut().game.finish_recording()
    }
    pub fn recording_status(&self) -> Option<crate::RecordingStatus> {
        self.game.session().game.recording_status()
    }
    /// Explicitly recover the last complete portion of an interrupted recording.
    pub fn recording_prefix(&self) -> std::io::Result<crate::InputScript> {
        self.game.session().game.recording_prefix()
    }
    pub fn cancel_recording(&mut self) {
        self.game.session_mut().game.cancel_recording()
    }
    /// Supply the same input for each fixed step.
    pub fn advance_ticks(&mut self, count: u32, input: Input) {
        for _ in 0..count {
            self.step(input);
        }
    }

    /// Run exactly one cycle on the same fixed schedule as a capture, even
    /// if the document repeats. Layout and rate errors do not advance time.
    /// A successful call replaces pending local controls and returns the
    /// delivered input counts. Game state and emitted events remain available.
    pub fn play_input(
        &mut self,
        script: &crate::InputScript,
    ) -> std::io::Result<crate::InputReport> {
        self.play_input_with(script, |_, _| {})
    }

    /// Observe the game after every fixed step of one input cycle. The
    /// callback receives the absolute tick (starting at `self.ticks() + 1`)
    /// and a borrowed scene. Retain only the values you need for assertions.
    pub fn play_input_with(
        &mut self,
        script: &crate::InputScript,
        mut after_tick: impl FnMut(u64, &S),
    ) -> std::io::Result<crate::InputReport> {
        self.game.session_mut().game.play_input(script)?;
        for _ in 0..script.ticks() {
            self.step(Input::default());
            after_tick(self.ticks(), self.scene());
        }
        let report = self
            .game
            .session_mut()
            .game
            .stop_input()
            .ok_or_else(|| std::io::Error::other("the game stopped input playback"))?;
        if let Some(e) = report.error {
            return Err(std::io::Error::other(e));
        }
        Ok(report)
    }

    /// Press for one tick, release on the next. No editor or OS input is used.
    pub fn tap(&mut self, position: Vec2) -> Result<(), SceneTestError> {
        if !position.cmpge(Vec2::ZERO).all() || !position.cmplt(self.size).all() {
            return Err(SceneTestError::InvalidPoint);
        }
        for phase in [Contact::Down, Contact::Up] {
            self.game.session_mut().game.pointer(PointerEvent {
                id: 1,
                phase,
                position,
            });
            self.step(Input::default());
        }
        Ok(())
    }

    /// Hit-test the visible center of a button, then send a two-tick tap.
    /// Check the game state or emitted events to assert the resulting action.
    /// The selector can return any widget tree owned by the scene.
    pub fn click_button(
        &mut self,
        name: &str,
        ui: impl FnOnce(&S) -> &WidgetTree,
    ) -> Result<(), SceneTestError> {
        let tree = ui(self.scene());
        let id = tree.button(name).map_err(SceneTestError::Button)?;
        let expected = Hud::new(self.size, self.insets, 1.);
        if self.ticks() == self.viewport_tick
            || tree.hud().map(|h| h.safe) != expected.map(|h| h.safe)
        {
            return Err(SceneTestError::LayoutPending);
        }
        let view = tree.views().find(|v| v.id == id).ok_or_else(|| {
            SceneTestError::Button(format!("Button {name:?} (#{id}) is hidden or clipped."))
        })?;
        if !view.enabled {
            return Err(SceneTestError::Button(format!(
                "Button {name:?} (#{id}) is disabled."
            )));
        }
        let point = view.visible_rect.center();
        match tree.hit_test(point) {
            Some(hit) if hit == id => self.tap(point),
            Some(hit) => Err(SceneTestError::Button(format!(
                "Widget #{hit} covers the center of {name:?} (#{id}). Check layers or tap another point."
            ))),
            None => Err(SceneTestError::Button(format!(
                "The visible center of {name:?} (#{id}) cannot receive a tap."
            ))),
        }
    }
}
