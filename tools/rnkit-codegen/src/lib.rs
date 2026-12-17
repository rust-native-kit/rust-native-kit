//! SDK declaration extraction for generated bindings. Runs on the build
//! machine only. An application never depends on this crate.
pub mod android;
pub mod apple;
pub mod changes;
mod classfile;
mod json;
mod rust;
pub mod web;
pub mod windows;
mod zip;

use std::fmt;

#[derive(Debug)]
pub struct Error(pub(crate) String);

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.0)
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self(error.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn err<T>(message: impl Into<String>) -> Result<T> {
    Err(Error(message.into()))
}
