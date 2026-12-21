#![doc = include_str!("../README.md")]
use serde::{Deserialize, Serialize};
#[cfg(not(rnkit_vm_guest))]
mod channel;
#[cfg(not(rnkit_vm_guest))]
pub use channel::{GrpcClient, GrpcEndpoint};

/// Serializable errors for the RNKit API boundary, without metadata or body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum GrpcError {
    InvalidEndpoint,
    NoRuntime,
    Transport,
    Status(i32),
}
impl std::fmt::Display for GrpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "gRPC call failed ({self:?})")
    }
}
impl std::error::Error for GrpcError {}
#[cfg(not(rnkit_vm_guest))]
impl From<tonic::Status> for GrpcError {
    fn from(value: tonic::Status) -> Self {
        Self::Status(value.code() as i32)
    }
}
