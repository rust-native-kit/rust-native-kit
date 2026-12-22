use crate::PushError;

pub(crate) fn start() {}
pub(crate) fn quiet(_: bool) {}
pub(crate) fn unregister() {}
pub(crate) fn register() -> Result<(), PushError> {
    Err(PushError::Unsupported)
}
