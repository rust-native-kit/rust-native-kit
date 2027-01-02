//! Input shared by local controls, recordings and remote simulation.
use bevy::math::Vec2;

/// Continuous direction plus edge-triggered actions. Submit once per displayed frame.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Input {
    pub direction: Vec2,
    pub action: bool,
    pub secondary: bool,
    pub reset: bool,
}
impl Input {
    /// Touch regions in normalized screen space. The upper strip is for HUD actions.
    pub fn tap(&mut self, uv: Vec2) {
        if uv.x > 0.55 && uv.y > 0.16 {
            if uv.x > 0.76 && uv.y > 0.64 {
                self.secondary = true;
            } else {
                self.action = true;
            }
        }
    }
}

mod buffer;
pub use buffer::{PointerBuffer, PointerStats};
#[cfg(feature = "native")]
mod native;
#[cfg(feature = "native")]
pub use native::NativePointers;

mod actions;
pub use actions::{Action, Actions, Contact, PointerEvent};
