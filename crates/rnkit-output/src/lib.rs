#![doc = include_str!("../README.md")]
use rust_native::api;
use serde::{Deserialize, Serialize};
use std::fmt;

#[cfg(all(not(rnkit_vm_guest), any(target_os = "ios", target_os = "android")))]
mod slot;
#[cfg(all(not(rnkit_vm_guest), target_os = "android"))]
#[path = "android.rs"]
mod target;
#[cfg(all(not(rnkit_vm_guest), target_os = "ios"))]
#[path = "ios.rs"]
mod target;
#[cfg(any(rnkit_vm_guest, not(any(target_os = "ios", target_os = "android"))))]
#[path = "none.rs"]
mod target;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OutputError {
    /// This system cannot do it, no window is open, or another tool packaged
    /// the app without this package.
    Unsupported,
    /// What the system said.
    Failed(String),
}
impl fmt::Display for OutputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported => f.write_str("this device cannot do it"),
            Self::Failed(why) => f.write_str(why),
        }
    }
}
impl std::error::Error for OutputError {}

/// A picture of the clipboard or of the screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Picture {
    /// The PNG file.
    #[serde(with = "whole")]
    pub png: Vec<u8>,
    /// In pixels.
    pub width: u32,
    pub height: u32,
    /// Whether this app put it on the clipboard, with [`copy_picture`]. It is
    /// false for the screen.
    pub own: bool,
}

#[api]
async fn print_file(name: String, path: String) -> Result<(), OutputError> {
    target::print(name, path).await
}
#[api]
async fn put_picture(picture: Picture, scale: f32) -> Result<(), OutputError> {
    target::copy(picture.png, scale).await
}
#[api]
async fn take_picture() -> Result<Option<Picture>, OutputError> {
    target::paste().await
}
#[api]
async fn photograph() -> Result<Picture, OutputError> {
    target::screen().await
}

/// Show the print window of the system for a PDF file on the device. `name` is
/// what the printer calls it. It answers when the window has closed and nothing
/// reads the file any more, whether or not the person has printed it.
pub async fn print(name: impl Into<String>, path: impl Into<String>) -> Result<(), OutputError> {
    print_file(name.into(), path.into()).await
}

/// Put a PNG file on the clipboard. `scale` says how many of its pixels one
/// unit of a screen has, as 2.0 for a picture with twice the detail; other apps
/// on iOS show it in that size.
pub async fn copy_picture(png: Vec<u8>, scale: f32) -> Result<(), OutputError> {
    let picture = Picture {
        png,
        width: 0,
        height: 0,
        own: true,
    };
    put_picture(picture, scale).await
}

/// The picture on the clipboard, if there is one. iOS asks the person when it
/// comes from another app. Android makes one with more than 4096 pixels on a
/// side smaller.
pub async fn copied_picture() -> Result<Option<Picture>, OutputError> {
    take_picture().await
}

/// What the window of the app shows now, without the bars and windows of the
/// system that lie over it.
pub async fn screen_picture() -> Result<Picture, OutputError> {
    photograph().await
}

/// All bytes at once. One by one takes long on its way through the VM.
mod whole {
    use serde::{Deserializer, Serializer, de};
    pub fn serialize<S: Serializer>(bytes: &[u8], to: S) -> Result<S::Ok, S::Error> {
        to.serialize_bytes(bytes)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<u8>, D::Error> {
        struct Whole;
        impl de::Visitor<'_> for Whole {
            type Value = Vec<u8>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("bytes")
            }
            fn visit_bytes<E: de::Error>(self, bytes: &[u8]) -> Result<Vec<u8>, E> {
                Ok(bytes.to_vec())
            }
            fn visit_byte_buf<E: de::Error>(self, bytes: Vec<u8>) -> Result<Vec<u8>, E> {
                Ok(bytes)
            }
        }
        from.deserialize_byte_buf(Whole)
    }
}
