use super::*;
use crate::{
    ClientInput, GameServer, InputBatch, Motion, PacketKind, Peer, Receipt, Request, ServerFrame,
    Snapshot,
};
use rnkit_game_core::Game;
use serde::de::DeserializeOwned;
use std::{collections::BTreeMap, time::Duration};

#[derive(Clone, Copy)]
struct Slot {
    attempt: u64,
    peer: Peer,
    initial: bool,
}

/// A nonblocking loopback room. Owns its server, socket and bounded player map.
/// Call step or advance to accept input, run the rules and publish player views.
/// No background runtime is required. Set ServerConfig::idle_ticks to expire
/// clients that exit without disconnecting.
pub struct LocalServer<G: Game, I: ClientInput = Motion> {
    game: GameServer<G, I>,
    endpoint: Endpoint,
    port: u16,
    slots: BTreeMap<SocketAddr, Slot>,
    next_id: u64,
    read_budget: usize,
    pub(super) network: Option<Box<network::Network>>,
}
impl<G: Game, I: ClientInput> LocalServer<G, I> {
    /// Port zero requests a free port from the OS. Read it back with port().
    pub fn bind(game: GameServer<G, I>, port: u16) -> LocalResult<Self> {
        if game.inputs().player_count() != 0 || game.config().packet_bytes > MTU {
            return Err(LocalError::Config);
        }
        let endpoint = Endpoint::bind(port)?;
        let port = endpoint.socket.local_addr()?.port();
        let read_budget = game
            .config()
            .limits
            .max_players()
            .saturating_mul(4)
            .clamp(32, 512);
        Ok(Self {
            game,
            endpoint,
            port,
            slots: BTreeMap::new(),
            next_id: 0,
            read_budget,
            network: None,
        })
    }
    /// Opt into a reproducible network profile at startup. Normal rooms
    /// allocate no packet queues. Use `step` for exact tick delivery. During
    /// catch-up, `advance` will release due packets at the next update.
    pub fn with_network(mut self, profile: NetworkProfile) -> LocalResult<Self> {
        if self.network.is_some() || self.game.ticks() != 0 || self.game.metrics().joined != 0 {
            return Err(LocalError::Config);
        }
        self.network = Some(Box::new(network::Network::new(
            profile,
            self.protocol().rate.hz(),
        )));
        Ok(self)
    }
    /// Cumulative counters for the simulated link, if enabled.
    pub fn network_stats(&self) -> Option<NetworkStats> {
        self.network.as_ref().map(|s| s.stats())
    }
    pub fn port(&self) -> u16 {
        self.port
    }
    pub fn protocol(&self) -> Protocol {
        self.game.codec().protocol()
    }
    pub fn server(&self) -> &GameServer<G, I> {
        &self.game
    }
    pub fn traffic(&self) -> Traffic {
        self.endpoint.stats
    }
    fn command(&mut self, addr: SocketAddr, request: Request<Command>) -> LocalResult<()> {
        let id = request.id;
        if id == 0 {
            self.endpoint.stats.rejected += 1;
            return Ok(());
        }
        let previous = self.slots.get(&addr).copied();
        let expected = self.protocol();
        let result = match request.body {
            Command::Leave => {
                if let Some(slot) = previous.filter(|s| s.attempt == id) {
                    self.game.disconnect(slot.peer)?;
                    self.slots.remove(&addr);
                    if let Some(network) = &mut self.network {
                        network.retire(slot.peer);
                    }
                } else {
                    self.endpoint.stats.rejected += 1;
                }
                return Ok(());
            }
            Command::Join { schema, .. } if schema != expected.schema => {
                Reply::Schema(expected.schema)
            }
            Command::Join { hz, .. } if hz != expected.rate.hz() => Reply::Rate(expected.rate.hz()),
            Command::Join { .. } => {
                if let Some(slot) = previous {
                    if slot.attempt != id {
                        Reply::Closed
                    } else {
                        // Retry after lost welcome. Never create a second player.
                        Reply::Joined {
                            player: slot.peer.player(),
                            stream: slot.peer.stream(),
                        }
                    }
                } else if self.slots.len() >= self.game.config().limits.max_players() {
                    Reply::Full
                } else {
                    self.next_id = self.next_id.checked_add(1).ok_or(NetError::Sequence)?;
                    let player = PlayerId(self.next_id);
                    let peer = self.game.connect(player)?;
                    self.slots.insert(
                        addr,
                        Slot {
                            attempt: id,
                            peer,
                            initial: true,
                        },
                    );
                    Reply::Joined {
                        player,
                        stream: peer.stream(),
                    }
                }
            }
        };
        if !matches!(result, Reply::Joined { .. }) {
            self.endpoint.stats.rejected += 1;
        }
        self.endpoint.send(addr, CONTROL, &Receipt { id, result })?;
        Ok(())
    }
}

