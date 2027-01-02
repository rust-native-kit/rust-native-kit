//! Opt-in IPv4 loopback transport for development and integration tests.
//! There is no authentication or Internet listener here. Only send fixed,
//! non-recursive data types with bounded decoding and validation costs.
use crate::{Codec, NetError, Packet, PlayerId, Protocol, StreamId, TickRate};
use serde::{Deserialize, Serialize};
use std::{
    io,
    net::{Ipv4Addr, SocketAddr, UdpSocket},
};
use thiserror::Error;

mod check;
mod client;
mod host;
mod network;
pub use check::{NetworkCheck, NetworkPhase, PairCheck};
pub use client::LocalClient;
pub use host::LocalServer;
pub use network::{NetworkProfile, NetworkStats, SimulatedTraffic};

pub type LocalResult<T> = Result<T, LocalError>;

#[derive(Debug, Error)]
pub enum LocalError {
    #[error(transparent)]
    Packet(#[from] NetError),
    #[error("loopback UDP failed: {0}")]
    Io(#[from] io::Error),
    #[error("no response on 127.0.0.1:{0} for 5s; start the project server or reconnect")]
    Timeout(u16),
    #[error(
        "server expects schema {server}, client uses {client}; rebuild both from the same project"
    )]
    Schema { server: u64, client: u64 },
    #[error("server runs at {server} Hz, client at {client} Hz; match the simulation rates")]
    Rate { server: u32, client: u32 },
    #[error("two-client check failed while {0}")]
    Check(&'static str),
    #[error("local server has no free player slots")]
    Full,
    #[error(
        "local UDP requires a fresh server, one network profile at most and a packet budget of at most 1200 bytes"
    )]
    Config,
    #[error("snapshot for player {player} exceeds {budget} bytes; reduce the per-player view")]
    SnapshotSize { player: u64, budget: usize },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Traffic {
    pub received: u64,
    pub sent: u64,
    pub bytes_in: u64,
    pub bytes_out: u64,
    /// Malformed, stale, invalid or refused inbound packets.
    pub rejected: u64,
    /// Outbound datagrams skipped when the local socket was busy.
    pub dropped: u64,
    /// Number of times the per-poll work budget was fully consumed.
    pub budget_hits: u64,
    pub snapshots: u64,
}

// Use a stable control envelope before the application schema is agreed on.
// This lets a wrong project or tick rate fail with a useful diagnostic.
const CONTROL: Codec = Codec::new(Protocol {
    schema: u64::from_le_bytes(*b"RNKloc02"),
    rate: TickRate::HZ_60,
});
const MTU: usize = Codec::DEFAULT_BUDGET;
const LOCAL: Ipv4Addr = Ipv4Addr::LOCALHOST;

#[derive(Serialize, Deserialize)]
enum Command {
    Join { schema: u64, hz: u32 },
    Leave,
}
#[derive(Serialize, Deserialize)]
enum Reply {
    Joined { player: PlayerId, stream: StreamId },
    Full,
    Schema(u64),
    Rate(u32),
    Closed,
}
// An attempt identifies this local socket lifetime, not an account.
#[derive(Serialize, Deserialize)]
struct Body<T> {
    attempt: u64,
    value: T,
}
impl<T: Packet> Packet for Body<T> {
    const KIND: crate::PacketKind = T::KIND;
}

struct Endpoint {
    socket: UdpSocket,
    stats: Traffic,
    buffer: [u8; MTU + 1],
}
impl Endpoint {
    fn bind(port: u16) -> io::Result<Self> {
        let socket = UdpSocket::bind((LOCAL, port))?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            stats: Traffic::default(),
            // One extra byte prevents silent truncation to a valid packet.
            buffer: [0; MTU + 1],
        })
    }
    fn send<M: Packet + Serialize>(
        &mut self,
        to: SocketAddr,
        codec: Codec,
        message: &M,
    ) -> LocalResult<bool> {
        let bytes = codec.encode(message, &mut self.buffer)?;
        Self::send_bytes(&self.socket, &mut self.stats, to, bytes)
    }
    fn send_bytes(
        socket: &UdpSocket,
        stats: &mut Traffic,
        to: SocketAddr,
        bytes: &[u8],
    ) -> LocalResult<bool> {
        match socket.send_to(bytes, to) {
            Ok(n) if n == bytes.len() => {
                stats.sent += 1;
                stats.bytes_out += n as u64;
                Ok(true)
            }
            Err(e) if !temporary(&e) => Err(e.into()),
            _ => {
                stats.dropped += 1;
                Ok(false)
            }
        }
    }
    // Empty packets count against the read budget, including WSAEMSGSIZE.
    fn read(&mut self) -> io::Result<Option<(SocketAddr, &[u8])>> {
        match self.socket.recv_from(&mut self.buffer) {
            Ok((n, addr)) => {
                self.stats.received += 1;
                self.stats.bytes_in += n as u64;
                Ok(Some((addr, &self.buffer[..n])))
            }
            Err(e) if temporary(&e) => Ok(None),
            #[cfg(windows)]
            Err(e) if e.raw_os_error() == Some(10040) => {
                self.stats.received += 1;
                Ok(Some((SocketAddr::from((LOCAL, 0)), &[])))
            }
            Err(e) => Err(e),
        }
    }
}
fn temporary(e: &io::Error) -> bool {
    // Windows can report a delayed UDP port-unreachable on a later read.
    matches!(
        e.kind(),
        io::ErrorKind::WouldBlock
            | io::ErrorKind::Interrupted
            | io::ErrorKind::ConnectionRefused
            | io::ErrorKind::ConnectionReset
    )
}
