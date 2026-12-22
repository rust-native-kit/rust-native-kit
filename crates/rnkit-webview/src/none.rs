//! A system without a screen of the kit, such as the Linux of a test server.
use crate::{Command, Links, WebError, WebEvent, WebSource};
use rust_native::{Hook, Native, NativeEvent, NativeProp};
use tokio::sync::oneshot::Receiver;

pub(crate) fn view(_: NativeProp<WebSource>, _: u64, _: Links, _: NativeEvent<WebEvent>) -> Native {
    Native::new(Hook::new(()))
}
pub(crate) fn command(_: u64, _: Command) -> Result<(), WebError> {
    Err(WebError::NotShown)
}
pub(crate) fn evaluate(_: u64, _: String) -> Result<Receiver<Result<String, WebError>>, WebError> {
    Err(WebError::NotShown)
}
