use crate::{InputBatch, InputFrame, NetError, NetResult, PlayerId, Snapshot, StreamId};
use bevy::prelude::*;
use rnkit_game_core::{GameTick, Input, TickStage, TickTime};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, VecDeque},
    marker::PhantomData,
};

/// Implement inexpensive, side-effect-free validation for the input domain.
/// The server remains responsible for player permissions and movement rules.
/// Inputs are plain values. They are repeated until the server confirms them.
pub trait ClientInput: Clone + PartialEq + Send + Sync + 'static {
    fn valid(&self) -> bool;
}

/// Motion and digital actions in one local simulation tick. Administrative
/// operations such as resetting the world have no representation on the wire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Motion {
    pub direction: [f32; 2],
    pub action: bool,
    pub secondary: bool,
}
impl ClientInput for Motion {
    fn valid(&self) -> bool {
        let v = Vec2::from(self.direction);
        v.is_finite() && v.length_squared() <= 1.000_001
    }
}
impl TryFrom<Input> for Motion {
    type Error = NetError;
    fn try_from(v: Input) -> NetResult<Self> {
        let motion = Self {
            direction: v.direction.to_array(),
            action: v.action,
            secondary: v.secondary,
        };
        if v.reset || !motion.valid() {
            return Err(NetError::Input);
        }
        Ok(motion)
    }
}
impl TryFrom<Motion> for Input {
    type Error = NetError;
    fn try_from(v: Motion) -> NetResult<Self> {
        if !v.valid() {
            return Err(NetError::Input);
        }
        Ok(Self {
            direction: Vec2::from(v.direction).clamp_length_max(1.),
            action: v.action,
            secondary: v.secondary,
            reset: false,
        })
    }
}

/// The application binds a transport connection to this server-side handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Peer {
    player: PlayerId,
    stream: StreamId,
}
impl Peer {
    pub fn player(self) -> PlayerId {
        self.player
    }
    pub fn stream(self) -> StreamId {
        self.stream
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    max_players: usize,
    queued_per_player: usize,
    max_sequence_gap: u64,
}
impl Limits {
    pub fn new(
        max_players: usize,
        queued_per_player: usize,
        max_sequence_gap: u64,
    ) -> NetResult<Self> {
        if max_players == 0
            || queued_per_player == 0
            || max_sequence_gap < queued_per_player as u64
            || max_players.checked_mul(queued_per_player).is_none()
        {
            return Err(NetError::Config);
        }
        Ok(Self {
            max_players,
            queued_per_player,
            max_sequence_gap,
        })
    }
    pub fn max_players(self) -> usize {
        self.max_players
    }
    pub fn queued_per_player(self) -> usize {
        self.queued_per_player
    }
    pub fn max_sequence_gap(self) -> u64 {
        self.max_sequence_gap
    }
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            max_players: 64,
            queued_per_player: 12,
            max_sequence_gap: 128,
        }
    }
}

struct Connection<I> {
    peer: Peer,
    acknowledged: u64,
    last_input: u64,
    pending: VecDeque<InputFrame<I>>,
    backlog: Backlog,
}
impl<I> Connection<I> {
    /// Highest sequence taken so far, whether or not it was applied yet.
    fn newest(&self) -> u64 {
        self.pending
            .back()
            .map_or(self.acknowledged, |p| p.sequence)
    }
}

/// Decides when a second input may be applied in one tick.
///
/// A few waiting inputs absorb jitter and are left alone. Waiting inputs that
/// never run out only delay the player, so they are worked off.
struct Backlog {
    /// Ticks that passed without an input. Each allows one late input, so the
    /// total applied never exceeds the ticks a player has been connected.
    spare: usize,
    /// Fewest inputs left waiting in the current window.
    lowest: usize,
    ticks: u32,
    excess: usize,
}
impl Default for Backlog {
    fn default() -> Self {
        Self {
            spare: 0,
            lowest: usize::MAX,
            ticks: 0,
            excess: 0,
        }
    }
}
impl Backlog {
    /// More than this cannot be explained by jitter.
    const BURST: usize = 8;
    const WINDOW: u32 = 32;

