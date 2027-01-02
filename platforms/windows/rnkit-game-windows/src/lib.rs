//! Native WinUI 3 game surfaces, and graphics times for every game.
#![cfg(windows)]
#[cfg(feature = "view")]
mod panel;
#[cfg(feature = "view")]
mod presentation;
#[cfg(feature = "view")]
mod surface;
#[cfg(feature = "present")]
mod times;
#[cfg(feature = "view")]
pub use panel::game_view_scoped;
#[cfg(feature = "view")]
pub use presentation::{DisplayedFrame, PresentationSample, PresentationStats};
#[cfg(feature = "present")]
pub use times::{Completed, Submitted, host_time, observe_gpu};
