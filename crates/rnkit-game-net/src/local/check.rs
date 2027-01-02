//! Exercise real local sockets with deterministic ticks, without a renderer.
use super::{
    LocalClient, LocalError, LocalResult, LocalServer, NetworkProfile, NetworkStats, Traffic,
};
use crate::{ClientInput, GameServer, Peer, ServerMetrics, Snapshot};
use rnkit_game_core::Game;
use serde::{Serialize, de::DeserializeOwned};
use std::time::{Duration, Instant};

/// The two client views at each boundary, ordered by client (not join order).
/// Both clients have disconnected by the time the metrics are collected.
#[derive(Debug, Serialize)]
pub struct PairCheck<S> {
    pub before_reconnect: [Snapshot<S>; 2],
    pub after_reconnect: [Snapshot<S>; 2],
    pub server: ServerMetrics,
    pub traffic: Traffic,
}

mod stress;

/// Two one-second disruptions separated by confirmed recovery and reconnect.
/// Per-peer views may intentionally differ. Check application-specific rules
/// in `pair.before_reconnect` and `pair.after_reconnect`.
#[derive(Debug, Serialize)]
pub struct NetworkCheck<S> {
    #[serde(flatten)]
    pub pair: PairCheck<S>,
    pub network: NetworkStats,
    pub phases: [NetworkPhase; 2],
}

/// One interval of impaired gameplay plus recovery. All time is game time.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct NetworkPhase {
    pub start_tick: u64,
    pub impaired_ticks: u64,
    /// Includes draining delayed packets, a new input and its actual server acknowledgment.
    pub recovery_ticks: u64,
    /// Largest difference between last sent and confirmed sequence on either client.
    pub peak_unconfirmed: u64,
    pub peak_snapshot_age_ticks: u64,
    pub stale_snapshots: u64,
}

fn until(stage: &'static str, mut progress: impl FnMut() -> LocalResult<bool>) -> LocalResult<()> {
    let deadline = Instant::now() + Duration::from_secs(3);
    while !progress()? {
        if Instant::now() >= deadline {
            return Err(LocalError::Check(stage));
        }
        std::thread::yield_now();
    }
    Ok(())
}
fn receive<S: DeserializeOwned, I: ClientInput>(
    client: &mut LocalClient<S, I>,
    tick: u64,
) -> LocalResult<Snapshot<S>> {
    let mut latest = None;
    until("waiting for an authoritative snapshot", || {
        latest = client.poll()?;
        Ok(latest.as_ref().is_some_and(|v| v.tick == tick))
    })?;
    latest.ok_or(LocalError::Check("reading the latest player view"))
}

impl<G: Game, I: ClientInput + DeserializeOwned + Serialize> LocalServer<G, I> {
    /// Run two simulated seconds through both real clients. Client #2 leaves
    /// and rejoins halfway through. The callback receives a zero-based client
    /// number and fixed tick index. This is a functional check, not a latency
    /// benchmark. Use a fresh room on port zero with at least two seats.
    pub fn check_pair<S: Serialize + DeserializeOwned>(
        mut self,
        input: impl FnMut(usize, u64) -> I,
        view: impl FnMut(&GameServer<G, I>, Peer) -> S,
    ) -> LocalResult<PairCheck<S>> {
        if self.network.is_some() {
            return Err(LocalError::Check(
                "running clean checks with a simulated network. Use check_network on a fresh room",
            ));
        }
        self.run_pair(input, view, &mut [NetworkPhase::default(); 2])
    }

    /// Exercise the real loopback transport with bounded synthetic delays.
    /// For each of two phases the callback supplies one input per client
    /// per impaired tick and one fresh input after queues have drained.
    /// The second client reconnects between phases. Confirm both views in
    /// the result according to your own visibility rules.
    pub fn check_network<S: Serialize + DeserializeOwned>(
        self,
        profile: NetworkProfile,
        input: impl FnMut(usize, u64) -> I,
        view: impl FnMut(&GameServer<G, I>, Peer) -> S,
    ) -> LocalResult<NetworkCheck<S>> {
        let mut room = self.with_network(profile)?;
        let mut phases = [NetworkPhase::default(); 2];
        let pair = room.run_pair(input, view, &mut phases)?;
        let network = room.network_stats().ok_or(LocalError::Config)?;
        Ok(NetworkCheck {
            pair,
            network,
            phases,
        })
    }

