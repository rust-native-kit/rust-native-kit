//! A single clock for the plain game, ECS systems, both physics dimensions
//! and server steps. The display host submits one request per frame.
use super::{Game, Input, Session, TickRate};
use bevy::{
    ecs::schedule::{ScheduleLabel, SingleThreadedExecutor},
    prelude::*,
    time::TimeUpdateStrategy,
};
use std::{marker::PhantomData, time::Duration};

/// Runs once for each accepted fixed tick, including explicit replay steps.
#[derive(ScheduleLabel, Clone, Debug, Hash, PartialEq, Eq)]
pub struct GameTick;
/// Systems in the same stage may run in parallel. Use explicit ordering when
/// one consumes the other's writes. Deferred commands flush between stages.
#[derive(SystemSet, Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum TickStage {
    Begin,
    Gameplay,
    BeforePhysics,
    Physics2d,
    Physics3d,
    AfterPhysics,
    End,
}
/// Tick index is zero-based, exactly like GameContext::tick. The batch
/// length is diagnostic only and must never determine the game rules.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct TickTime {
    pub rate: TickRate,
    pub index: u64,
    pub batch_index: u32,
    pub batch_len: u32,
}
impl TickTime {
    pub const fn delta(&self) -> f32 {
        self.rate.delta()
    }
    pub fn seconds(&self) -> f64 {
        self.index as f64 / self.rate.hz() as f64
    }
}
/// At most one frame request can be outstanding. The fixed schedule consumes
/// the request before running, so a paused frame cannot accidentally replay it.
#[doc(hidden)]
#[derive(Resource, Default)]
pub struct TickRequest(Option<(Input, Option<Duration>)>);
impl TickRequest {
    pub fn step(&mut self, input: Input) {
        self.0 = Some((input, None));
    }
    pub fn advance(&mut self, dt: Duration, input: Input) {
        self.0 = Some((input, Some(dt)));
    }
}
#[doc(hidden)]
pub fn install<G: Game>(app: &mut App, game: G) {
    initialize(app.world_mut(), game);
    app.init_schedule(GameTick)
        .edit_schedule(GameTick, configure::<G>);
}
fn initialize<G: Game>(world: &mut World, game: G) {
    assert!(
        !world.contains_resource::<TickRequest>(),
        "one game per simulation world"
    );
    let session = Session::new(game);
    let clock = TickTime {
        rate: session.tick_rate(),
        ..default()
    };
    world.insert_resource(session);
    world.insert_resource(clock);
    world.init_resource::<TickRequest>();
    world.init_resource::<Time>();
}
fn configure<G: Game>(schedule: &mut Schedule) {
    schedule
        .set_executor(SingleThreadedExecutor::new())
        .configure_sets(
            (
                TickStage::Begin,
                TickStage::Gameplay,
                TickStage::BeforePhysics,
                TickStage::Physics2d,
                TickStage::Physics3d,
                TickStage::AfterPhysics,
                TickStage::End,
            )
                .chain(),
        )
        .add_systems(gameplay::<G>.in_set(TickStage::Gameplay));
}
fn gameplay<G: Game>(mut session: ResMut<Session<G>>) {
    session.tick();
}

#[doc(hidden)]
pub fn run<G: Game>(world: &mut World) {
    let Some((input, elapsed)) = world.resource_mut::<TickRequest>().0.take() else {
        return;
    };
    let (rate, start, count) = {
        let mut game = world.resource_mut::<Session<G>>();
        (
            game.tick_rate(),
            game.ticks,
            match elapsed {
                Some(dt) => game.prepare(dt, input),
                None => u32::from(game.prepare_step(input)),
            },
        )
    };
    if count == 0 {
        return;
    }
    let frame = *world.resource::<Time>();
    let mut fixed = Time::<()>::default();
    fixed.advance_to(rate.elapsed(start));
    for i in 0..count {
        // A system may pause the session at the end of a preceding tick.
        if world.resource::<Session<G>>().paused() {
            break;
        }
        let index = start + i as u64;
        *world.resource_mut::<TickTime>() = TickTime {
            rate,
            index,
            batch_index: i,
            batch_len: count,
        };
        fixed.advance_to(rate.elapsed(index + 1));
        *world.resource_mut::<Time>() = fixed;
        world.run_schedule(GameTick);
    }
    *world.resource_mut::<Time>() = frame;
}

