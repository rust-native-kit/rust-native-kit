use crate::{InputBatch, InputFrame, NetError, NetResult, Receipt, Request, Snapshot, TickRate};
use serde::{Serialize, de::DeserializeOwned};

/// Distinct traffic classes keep replaceable state separate from transactions.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketKind {
    Input = 1,
    Snapshot = 2,
    Request = 3,
    Receipt = 4,
    Inputs = 5,
}
pub trait Packet {
    const KIND: PacketKind;
}
impl<T> Packet for InputFrame<T> {
    const KIND: PacketKind = PacketKind::Input;
}
impl<T> Packet for InputBatch<T> {
    const KIND: PacketKind = PacketKind::Inputs;
}
impl<T> Packet for Snapshot<T> {
    const KIND: PacketKind = PacketKind::Snapshot;
}
impl<T> Packet for Request<T> {
    const KIND: PacketKind = PacketKind::Request;
}
impl<T> Packet for Receipt<T> {
    const KIND: PacketKind = PacketKind::Receipt;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Protocol {
    /// Stable game-owned identifier. Change it when the packet schema changes.
    pub schema: u64,
    pub rate: TickRate,
}

/// A bounded, transport-independent envelope. Postcard writes directly into
/// caller storage. Select bounded, non-recursive value types for remote input.
/// A byte limit alone does not limit arbitrary custom Deserialize code.
#[derive(Debug, Clone, Copy)]
pub struct Codec {
    protocol: Protocol,
    max_bytes: usize,
}
impl Codec {
    const PREFIX: [u8; 5] = *b"RNGN\x01";
    pub const HEADER: usize = 20;
    pub const DEFAULT_BUDGET: usize = 1200;

    pub const fn new(protocol: Protocol) -> Self {
        Self {
            protocol,
            max_bytes: Self::DEFAULT_BUDGET,
        }
    }
    pub fn with_budget(mut self, max_bytes: usize) -> NetResult<Self> {
        if !(Self::HEADER + 1..=Self::HEADER + u16::MAX as usize).contains(&max_bytes) {
            return Err(NetError::Config);
        }
        self.max_bytes = max_bytes;
        Ok(self)
    }
    pub fn max_bytes(self) -> usize {
        self.max_bytes
    }
    pub fn protocol(self) -> Protocol {
        self.protocol
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn has_kind(bytes: &[u8], kind: PacketKind) -> bool {
        bytes.get(5) == Some(&(kind as u8))
    }

    /// Header layout is little endian. No padding or Rust layout is transmitted.
    pub fn encode<'a, M: Packet + Serialize>(
        &self,
        message: &M,
        buffer: &'a mut [u8],
    ) -> NetResult<&'a [u8]> {
        let end = self.max_bytes.min(buffer.len());
        if end < Self::HEADER {
            return Err(NetError::Size);
        }
        let (header, body) = buffer[..end].split_at_mut(Self::HEADER);
        let length = postcard::to_slice(message, body)
            .map_err(|e| match e {
                postcard::Error::SerializeBufferFull => NetError::Size,
                _ => NetError::Malformed,
            })?
            .len();
        header[..5].copy_from_slice(&Self::PREFIX);
        header[5] = M::KIND as u8;
        header[6..14].copy_from_slice(&self.protocol.schema.to_le_bytes());
        header[14..18].copy_from_slice(&self.protocol.rate.hz().to_le_bytes());
        header[18..].copy_from_slice(&(length as u16).to_le_bytes());
        Ok(&buffer[..Self::HEADER + length])
    }

    pub fn decode<M: Packet + DeserializeOwned>(&self, packet: &[u8]) -> NetResult<M> {
        if packet.len() > self.max_bytes {
            return Err(NetError::Size);
        }
        if packet.len() < Self::HEADER {
            return Err(NetError::Malformed);
        }
        if packet[..5] != Self::PREFIX || packet[6..14] != self.protocol.schema.to_le_bytes() {
            return Err(NetError::Schema);
        }
        if packet[5] != M::KIND as u8 {
            return Err(NetError::Kind);
        }
        if packet[14..18] != self.protocol.rate.hz().to_le_bytes() {
            return Err(NetError::Rate);
        }
        let body = &packet[Self::HEADER..];
        if body.len() != u16::from_le_bytes([packet[18], packet[19]]) as usize {
            return Err(NetError::Malformed);
        }
        let (value, extra) = postcard::take_from_bytes(body).map_err(|_| NetError::Malformed)?;
        if !extra.is_empty() {
            return Err(NetError::Malformed);
        }
        Ok(value)
    }
}