impl<G: Game, I: ClientInput + DeserializeOwned> LocalServer<G, I> {
    /// Advance exactly one fixed tick. The callback runs only for due views.
    pub fn step<S: Serialize>(
        &mut self,
        view: impl FnMut(&GameServer<G, I>, Peer) -> S,
    ) -> LocalResult<ServerFrame> {
        self.receive()?;
        let frame = self.game.step();
        self.publish(frame, view)
    }
    /// Elapsed time is sampled once by the caller. Socket work and
    /// publication are bounded even if the simulation catches up several ticks.
    pub fn advance<S: Serialize>(
        &mut self,
        elapsed: Duration,
        view: impl FnMut(&GameServer<G, I>, Peer) -> S,
    ) -> LocalResult<ServerFrame> {
        self.receive()?;
        let frame = self.game.advance(elapsed);
        self.publish(frame, view)
    }
    fn receive(&mut self) -> LocalResult<()> {
        // Release deliveries for this tick before scheduling any new inputs.
        // Otherwise a partially filled OS receive batch changes the peak and
        // can cause capacity drops even for the same gameplay input stream.
        if let Some(network) = &mut self.network {
            let tick = self.game.ticks();
            for _ in 0..self.read_budget {
                let Some(packet) = network.inputs.pop(tick) else {
                    break;
                };
                let slot = self
                    .slots
                    .get(&packet.addr)
                    .filter(|s| s.peer == packet.peer);
                network.inputs.delivered(slot.is_some());
                if let Some(s) = slot
                    && !Self::submit(&mut self.game, s, &packet.bytes)
                {
                    self.endpoint.stats.rejected += 1;
                }
            }
        }
        self.read_socket()
    }
    fn submit(game: &mut GameServer<G, I>, slot: &Slot, bytes: &[u8]) -> bool {
        let Ok(batch) = game.codec().decode::<Body<InputBatch<I>>>(bytes) else {
            return false;
        };
        batch.attempt == slot.attempt && game.submit_batch(slot.peer, &batch.value).is_ok()
    }
    fn read_socket(&mut self) -> LocalResult<()> {
        for _ in 0..self.read_budget {
            let Some((addr, bytes)) = self.endpoint.read()? else {
                return Ok(());
            };
            if addr.ip() != LOCAL || addr.port() == 0 || bytes.len() > MTU {
                self.endpoint.stats.rejected += 1;
                continue;
            }
            if Codec::has_kind(bytes, PacketKind::Request) {
                if let Ok(request) = CONTROL.decode(bytes) {
                    self.command(addr, request)?;
                } else {
                    self.endpoint.stats.rejected += 1;
                }
                continue;
            }
            let Some(slot) = self.slots.get(&addr) else {
                self.endpoint.stats.rejected += 1;
                continue;
            };
            if let Some(network) = &mut self.network
                && !network.recovering
            {
                network.schedule(true, self.game.ticks(), addr, slot.peer, bytes);
            } else if !Self::submit(&mut self.game, slot, bytes) {
                self.endpoint.stats.rejected += 1;
            }
        }
        self.endpoint.stats.budget_hits += 1;
        Ok(())
    }
    fn publish<S: Serialize>(
        &mut self,
        frame: ServerFrame,
        mut view: impl FnMut(&GameServer<G, I>, Peer) -> S,
    ) -> LocalResult<ServerFrame> {
        if frame.expired != 0 {
            let mut error = None;
            self.slots.retain(|&addr, slot| {
                if self.game.inputs().peer(slot.peer.player()) == Some(slot.peer) {
                    return true;
                }
                if let Some(network) = &mut self.network {
                    network.retire(slot.peer);
                }
                let reply = Receipt {
                    id: slot.attempt,
                    result: Reply::Closed,
                };
                if let Err(e) = self.endpoint.send(addr, CONTROL, &reply) {
                    error = Some(e);
                }
                false
            });
            if let Some(e) = error {
                return Err(e);
            }
        }
        let codec = self.game.codec();
        let mut first_error = None;
        for (&addr, slot) in &mut self.slots {
            if !frame.publish && !slot.initial {
                continue;
            }
            let snapshot: Snapshot<_> = self.game.snapshot(
                slot.peer,
                Body {
                    attempt: slot.attempt,
                    value: view(&self.game, slot.peer),
                },
            )?;
            let send = if let Some(network) = &mut self.network
                && !network.recovering
                && !slot.initial
            {
                codec
                    .encode(&snapshot, &mut self.endpoint.buffer)
                    .map(|bytes| {
                        network.schedule(false, frame.tick, addr, slot.peer, bytes);
                        false
                    })
                    .map_err(LocalError::from)
            } else {
                self.endpoint.send(addr, codec, &snapshot)
            };
            match send {
                Ok(true) => {
                    self.endpoint.stats.snapshots += 1;
                    slot.initial = false;
                }
                Ok(false) => {}
                Err(LocalError::Packet(NetError::Size)) => {
                    first_error.get_or_insert(LocalError::SnapshotSize {
                        player: slot.peer.player().0,
                        budget: codec.max_bytes(),
                    });
                }
                Err(error) => {
                    first_error.get_or_insert(error);
                }
            }
        }
        if let Some(network) = &mut self.network {
            for _ in 0..self.read_budget {
                let Some(packet) = network.snapshots.pop(frame.tick) else {
                    break;
                };
                let active = self
                    .slots
                    .get(&packet.addr)
                    .is_some_and(|s| s.peer == packet.peer);
                network.snapshots.delivered(active);
                if !active {
                    continue;
                }
                match Endpoint::send_bytes(
                    &self.endpoint.socket,
                    &mut self.endpoint.stats,
                    packet.addr,
                    &packet.bytes,
                ) {
                    Ok(true) => self.endpoint.stats.snapshots += 1,
                    Ok(false) => {}
                    Err(error) => {
                        first_error.get_or_insert(error);
                    }
                }
            }
        }
        // One oversized view must not suppress other players' snapshots.
        first_error.map_or(Ok(frame), Err)
    }
}
