use serde::{Deserialize, Serialize};

/// What the player feels in the hand, from nothing to the strongest. A phone
/// gives a tap, a game controller shakes, and other devices stay still.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum Feel {
    #[default]
    None,
    /// The next item of a list or a wheel.
    Select,
    /// A button, a small thing picked up.
    Light,
    /// A landing, an ordinary hit.
    Medium,
    /// An explosion, a strong hit.
    Heavy,
    /// A level or a quest is finished.
    Success,
    /// Little time or health is left.
    Warning,
    /// Lost, or not allowed.
    Failure,
}
impl Feel {
    pub const ALL: [Self; 8] = [
        Self::None,
        Self::Select,
        Self::Light,
        Self::Medium,
        Self::Heavy,
        Self::Success,
        Self::Warning,
        Self::Failure,
    ];
    /// The heavy and the light motor of a controller, 0 to 1, and for how
    /// many milliseconds.
    pub const fn rumble(self) -> (f32, f32, u64) {
        match self {
            Self::None => (0., 0., 0),
            Self::Select => (0., 0.2, 25),
            Self::Light => (0., 0.4, 45),
            Self::Medium => (0.35, 0.4, 90),
            Self::Heavy => (1., 0.7, 180),
            Self::Success => (0.15, 0.6, 160),
            Self::Warning => (0.5, 0.3, 200),
            Self::Failure => (0.8, 0.2, 260),
        }
    }
}
