//! A system without a screen of the kit, such as the Linux of a test server.
use crate::{Look, MediaError, Order, PlayerStatus, RecorderStatus, Recording};
use rust_native::{Hook, Native, NativeEvent, NativeProp};

pub(crate) fn open(_: u64, _: NativeEvent<PlayerStatus>) {}
pub(crate) fn order(_: u64, _: Order) {}
pub(crate) fn close(_: u64) {}
pub(crate) fn video(_: NativeProp<Look>, _: u64) -> Native {
    Native::new(Hook::new(()))
}
pub(crate) async fn record(_: u64, _: NativeEvent<RecorderStatus>) -> Result<(), MediaError> {
    Err(MediaError::Unsupported)
}
pub(crate) async fn finish(_: u64) -> Result<Recording, MediaError> {
    Err(MediaError::NotReady)
}
pub(crate) fn cancel(_: u64) {}
