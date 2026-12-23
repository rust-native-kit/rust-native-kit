//! A system that this package does not know yet, and the VM, which asks its
#![cfg_attr(rnkit_vm_guest, allow(dead_code))] // The host runs it.
//! host.
use crate::{OutputError, Picture};

pub(crate) async fn print(_: String, _: String) -> Result<(), OutputError> {
    Err(OutputError::Unsupported)
}
pub(crate) async fn copy(_: Vec<u8>, _: f32) -> Result<(), OutputError> {
    Err(OutputError::Unsupported)
}
pub(crate) async fn paste() -> Result<Option<Picture>, OutputError> {
    Err(OutputError::Unsupported)
}
pub(crate) async fn screen() -> Result<Picture, OutputError> {
    Err(OutputError::Unsupported)
}
