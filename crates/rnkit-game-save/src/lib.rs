//! Versioned, recoverable local saves. The frame loop snapshots ordinary
//! state, never ECS or graphics handles. For a nonblocking caller, hand owned
//! snapshots to SaveWriter. The checksum detects accidental corruption only.
#![forbid(unsafe_code)]
mod away;
pub use away::Away;
mod file;
mod slot;
mod worker;

pub use file::{
    FileGuard, atomic_write, atomic_write_with, backup_path, checked_replace, checked_replace_if,
    read_bounded,
};
pub use serde_json::{self, Value};
pub use slot::{Error, Loaded, Revision, SaveData, Slot, Source};
pub use worker::{SaveWriter, SubmitError, Ticket};
#[cfg(test)]
mod tests;
pub use serde;
mod checkpoint;
pub use checkpoint::Checkpoints;
mod json;
pub use json::unique_json;
