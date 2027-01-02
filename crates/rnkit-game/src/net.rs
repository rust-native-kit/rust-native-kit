//! Playing together, whatever the server is written in and however the
//! messages travel.
//!
//! Every part stands alone. Use one, or all of them:
//!
//! - [`Predicted`] shows what the player does at once, and takes over what the
//!   server decides.
//! - [`Together`] computes the whole game on every device and sends only the
//!   inputs. It corrects itself when an input arrives late.
//! - [`Smooth`] fills the time between two updates from somebody else.
//! - [`Peers`] knows who is here, and gives each of them a place.
//! - [`Sent`] and [`Received`] deliver everything, once and in order, over a
//!   connection that loses or swaps messages. [`Newest`] skips what is late.
//! - `Link` connects a game to the outside without stopping it. It needs the
//!   feature `net`, and speaks WebSocket, UDP or anything else that is async.
//!   With the feature `quic` it also speaks QUIC, which is UDP with encryption.
//!
//! None of them knows your messages. Write those the way your server does.
mod delivery;
#[cfg(all(feature = "net", not(target_family = "wasm")))]
mod link;
mod peers;
mod predicted;
#[cfg(all(feature = "quic", not(target_family = "wasm")))]
mod quic;
mod smooth;
mod together;

pub use delivery::{Newest, Received, Sent};
#[cfg(all(feature = "net", not(target_family = "wasm")))]
pub(crate) use link::Aside;
#[cfg(all(feature = "net", not(target_family = "wasm")))]
pub use link::{Event, Link, Packet, Wire};
pub use peers::{Joined, Peers};
pub use predicted::Predicted;
#[cfg(all(feature = "quic", not(target_family = "wasm")))]
pub use quic::Quic;
pub use smooth::Smooth;
pub use together::Together;