    fn missed_tick(&mut self, limit: usize) {
        self.spare = (self.spare + 1).min(limit);
        self.lowest = 0;
        self.excess = 0;
    }
    /// `waiting` excludes the input already taken for this tick.
    fn take_late(&mut self, waiting: usize) -> bool {
        self.lowest = self.lowest.min(waiting);
        self.ticks += 1;
        if self.ticks == Self::WINDOW {
            self.excess = self.lowest;
            self.lowest = usize::MAX;
            self.ticks = 0;
        }
        let late = self.spare > 0 && waiting > 0 && (waiting > Self::BURST || self.excess > 0);
        if late {
            self.spare -= 1;
            self.excess = self.excess.saturating_sub(1);
        }
        late
    }
}

/// The server sees each player once per step, even if they sent nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerStep<I> {
    pub peer: Peer,
    pub input: Option<I>,
    /// An older input to apply before `input`, making up for a tick without
    /// one. Always `None` unless [`ServerInputs::catch_up`] was selected.
    pub late: Option<I>,
    /// Sequence of the newest input in this step, or of the last one applied.
    pub acknowledged: u64,
}
impl<I> PlayerStep<I> {
    /// Every input to apply in this tick, oldest first. None, one or two.
    /// Give each of them one full tick of movement, as prediction does.
    pub fn inputs(&self) -> impl Iterator<Item = &I> {
        self.late.iter().chain(&self.input)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct ServerStats {
    /// Inputs taken into a queue. A batch can add several.
    pub accepted: u64,
    /// Refused packets. A batch without a new input counts once as stale.
    pub rejected: u64,
    pub rejected_full: u64,
    pub rejected_stale: u64,
    pub rejected_sequence: u64,
    pub rejected_input: u64,
    pub rejected_stream: u64,
    pub consumed: u64,
    /// Inputs that only arrived because a later packet repeated them.
    pub recovered: u64,
    /// Sequences that never arrived in any packet.
    pub missed: u64,
    /// Accepted, then dropped unapplied to make room for newer inputs.
    pub dropped_late: u64,
    /// Consumed as the second input of a tick by [`ServerInputs::catch_up`].
    pub late: u64,
    /// Accepted frames still queued when a player left or expired.
    pub cleared_on_leave: u64,
    /// Consecutive empty controls replaced by a newer empty control.
    pub coalesced_idle: u64,
    pub peak_per_player: usize,
    pub peak_pending: usize,
    pub pending: usize,
}

/// Deterministic authority over input order. Each player has their own quota.
/// Connection setup, account lookup and permission checks belong to the host.
#[derive(Resource)]
pub struct ServerInputs<I: ClientInput> {
    limits: Limits,
    next_stream: u64,
    players: BTreeMap<PlayerId, Connection<I>>,
    steps: Vec<PlayerStep<I>>,
    ticks: u64,
    stats: ServerStats,
    idle: Option<fn(&I) -> bool>,
    catch_up: bool,
}
impl<I: ClientInput> ServerInputs<I> {
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            next_stream: 0,
            players: Default::default(),
            steps: Vec::new(),
            ticks: 0,
            stats: Default::default(),
            idle: None,
            catch_up: false,
        }
    }
    /// Work off inputs that were held up by an interruption, at most one extra
    /// per tick and never more in total than the ticks a player missed.
    /// Without this, the delay after an interruption lasts while they keep
    /// moving. The rules must apply every [`PlayerStep::inputs`], not only
    /// [`PlayerStep::input`].
    pub fn catch_up(&mut self) {
        self.catch_up = true;
    }
    /// Opt in only when missing input and an idle input are equivalent for
    /// the rules. Never classify edge actions or movement as idle. Preserves
    /// the most recent sequence and never merges across an active frame.
    pub fn coalesce_idle(&mut self, idle: fn(&I) -> bool) {
        self.idle = Some(idle);
    }
    pub fn tick(&self) -> u64 {
        self.ticks
    }
    pub fn peers(&self) -> impl ExactSizeIterator<Item = Peer> + '_ {
        self.players.values().map(|c| c.peer)
    }
    pub fn peer(&self, id: PlayerId) -> Option<Peer> {
        self.players.get(&id).map(|c| c.peer)
    }
    pub fn idle_ticks(&self, peer: Peer) -> NetResult<u64> {
        Ok(self.ticks.saturating_sub(self.connection(peer)?.last_input))
    }
    pub fn player_count(&self) -> usize {
        self.players.len()
    }
    pub fn stats(&self) -> ServerStats {
        self.stats
    }
    pub fn steps(&self) -> &[PlayerStep<I>] {
        &self.steps
    }

    pub fn connect(&mut self, player: PlayerId) -> NetResult<Peer> {
        if self.players.contains_key(&player) {
            return Err(NetError::AlreadyConnected);
        }
        if self.players.len() >= self.limits.max_players {
            return Err(NetError::Full);
        }
        self.next_stream = self.next_stream.checked_add(1).ok_or(NetError::Sequence)?;
        let peer = Peer {
            player,
            stream: StreamId(self.next_stream),
        };
        self.players.insert(
            player,
            Connection {
                peer,
                acknowledged: 0,
                last_input: self.ticks,
                pending: VecDeque::new(),
                backlog: Backlog::default(),
            },
        );
        Ok(peer)
    }
    fn connection(&self, peer: Peer) -> NetResult<&Connection<I>> {
        self.players
            .get(&peer.player)
            .filter(|c| c.peer == peer)
            .ok_or(NetError::Disconnected)
    }
    pub fn disconnect(&mut self, peer: Peer) -> NetResult<()> {
        let pending = self.connection(peer)?.pending.len();
        self.stats.pending -= pending;
        self.stats.cleared_on_leave = self.stats.cleared_on_leave.saturating_add(pending as u64);
        self.players.remove(&peer.player);
        self.steps.retain(|s| s.peer != peer);
        Ok(())
    }
    pub fn submit(&mut self, peer: Peer, frame: InputFrame<I>) -> NetResult<()> {
        let result = self.enqueue(peer, frame).map(|()| 1);
        self.record(result).map(drop)
    }
    /// Take the inputs of a batch that have not been seen yet, in order, and
    /// return their count. A batch with nothing new is `Stale`, which is normal
    /// for a duplicated or overtaken packet. When the queue is full the oldest
    /// waiting inputs give way, so that a burst cannot delay the newest ones.
    pub fn submit_batch(&mut self, peer: Peer, batch: &InputBatch<I>) -> NetResult<usize> {
        let result = self.enqueue_batch(peer, batch);
        self.record(result)
    }
    fn record(&mut self, result: NetResult<usize>) -> NetResult<usize> {
        if let Err(reason) = result {
            self.stats.rejected = self.stats.rejected.saturating_add(1);
            let counter = match reason {
                NetError::Full => &mut self.stats.rejected_full,
                NetError::Stale => &mut self.stats.rejected_stale,
                NetError::Sequence => &mut self.stats.rejected_sequence,
                NetError::Input => &mut self.stats.rejected_input,
                _ => &mut self.stats.rejected_stream,
            };
            *counter = counter.saturating_add(1);
        }
        if let Ok(count) = result {
            self.stats.accepted = self.stats.accepted.saturating_add(count as u64);
        }
        result
    }
    fn enqueue_batch(&mut self, peer: Peer, batch: &InputBatch<I>) -> NetResult<usize> {
        let c = self
            .players
            .get_mut(&peer.player)
            .filter(|c| c.peer == peer && batch.stream() == c.peer.stream)
            .ok_or(NetError::Disconnected)?;
        let last = c.newest();
        if batch.newest() <= last {
            return Err(NetError::Stale);
        }
        if batch.newest() - c.acknowledged > self.limits.max_sequence_gap {
            return Err(NetError::Sequence);
        }
        // One bad input refuses the packet before anything has changed.
        if !batch.valid() {
            return Err(NetError::Input);
        }
        let seen = (last + 1).saturating_sub(batch.oldest()) as usize;
        let count = batch.len() - seen;
        self.stats.missed = self
            .stats
            .missed
            .saturating_add(batch.oldest().saturating_sub(last + 1));
        self.stats.recovered = self.stats.recovered.saturating_add(count as u64 - 1);
        c.last_input = self.ticks;
        for frame in batch.frames().skip(seen) {
            if merge_idle(self.idle, &mut c.pending, &frame) {
                self.stats.coalesced_idle = self.stats.coalesced_idle.saturating_add(1);
                continue;
            }
            if c.pending.len() >= self.limits.queued_per_player {
                c.pending.pop_front();
                self.stats.pending -= 1;
                self.stats.dropped_late = self.stats.dropped_late.saturating_add(1);
            }
            c.pending.push_back(frame);
            self.stats.pending += 1;
        }
        self.stats.peak_pending = self.stats.peak_pending.max(self.stats.pending);
        self.stats.peak_per_player = self.stats.peak_per_player.max(c.pending.len());
        Ok(count)
    }
    fn enqueue(&mut self, peer: Peer, frame: InputFrame<I>) -> NetResult<()> {
        let c = self
            .players
            .get_mut(&peer.player)
            .filter(|c| c.peer == peer && frame.stream == c.peer.stream)
            .ok_or(NetError::Disconnected)?;
        let last = c.newest();
        if frame.sequence <= last {
            return Err(NetError::Stale);
        }
        if frame.sequence - c.acknowledged > self.limits.max_sequence_gap {
            return Err(NetError::Sequence);
        }
        if !frame.input.valid() {
            return Err(NetError::Input);
        }
        let skipped = frame.sequence - last - 1;
        if merge_idle(self.idle, &mut c.pending, &frame) {
            c.last_input = self.ticks;
            self.stats.missed = self.stats.missed.saturating_add(skipped);
            self.stats.coalesced_idle = self.stats.coalesced_idle.saturating_add(1);
            return Ok(());
        }
        if c.pending.len() >= self.limits.queued_per_player {
            return Err(NetError::Full);
        }
        c.last_input = self.ticks;
        self.stats.missed = self.stats.missed.saturating_add(skipped);
        c.pending.push_back(frame);
        self.stats.pending += 1;
        self.stats.peak_pending = self.stats.peak_pending.max(self.stats.pending);
        self.stats.peak_per_player = self.stats.peak_per_player.max(c.pending.len());
        Ok(())
    }
    /// Advance once when running outside Bevy. With ServerPlugin the fixed
    /// schedule advances this automatically before TickStage::Begin.
    pub fn step(&mut self) -> &[PlayerStep<I>] {
        self.begin(self.ticks.saturating_add(1));
        &self.steps
    }
    fn begin(&mut self, tick: u64) {
        self.steps.clear();
        for c in self.players.values_mut() {
            let mut take = || {
                let frame = c.pending.pop_front()?;
                c.acknowledged = frame.sequence;
                c.last_input = tick;
                self.stats.pending -= 1;
                self.stats.consumed = self.stats.consumed.saturating_add(1);
                Some((frame.input, c.pending.len()))
            };
            let (mut input, mut late) = (None, None);
            match take() {
                None => c.backlog.missed_tick(self.limits.queued_per_player),
                Some((first, waiting)) => {
                    input = Some(first);
                    if self.catch_up
                        && c.backlog.take_late(waiting)
                        && let Some((newer, _)) = take()
                    {
                        late = input.replace(newer);
                        self.stats.late = self.stats.late.saturating_add(1);
                    }
                }
            }
            self.steps.push(PlayerStep {
                peer: c.peer,
                input,
                late,
                acknowledged: c.acknowledged,
            });
        }
        self.ticks = tick;
    }
    /// Call after the rules and physics have applied this tick's inputs.
    pub fn snapshot<S>(&self, peer: Peer, state: S) -> NetResult<Snapshot<S>> {
        let acknowledged = self.connection(peer)?.acknowledged;
        Ok(Snapshot {
            stream: peer.stream,
            tick: self.ticks,
            acknowledged,
            state,
        })
    }
}