    fn run_pair<S: Serialize + DeserializeOwned>(
        &mut self,
        mut input: impl FnMut(usize, u64) -> I,
        mut view: impl FnMut(&GameServer<G, I>, Peer) -> S,
        phases: &mut [NetworkPhase; 2],
    ) -> LocalResult<PairCheck<S>> {
        let hz = u64::from(self.protocol().rate.hz());
        if self.server().ticks() != 0
            || self.server().metrics().joined != 0
            || self.server().config().limits.max_players() < 2
        {
            return Err(LocalError::Check(
                "opening a fresh room with at least two seats",
            ));
        }
        let mut connect = || -> LocalResult<_> {
            let mut client = LocalClient::<S, I>::connect(self.port(), self.protocol())?;
            until("connecting a client", || {
                self.advance(Duration::ZERO, &mut view)?;
                client.poll()?;
                Ok(client.server_tick() == Some(0))
            })?;
            Ok(client)
        };
        let mut clients = [connect()?, connect()?];
        let before_reconnect =
            self.run_phase(&mut clients, &mut input, &mut view, &mut phases[0])?;
        clients[1].disconnect()?;
        until("releasing client #2's slot", || {
            self.advance(Duration::ZERO, &mut view)?;
            Ok(self.server().metrics().online == 1)
        })?;
        clients[1].reconnect()?;
        until("reconnecting client #2", || {
            self.advance(Duration::ZERO, &mut view)?;
            clients[1].poll()?;
            Ok(clients[1].server_tick() == Some(self.server().ticks()))
        })?;
        let after_reconnect =
            self.run_phase(&mut clients, &mut input, &mut view, &mut phases[1])?;
        if before_reconnect[0].stream != after_reconnect[0].stream
            || before_reconnect[1].stream == after_reconnect[1].stream
            || after_reconnect[1].acknowledged != hz + u64::from(self.network.is_some())
        {
            return Err(LocalError::Check(
                "isolating the new stream from the previous one",
            ));
        }
        for c in &mut clients {
            c.disconnect()?;
        }
        until("closing both sessions", || {
            self.advance(Duration::ZERO, &mut view)?;
            Ok(self.server().metrics().online == 0)
        })?;
        let server = self.server().metrics();
        if let Some(stats) = self.network_stats() {
            stress::verify(stats, &server, self.traffic())?;
        } else if server.inputs.consumed != hz * 4
            || server.inputs.pending != 0
            || server.inputs.rejected != 0
        {
            return Err(LocalError::Check(
                "verifying all inputs were applied exactly once",
            ));
        }
        Ok(PairCheck {
            before_reconnect,
            after_reconnect,
            server,
            traffic: self.traffic(),
        })
    }

    fn run_phase<S: Serialize + DeserializeOwned>(
        &mut self,
        clients: &mut [LocalClient<S, I>; 2],
        input: &mut impl FnMut(usize, u64) -> I,
        view: &mut impl FnMut(&GameServer<G, I>, Peer) -> S,
        phase: &mut NetworkPhase,
    ) -> LocalResult<[Snapshot<S>; 2]> {
        if self.network.is_some() {
            return self.run_network_phase(clients, input, view, phase);
        }
        let hz = self.protocol().rate.hz();
        let mut last = None;
        for _ in 0..hz {
            let tick = self.server().ticks();
            for (i, c) in clients.iter_mut().enumerate() {
                c.send(input(i, tick))?;
            }
            until("receiving both inputs", || {
                self.advance(Duration::ZERO, &mut *view)?;
                Ok(self.server().inputs().stats().pending == 2)
            })?;
            let frame = self.step(&mut *view)?;
            if frame.publish {
                let [a, b] = clients;
                let pair = [receive(a, frame.tick)?, receive(b, frame.tick)?];
                if pair[0].acknowledged != a.sent_sequence()
                    || pair[1].acknowledged != b.sent_sequence()
                {
                    return Err(LocalError::Check("confirming the applied input sequence"));
                }
                last = Some(pair);
            }
        }
        last.ok_or(LocalError::Check(
            "publishing at least one snapshot per second",
        ))
    }
}
