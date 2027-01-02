//! Fixed-tick multiplayer building blocks shared by RNKit clients and servers.
//!
//! A transport authenticates a player and owns each connection. Only the
//! server maps that connection to a [Peer]. Packet and gameplay validation
//! happen before changing authoritative state. Only the optional local test
//! adapters open sockets, on IPv4 loopback when explicitly started.
//! Use [ServerPlugin] with RNKit's GameTick or drive [ServerInputs] directly.
#![forbid(unsafe_code)]

pub use rnkit_game_core::TickRate;
use serde::{Deserialize, Serialize};
use thiserror::Error;

mod authority;
mod batch;
#[cfg(feature = "lightyear")]
pub mod lightyear;
pub use authority::{GameServer, ServerConfig, ServerFrame, ServerMetrics};
pub use batch::InputBatch;
#[cfg(not(target_arch = "wasm32"))]
mod local;
#[cfg(not(target_arch = "wasm32"))]
pub use local::{
    LocalClient, LocalError, LocalResult, LocalServer, NetworkCheck, NetworkPhase, NetworkProfile,
    NetworkStats, PairCheck, SimulatedTraffic, Traffic,
};
mod interpolation;
pub use interpolation::Interpolation;
mod ordered;
mod prediction;
mod server;
mod wire;

pub use ordered::{Outbox, Receipt, Receipts, Request};
pub use prediction::{Bracket, History, Prediction};
pub use server::{
    ClientInput, Limits, Motion, Peer, PlayerStep, ServerInputs, ServerPlugin, ServerStats,
};
pub use wire::{Codec, Packet, PacketKind, Protocol};

/// Server-assigned identity. A transport must resolve it independently of
/// client-provided fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PlayerId(pub u64);

/// Monotonic within a single server instance. Not an authentication token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StreamId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputFrame<I> {
    pub stream: StreamId,
    pub sequence: u64,
    pub input: I,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snapshot<S> {
    pub stream: StreamId,
    /// Number of completed simulation ticks, including empty ticks.
    pub tick: u64,
    /// Last input consumed for this connection. Zero before the first input.
    pub acknowledged: u64,
    pub state: S,
}

impl<S> Snapshot<S> {
    /// Project a player's state while preserving the authoritative stream,
    /// tick and acknowledged sequence for client prediction.
    pub fn map_state<T>(self, project: impl FnOnce(S) -> T) -> Snapshot<T> {
        Snapshot {
            stream: self.stream,
            tick: self.tick,
            acknowledged: self.acknowledged,
            state: project(self.state),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum NetError {
    #[error("the configured limit or tick frequency is invalid")]
    Config,
    #[error("a player already owns an active connection")]
    AlreadyConnected,
    #[error("the connection is closed or has been replaced")]
    Disconnected,
    #[error("old or duplicate sequence")]
    Stale,
    #[error("sequence is outside the allowed window")]
    Sequence,
    #[error("bounded queue is full")]
    Full,
    #[error("the input violates the allowed range")]
    Input,
    #[error("packet exceeds the configured byte budget")]
    Size,
    #[error("invalid packet encoding or length")]
    Malformed,
    #[error("different application schema or wire version")]
    Schema,
    #[error("different simulation tick frequency")]
    Rate,
    #[error("unexpected packet type for this channel")]
    Kind,
}

pub type NetResult<T> = Result<T, NetError>;