/// Headless ECS runner for servers, editor stepping and deterministic tests.
/// The lower-level Session remains available without a World or scheduler.
pub struct Simulation<G: Game> {
    app: App,
    ready: bool,
    _type: PhantomData<fn() -> G>,
}
impl<G: Game> Simulation<G> {
    pub fn new(game: G) -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin));
        install(&mut app, game);
        app.add_systems(Update, run::<G>);
        Self {
            app,
            ready: false,
            _type: PhantomData,
        }
    }
    /// Whether the simulation has finished plugin setup, even if a request
    /// was shorter than one simulation tick.
    pub fn started(&self) -> bool {
        self.ready
    }
    /// Register plugins, resources and systems before the first step.
    pub fn configure(mut self, setup: impl FnOnce(&mut App)) -> Self {
        assert!(!self.ready, "configure a simulation before advancing it");
        setup(&mut self.app);
        self
    }
    pub fn world(&self) -> &World {
        self.app.world()
    }
    pub fn world_mut(&mut self) -> &mut World {
        self.app.world_mut()
    }
    pub fn session(&self) -> &Session<G> {
        self.world().resource()
    }
    pub fn session_mut(&mut self) -> Mut<'_, Session<G>> {
        self.world_mut().resource_mut()
    }
    fn update(&mut self, elapsed: Option<Duration>, input: Input) -> u32 {
        if !self.ready {
            self.app.finish();
            self.app.cleanup();
            self.ready = true;
        }
        let before = self.session().ticks;
        let frame = elapsed.unwrap_or_else(|| self.session().tick_rate().duration_of(before));
        self.app
            .insert_resource(TimeUpdateStrategy::ManualDuration(frame));
        self.world_mut().resource_mut::<TickRequest>().0 = Some((input, elapsed));
        self.app.update();
        self.session().ticks.saturating_sub(before) as u32
    }
    pub fn step(&mut self, input: Input) {
        self.update(None, input);
    }
    pub fn advance(&mut self, elapsed: Duration, input: Input) -> u32 {
        self.update(Some(elapsed), input)
    }
}

/// An isolated ECS world with only the RNKit fixed schedule. This can live
/// inside another session for editor preview or replay. Use Simulation for
/// application plugins, Startup, frame systems and automatic transforms.
pub struct TickWorld<G: Game> {
    world: World,
    marker: PhantomData<fn() -> G>,
}
impl<G: Game> TickWorld<G> {
    pub fn new(game: G) -> Self {
        let mut world = World::new();
        initialize(&mut world, game);
        let mut schedule = Schedule::new(GameTick);
        configure::<G>(&mut schedule);
        world.add_schedule(schedule);
        Self {
            world,
            marker: PhantomData,
        }
    }
    pub fn configure<T>(&mut self, setup: impl FnOnce(&mut World, &mut Schedule) -> T) -> T {
        self.world.schedule_scope(GameTick, setup)
    }
    pub fn world(&self) -> &World {
        &self.world
    }
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }
    pub fn session(&self) -> &Session<G> {
        self.world.resource()
    }
    pub fn session_mut(&mut self) -> Mut<'_, Session<G>> {
        self.world.resource_mut()
    }
    fn update(&mut self, elapsed: Option<Duration>, input: Input) -> u32 {
        let before = self.session().ticks;
        self.world.resource_mut::<TickRequest>().0 = Some((input, elapsed));
        run::<G>(&mut self.world);
        if before != self.session().ticks {
            self.world.clear_trackers();
        }
        self.session().ticks.saturating_sub(before) as u32
    }
    pub fn step(&mut self, input: Input) {
        self.update(None, input);
    }
    pub fn advance(&mut self, elapsed: Duration, input: Input) -> u32 {
        self.update(Some(elapsed), input)
    }
}
