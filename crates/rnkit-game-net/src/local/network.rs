//! Optional deterministic faults for a local development room. Queues hold
//! encoded packets only. Nothing is scheduled on a thread or outside the room.
use crate::Peer;
use serde::Serialize;
use std::{collections::BTreeMap, net::SocketAddr, sync::Arc};

/// A synthetic load case, independent of actual device/network conditions.
/// Only gameplay inputs and periodic snapshots are affected. Connection
/// setup, the initial view and the disconnect handshake stay on loopback.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum NetworkProfile {
    /// 50 ms in each direction, rounded up to whole simulation ticks.
    Delay,
    /// Vary one-way delay between 16 and 100 ms, lose and duplicate packets.
    Unstable,
    /// A 250 ms interruption every two seconds, otherwise 50 ms each way.
    Outage,
}
impl NetworkProfile {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Delay => "delay",
            Self::Unstable => "unstable",
            Self::Outage => "outage",
        }
    }
}
impl std::str::FromStr for NetworkProfile {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "delay" => Ok(Self::Delay),
            "unstable" => Ok(Self::Unstable),
            "outage" => Ok(Self::Outage),
            _ => Err("choose --network delay, unstable or outage"),
        }
    }
}

/// Synthetic effects in one direction. Actual socket drops remain visible
/// separately in [`super::Traffic`]. A released packet can still be stale.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct SimulatedTraffic {
    pub offered: u64,
    pub lost: u64,
    pub duplicates: u64,
    pub released: u64,
    /// Discarded after the original session was closed.
    pub retired: u64,
    /// Capacity drops, distinct from loss requested by the profile.
    pub overflow: u64,
    pub pending: usize,
    pub peak_pending: usize,
    pub max_delay_ticks: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct NetworkStats {
    pub profile: NetworkProfile,
    pub inputs: SimulatedTraffic,
    pub snapshots: SimulatedTraffic,
}

#[derive(Clone)]
pub(super) struct Datagram {
    pub addr: SocketAddr,
    pub peer: Peer,
    pub bytes: Arc<[u8]>,
    tick: u64,
}

#[derive(Default)]
pub(super) struct PacketQueue {
    packets: BTreeMap<(u64, u64), Datagram>,
    next: u64,
    stats: SimulatedTraffic,
}
impl PacketQueue {
    // At most 1,024 * MTU encoded bytes per direction plus metadata.
    const CAPACITY: usize = 1024;
    fn insert(&mut self, packet: Datagram, delay: u64) {
        if self.packets.len() >= Self::CAPACITY {
            self.stats.overflow += 1;
            return;
        }
        let due = packet.tick.saturating_add(delay);
        self.next = self.next.wrapping_add(1);
        self.packets.insert((due, self.next), packet);
        self.stats.pending = self.packets.len();
        self.stats.peak_pending = self.stats.pending.max(self.stats.peak_pending);
    }
    pub fn pop(&mut self, tick: u64) -> Option<Datagram> {
        let item = self.packets.first_entry()?;
        if item.key().0 > tick {
            return None;
        }
        let packet = item.remove();
        self.stats.pending = self.packets.len();
        self.stats.max_delay_ticks = self.stats.max_delay_ticks.max(tick - packet.tick);
        Some(packet)
    }
    pub fn delivered(&mut self, active: bool) {
        if active {
            self.stats.released += 1;
        } else {
            self.stats.retired += 1;
        }
    }
}

pub(super) struct Network {
    profile: NetworkProfile,
    hz: u64,
    start: u64,
    pub inputs: PacketQueue,
    pub snapshots: PacketQueue,
    pub recovering: bool,
}

