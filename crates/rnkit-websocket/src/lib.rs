#![doc = include_str!("../README.md")]
use serde::{Deserialize, Serialize};
#[cfg(not(rnkit_vm_guest))]
mod socket;
#[cfg(not(rnkit_vm_guest))]
pub use socket::{Socket, SocketConnection};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SocketState {
    Connecting,
    Open,
    Waiting { attempt: u32 },
    Paused,
    Closed,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SocketMessage {
    Text(String),
    Binary(Vec<u8>),
}
impl SocketMessage {
    pub fn len(&self) -> usize {
        match self {
            Self::Text(t) => t.len(),
            Self::Binary(b) => b.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SocketError {
    InvalidUrl,
    NoRuntime,
    Transport,
    Timeout,
    Rejected(u16),
    Closed(Option<u16>),
    NotConnected,
    QueueFull,
    Lagged(u64),
    TooLarge,
    Encode,
    Decode,
}
impl std::fmt::Display for SocketError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "WebSocket error ({self:?})")
    }
}
impl std::error::Error for SocketError {}
