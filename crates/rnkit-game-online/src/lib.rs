//! Play over the Internet. Connections are QUIC with TLS 1.3, so everything is
//! encrypted and a phone keeps its connection when it changes networks.
//!
//! [`OnlineServer`] and [`OnlineClient`] have the methods of the local pair in
//! `rnkit-game-net`. The rules, prediction and snapshots of a game stay the
//! same. What is added is who somebody is: every player signs in, and the
//! server gives the same account the same place.
#![forbid(unsafe_code)]
use rnkit_game_net::NetError;
use serde::{Deserialize, Serialize};
use std::{io, time::Duration};
use thiserror::Error;

#[cfg(test)]
mod attacks;
mod client;
mod host;
mod identity;
mod limits;
mod store;
mod trust;
pub use client::{OnlineClient, Status};
pub use host::{AccountEvent, OnlineConfig, OnlineServer, OnlineTraffic};
pub use identity::{Account, Credential, DeviceKey, Gate, TicketKey};
pub use store::AccountStore;
pub use trust::{Certificate, Fingerprint, Trust};

pub type OnlineResult<T> = Result<T, OnlineError>;

#[derive(Debug, Error)]
pub enum OnlineError {
    #[error(transparent)]
    Packet(#[from] NetError),
    #[error("network or file access failed: {0}")]
    Io(#[from] io::Error),
    #[error("{0}")]
    Certificate(String),
    #[error("cannot find the server {0}. Check the address and the connection")]
    Address(String),
    #[error("no secure connection to the server: {0}")]
    Connection(String),
    #[error("the server did not accept the sign-in. Sign in again")]
    Denied,
    #[error("the server is full")]
    Full,
    #[error("the same account signed in somewhere else")]
    Replaced,
    #[error("server expects schema {server}, client uses {client}. Update the game")]
    Schema { server: u64, client: u64 },
    #[error("server runs at {server} Hz, client at {client} Hz")]
    Rate { server: u32, client: u32 },
    #[error("snapshot for player {player} exceeds {budget} bytes. Reduce the per-player view")]
    SnapshotSize { player: u64, budget: usize },
    #[error("use a packet budget of at most {max} bytes, at least one place and a fresh server")]
    Config { max: usize },
}

/// Largest game packet. It fits every path that QUIC supports.
pub const PACKET_BYTES: usize = 1100;
/// Name of the protocol in the TLS handshake.
const ALPN: &[u8] = b"rnkit-game/1";
const GREETING_BYTES: usize = 8 * 1024;
const GREETING_TIME: Duration = Duration::from_secs(6);
/// Without any packet for this long, a connection is lost.
const IDLE: Duration = Duration::from_secs(10);

#[derive(Serialize, Deserialize)]
struct Hello {
    schema: u64,
    hz: u32,
    credential: Credential,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
enum Welcome {
    Joined { player: u64, stream: u64 },
    Denied,
    Full,
    Schema(u64),
    Rate(u32),
}
/// A receiver that a game scene or a resource can hold. It is only read by
/// whoever owns it, so the lock is never taken.
struct Inbox<T>(std::sync::Mutex<std::sync::mpsc::Receiver<T>>);
impl<T> Inbox<T> {
    fn new(receiver: std::sync::mpsc::Receiver<T>) -> Self {
        Self(std::sync::Mutex::new(receiver))
    }
    fn try_recv(&mut self) -> Result<T, std::sync::mpsc::TryRecvError> {
        self.0
            .get_mut()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .try_recv()
    }
}

/// Reasons for closing, as QUIC application codes.
mod close {
    pub const LEFT: u32 = 0;
    pub const REPLACED: u32 = 1;
    pub const EXPIRED: u32 = 2;
    pub const REFUSED: u32 = 3;
    pub const STOPPED: u32 = 4;
}

fn encode<T: Serialize>(value: &T) -> OnlineResult<Vec<u8>> {
    postcard::to_allocvec(value).map_err(|_| NetError::Malformed.into())
}
fn decode<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> OnlineResult<T> {
    match postcard::take_from_bytes(bytes) {
        Ok((value, [])) => Ok(value),
        _ => Err(NetError::Malformed.into()),
    }
}
fn transport(server: bool) -> quinn::TransportConfig {
    let mut config = quinn::TransportConfig::default();
    config
        .max_idle_timeout(Some(quinn::IdleTimeout::from(quinn::VarInt::from_u32(
            IDLE.as_millis() as u32,
        ))))
        .keep_alive_interval((!server).then_some(Duration::from_secs(2)))
        // One stream for the greeting. The game uses datagrams.
        .max_concurrent_bidi_streams(u8::from(server).into())
        .max_concurrent_uni_streams(0_u8.into())
        .stream_receive_window((GREETING_BYTES as u32).into())
        .receive_window((GREETING_BYTES as u32 * 2).into())
        .datagram_receive_buffer_size(Some(64 * 1024))
        .datagram_send_buffer_size(64 * 1024);
    config
}
