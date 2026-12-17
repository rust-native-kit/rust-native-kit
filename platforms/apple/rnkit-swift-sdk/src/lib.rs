//! Generated calls to Swift-only APIs. Select SDK modules with Cargo features.
//!
//! Every handle owns one retained Swift box and stays on its creating thread.
//! Inputs borrow Rust storage until a synchronous call returns. Owned results,
//! nil, availability, throwing errors and actor isolation have separate paths.
//! Like the raw platform bindings, each generated call is unsafe because
//! Swift's declaration cannot describe every SDK precondition.

#![cfg(any(target_os = "macos", target_os = "ios"))]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(clippy::undocumented_unsafe_blocks)]

#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The current version of the OS predates this API.
    Unavailable,
    /// A main-actor call was attempted from another thread.
    MainThreadRequired,
    /// The framework threw an error, with its Swift description.
    Thrown(String),
    /// The SDK rejected the supplied native value.
    InvalidArgument,
    /// The bridge did not supply a value matching the generated signature.
    InvalidResult,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unavailable => f.write_str("the installed OS does not provide this Swift API"),
            Self::MainThreadRequired => f.write_str("this Swift call requires the main thread"),
            Self::Thrown(message) => f.write_str(message),
            Self::InvalidArgument => f.write_str("invalid Swift argument"),
            Self::InvalidResult => f.write_str("unexpected Swift bridge result"),
        }
    }
}
impl std::error::Error for Error {}

macro_rules! geometry {
    ($name:ident { $($field:ident),+ }) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        #[repr(C)]
        pub struct $name { $(pub $field:f64),+ }
    };
}
geometry!(Point { x, y });
geometry!(Size { width, height });
geometry!(Vector { dx, dy });
geometry!(Rect {
    x,
    y,
    width,
    height
});
geometry!(AffineTransform { a, b, c, d, tx, ty });
geometry!(ClosedRange { lower, upper });

impl AffineTransform {
    pub const IDENTITY: Self = Self {
        a: 1.,
        b: 0.,
        c: 0.,
        d: 1.,
        tx: 0.,
        ty: 0.,
    };
}

/// A Swift Date expressed in seconds since the Unix epoch.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct Date(pub f64);

#[cfg(rnkit_swift_modules)]
mod ffi;
#[cfg(rnkit_swift_modules)]
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

/// Native Swift hashing state shared by all framework features. Like
/// Swift's Hasher, the result is not stable across process launches.
#[cfg(rnkit_swift_modules)]
#[derive(Debug)]
#[repr(transparent)]
pub struct SwiftHasher(pub(crate) ffi::Handle);

#[cfg(rnkit_swift_modules)]
impl SwiftHasher {
    pub fn begin() -> Self {
        Self(ffi::Handle::hasher())
    }
    pub fn finish(&self) -> isize {
        self.0.hash_value()
    }
}
