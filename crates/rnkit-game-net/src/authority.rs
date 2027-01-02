//! Headless game host. GameTick is the only authority over simulation time.
//! Transport adapters submit input before advancing, then sample the world.
use crate::{
    ClientInput, Codec, InputBatch, InputFrame, Limits, Motion, NetError, NetResult, Peer,
    PlayerId, PlayerStep, Protocol, ServerInputs, ServerPlugin, ServerStats, Snapshot, TickRate,
};
use bevy::prelude::{IntoScheduleConfigs, Res, ResMut, World};
use rnkit_game_core::{Game, GameTick, Input, Session, Simulation, TickStage, TickTime};
use serde::Serialize;
use std::time::Duration;

#[derive(Clone, Copy, Debug)]
pub struct ServerConfig {
    pub schema: u64,
    /// Target publication frequency. Must be between 1 and the simulation Hz.
    pub snapshot_hz: u32,
    pub packet_bytes: usize,
    pub limits: Limits,
    /// Expire idle streams after this many completed ticks. Zero disables it.
    pub idle_ticks: u64,
}
impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            schema: 1,
            snapshot_hz: 20,
            packet_bytes: Codec::DEFAULT_BUDGET,
            limits: Limits::default(),
            idle_ticks: 0,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ServerFrame {
    pub tick: u64,
    pub steps: u32,
    /// At most one latest snapshot per peer, even when catching up.
    pub publish: bool,
    pub skipped_publications: u32,
    pub discarded: Duration,
    pub expired: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ServerMetrics {
    pub simulation_hz: u32,
    pub snapshot_hz: u32,
    pub tick: u64,
    pub online: usize,
    pub joined: u64,
    pub left: u64,
    pub expired: u64,
    pub publications: u64,
    pub skipped_publications: u64,
    pub discarded: Duration,
    pub inputs: ServerStats,
}

/// A headless Simulation with deterministic input order and an independent
/// publication cadence. No socket, thread, renderer or wall clock is required.
pub struct GameServer<G: Game, I: ClientInput = Motion> {
    sim: Simulation<G>,
    config: ServerConfig,
    codec: Codec,
    expired: Vec<Peer>,
    totals: ServerMetrics,
    marker: std::marker::PhantomData<fn() -> I>,
}

impl<G: Game> GameServer<G, Motion> {
    /// For movement rules where no input means no movement or action.
    /// Coalesce only adjacent neutral inputs, retaining all active ticks.
    pub fn coalesce_idle_motion(mut self) -> Self {
        self.sim
            .world_mut()
            .resource_mut::<ServerInputs<Motion>>()
            .coalesce_idle(|v| *v == Motion::default());
        self
    }
    pub fn new(game: G) -> NetResult<Self> {
        Self::with_config(game, ServerConfig::default())
    }
}
impl<G: Game, I: ClientInput> GameServer<G, I> {
    pub fn with_config(game: G, config: ServerConfig) -> NetResult<Self> {
        Self::from_simulation(Simulation::new(game), config)
    }
    /// Bind a plain game method to the player inputs, once before each
    /// gameplay tick. Each active player has one entry, in player ID order.
    /// An absent input does not repeat the previous tick's actions.
    pub fn with_inputs(
        game: G,
        config: ServerConfig,
        mut apply: impl FnMut(&mut G, &[PlayerStep<I>], TickTime) + Send + Sync + 'static,
    ) -> NetResult<Self> {
        let sim = Simulation::new(game).configure(|app| {
            app.add_systems(
                GameTick,
                (move |mut session: ResMut<Session<G>>,
                       inputs: Res<ServerInputs<I>>,
                       clock: Res<TickTime>| {
                    apply(&mut session.game, inputs.steps(), *clock);
                })
                .in_set(TickStage::Begin),
            );
        });
        Self::from_simulation(sim, config)
    }
    /// Add game plugins or systems through Simulation::configure before
    /// handing the simulation to the server. It installs ServerPlugin once.
    pub fn from_simulation(sim: Simulation<G>, config: ServerConfig) -> NetResult<Self> {
        let rate = sim.session().tick_rate();
        if sim.started()
            || sim.world().contains_resource::<ServerInputs<I>>()
            || config.snapshot_hz == 0
            || config.snapshot_hz > rate.hz()
        {
            return Err(NetError::Config);
        }
        let codec = Codec::new(Protocol {
            schema: config.schema,
            rate,
        })
        .with_budget(config.packet_bytes)?;
        let sim = sim.configure(|app| {
            app.add_plugins(ServerPlugin::<I>::new(config.limits));
        });
        Ok(Self {
            sim,
            config,
            codec,
            expired: Vec::new(),
            totals: ServerMetrics {
                simulation_hz: rate.hz(),
                snapshot_hz: config.snapshot_hz,
                ..Default::default()
            },
            marker: std::marker::PhantomData,
        })
    }
    /// Work off inputs held up by an interruption. See
    /// [`ServerInputs::catch_up`]. The rules must apply [`PlayerStep::inputs`].
    pub fn catch_up(mut self) -> Self {
        self.sim
            .world_mut()
            .resource_mut::<ServerInputs<I>>()
            .catch_up();
        self
    }
    pub fn config(&self) -> ServerConfig {
        self.config
    }
    pub fn codec(&self) -> Codec {
        self.codec
    }
    pub fn tick_rate(&self) -> TickRate {
        self.codec.protocol().rate
    }
    pub fn ticks(&self) -> u64 {
        self.sim.session().ticks
    }
    pub fn until_next_tick(&self) -> Option<Duration> {
        self.sim.session().until_next_tick()
    }
    pub fn game(&self) -> &G {
        &self.sim.session().game
    }
    /// Change the rules' state between ticks, for example to give a returning
    /// player what was saved for them.
    pub fn game_mut(&mut self) -> &mut G {
        &mut self.sim.session_mut().into_inner().game
    }
    pub fn world(&self) -> &World {
        self.sim.world()
    }
    pub fn inputs(&self) -> &ServerInputs<I> {
        self.sim.world().resource()
    }
    pub fn metrics(&self) -> ServerMetrics {
        ServerMetrics {
            tick: self.ticks(),
            online: self.inputs().player_count(),
            inputs: self.inputs().stats(),
            discarded: self.sim.session().discarded_time(),
            ..self.totals
        }
    }
    /// Assign an identity obtained from the application's authenticated
    /// connection. Never trust a player identifier supplied in an input frame.
    pub fn connect(&mut self, id: PlayerId) -> NetResult<Peer> {
        let peer = self
            .sim
            .world_mut()
            .resource_mut::<ServerInputs<I>>()
            .connect(id)?;
        self.totals.joined = self.totals.joined.saturating_add(1);
        Ok(peer)
    }
    pub fn disconnect(&mut self, peer: Peer) -> NetResult<()> {
        self.sim
            .world_mut()
            .resource_mut::<ServerInputs<I>>()
            .disconnect(peer)?;
        self.totals.left = self.totals.left.saturating_add(1);
        Ok(())
    }
    /// Replaces an active connection only when its current handle is supplied.
    /// Queued inputs from the retired stream cannot reach its replacement.
    pub fn reconnect(&mut self, peer: Peer) -> NetResult<Peer> {
        self.disconnect(peer)?;
        self.connect(peer.player())
    }
    pub fn submit(&mut self, peer: Peer, frame: InputFrame<I>) -> NetResult<()> {
        self.sim
            .world_mut()
            .resource_mut::<ServerInputs<I>>()
            .submit(peer, frame)
    }
    /// Take every unseen input of a packet. See [`ServerInputs::submit_batch`].
    pub fn submit_batch(&mut self, peer: Peer, batch: &InputBatch<I>) -> NetResult<usize> {
        self.sim
            .world_mut()
            .resource_mut::<ServerInputs<I>>()
            .submit_batch(peer, batch)
    }
    pub fn snapshot<S>(&self, peer: Peer, state: S) -> NetResult<Snapshot<S>> {
        self.inputs().snapshot(peer, state)
    }
    /// Expirations from the latest advance or step, in deterministic order.
    pub fn expired(&self) -> &[Peer] {
        &self.expired
    }
    pub fn step(&mut self) -> ServerFrame {
        let before = self.ticks();
        self.sim.step(Input::default());
        self.report(before, Duration::ZERO)
    }
    pub fn advance(&mut self, elapsed: Duration) -> ServerFrame {
        let before = self.ticks();
        let prior = self.sim.session().discarded_time();
        self.sim.advance(elapsed, Input::default());
        self.report(
            before,
            self.sim.session().discarded_time().saturating_sub(prior),
        )
    }
    fn report(&mut self, before: u64, discarded: Duration) -> ServerFrame {
        self.expired.clear();
        let tick = self.ticks();
        let steps = tick.saturating_sub(before) as u32;
        if steps != 0 && self.config.idle_ticks != 0 {
            let inputs = self.sim.world().resource::<ServerInputs<I>>();
            self.expired.extend(inputs.peers().filter(|p| {
                inputs
                    .idle_ticks(*p)
                    .is_ok_and(|age| age >= self.config.idle_ticks)
            }));
            for i in 0..self.expired.len() {
                if self.disconnect(self.expired[i]).is_ok() {
                    self.totals.expired = self.totals.expired.saturating_add(1);
                }
            }
        }
        let offset = |n: u64| {
            u128::from(n) * u128::from(self.config.snapshot_hz) / u128::from(self.tick_rate().hz())
        };
        let due = offset(tick).saturating_sub(offset(before)) as u32;
        let publish = due > 0;
        let skipped_publications = due.saturating_sub(1);
        self.totals.publications = self.totals.publications.saturating_add(u64::from(publish));
        self.totals.skipped_publications = self
            .totals
            .skipped_publications
            .saturating_add(u64::from(skipped_publications));
        ServerFrame {
            tick,
            steps,
            publish,
            skipped_publications,
            discarded,
            expired: self.expired.len(),
        }
    }
}