/// Replace the newest waiting input when both it and `frame` are idle.
fn merge_idle<I: ClientInput>(
    idle: Option<fn(&I) -> bool>,
    pending: &mut VecDeque<InputFrame<I>>,
    frame: &InputFrame<I>,
) -> bool {
    if let Some(idle) = idle
        && let Some(previous) = pending.back_mut()
        && idle(&frame.input)
        && idle(&previous.input)
    {
        *previous = frame.clone();
        return true;
    }
    false
}

pub struct ServerPlugin<I: ClientInput> {
    limits: Limits,
    marker: PhantomData<fn() -> I>,
}
impl<I: ClientInput> ServerPlugin<I> {
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            marker: PhantomData,
        }
    }
}
impl<I: ClientInput> Default for ServerPlugin<I> {
    fn default() -> Self {
        Self::new(Limits::default())
    }
}
impl<I: ClientInput> Plugin for ServerPlugin<I> {
    fn build(&self, app: &mut App) {
        fn begin<I: ClientInput>(clock: Res<TickTime>, mut inputs: ResMut<ServerInputs<I>>) {
            inputs.begin(clock.index.saturating_add(1));
        }
        app.insert_resource(ServerInputs::<I>::new(self.limits))
            .add_systems(GameTick, begin::<I>.before(TickStage::Begin));
    }
}
