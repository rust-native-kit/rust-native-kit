//! A system that this package does not know yet.
use crate::{AudioInput, AvError};
use std::path::Path;

pub(crate) fn inputs() -> Vec<AudioInput> {
    Vec::new()
}
pub(crate) enum Microphone {}
impl Microphone {
    pub fn open(_: Option<&str>, _: u32) -> Result<Self, AvError> {
        Err(AvError::Unsupported)
    }
    pub fn heard(&self) -> usize {
        match *self {}
    }
    pub fn finish(self) -> Vec<i16> {
        match self {}
    }
}
pub(crate) enum Writer {}
impl Writer {
    pub fn new(_: &Path, _: [u32; 2], _: u32) -> Result<Self, AvError> {
        Err(AvError::Unsupported)
    }
    pub fn takes(&mut self, _: bool) -> Result<bool, AvError> {
        match *self {}
    }
    pub fn picture(&mut self, _: &[u8], _: f64) -> Result<(), AvError> {
        match *self {}
    }
    pub fn sound(&mut self, _: &[i16]) -> Result<(), AvError> {
        match *self {}
    }
    pub fn end_pictures(&mut self) {
        match *self {}
    }
    pub fn finish(self, _: f64) -> Result<(), AvError> {
        match self {}
    }
}
pub(crate) fn decode(_: &Path) -> Option<Vec<i16>> {
    None
}
