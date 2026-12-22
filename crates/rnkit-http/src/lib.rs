#![doc = include_str!("../README.md")]
use serde::{Deserialize, Serialize};

#[cfg(not(rnkit_vm_guest))]
mod client;
#[cfg(not(rnkit_vm_guest))]
pub use client::{ApiClient, ApiRequest, ApiResponse, BearerSession};

/// Serializable error categories. No URL, authorization header or server text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ApiError {
    InvalidUrl,
    InvalidHeader,
    Encode,
    Decode,
    Timeout,
    Transport,
    Status(u16),
    ResponseTooLarge,
    SessionChanged,
    Authentication,
    NoRuntime,
}
impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Status(code) => write!(f, "HTTP {code}"),
            _ => write!(f, "HTTP request failed ({self:?})"),
        }
    }
}
impl std::error::Error for ApiError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransferDirection {
    Upload,
    Download,
}

/// Bytes submitted to the transport or received, per attempt. Browser
/// uploads report submission of the complete buffer, not server acknowledgement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TransferProgress {
    pub direction: TransferDirection,
    pub bytes: u64,
    pub total: Option<u64>,
    pub attempt: u8,
}