impl Network {
    pub fn new(profile: NetworkProfile, hz: u32) -> Self {
        Self {
            profile,
            hz: hz.into(),
            start: 0,
            inputs: PacketQueue::default(),
            snapshots: PacketQueue::default(),
            recovering: false,
        }
    }
    pub fn stats(&self) -> NetworkStats {
        NetworkStats {
            profile: self.profile,
            inputs: self.inputs.stats,
            snapshots: self.snapshots.stats,
        }
    }
    pub fn retire(&mut self, peer: Peer) {
        for q in [&mut self.inputs, &mut self.snapshots] {
            q.packets.retain(|_, p| p.peer != peer);
            q.stats.retired += (q.stats.pending - q.packets.len()) as u64;
            q.stats.pending = q.packets.len();
        }
    }
    pub fn resume(&mut self, tick: u64) {
        self.start = tick;
        self.recovering = false;
    }

    pub fn schedule(
        &mut self,
        is_input: bool,
        tick: u64,
        addr: SocketAddr,
        peer: Peer,
        bytes: &[u8],
    ) {
        let queue = if is_input {
            &mut self.inputs
        } else {
            &mut self.snapshots
        };
        let elapsed = tick.saturating_sub(self.start);
        // Use game identity and ticks, never the OS-assigned port, clock,
        // hash iteration order or the order in which the two clients arrive.
        let phase = elapsed
            .wrapping_add(peer.player().0.wrapping_mul(5))
            .wrapping_add(if is_input { 0 } else { 7 });
        queue.stats.offered += 1;
        let (delay_ms, duplicate) = match self.profile {
            NetworkProfile::Delay => (50, false),
            NetworkProfile::Outage => {
                let phase = elapsed % (self.hz * 2);
                if (self.hz.div_ceil(4)..self.hz.div_ceil(2)).contains(&phase) {
                    queue.stats.lost += 1;
                    return;
                }
                (50, false)
            }
            NetworkProfile::Unstable => {
                if phase.is_multiple_of(17) {
                    queue.stats.lost += 1;
                    return;
                }
                let delay = match phase % 7 {
                    0 => 100,
                    1 => 16,
                    5 => 60,
                    _ => 50,
                };
                (delay, phase.is_multiple_of(13))
            }
        };
        let delay = (delay_ms * self.hz).div_ceil(1000);
        debug_assert!(bytes.len() <= super::MTU);
        let packet = Datagram {
            addr,
            peer,
            bytes: bytes.into(),
            tick,
        };
        if duplicate {
            queue.stats.duplicates += 1;
            queue.insert(packet.clone(), delay);
            queue.insert(packet, delay + 1);
        } else {
            queue.insert(packet, delay);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Limits, Motion, PlayerId, ServerInputs};
    #[test]
    fn saturation_is_bounded_stable_and_never_confused_with_simulated_loss() {
        let mut connections = ServerInputs::<Motion>::new(Limits::default());
        let peer = connections.connect(PlayerId(1)).unwrap();
        let other = connections.connect(PlayerId(2)).unwrap();
        let addr = SocketAddr::from((super::super::LOCAL, 7777));
        let mut link = Network::new(NetworkProfile::Delay, 120);
        for i in 0..PacketQueue::CAPACITY + 3 {
            link.schedule(
                true,
                0,
                addr,
                if i % 2 == 0 { peer } else { other },
                &i.to_le_bytes(),
            );
        }
        assert_eq!(link.stats().inputs.pending, 1024);
        assert_eq!(link.stats().inputs.overflow, 3);
        assert_eq!(link.stats().inputs.lost, 0);
        assert!(link.inputs.pop(5).is_none());
        link.retire(other);
        assert_eq!(link.stats().inputs.retired, 512);
        for i in (0..PacketQueue::CAPACITY).step_by(2) {
            let p = link.inputs.pop(6).unwrap();
            assert_eq!(p.peer, peer);
            assert_eq!(&*p.bytes, &i.to_le_bytes());
            link.inputs.delivered(true);
        }
        assert!(link.inputs.pop(6).is_none());
        assert_eq!(link.stats().inputs.released, 512);
        assert_eq!(link.stats().inputs.pending, 0);
        assert_eq!(link.stats().snapshots, SimulatedTraffic::default());
    }
}
