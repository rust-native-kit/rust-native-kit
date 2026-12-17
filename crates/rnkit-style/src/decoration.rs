//! Optional two-stop fills, inset strokes and native elevation.
use crate::Color;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum GradientDirection {
    Down = 1,
    Right = 2,
    DownRight = 3,
    UpRight = 4,
}

/// Two opaque stops in physical coordinates. Logical direction changes
/// text order but leaves the lighting of a surface alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct LinearGradient {
    pub from: Color,
    pub to: Color,
    pub direction: GradientDirection,
}
impl LinearGradient {
    pub const fn new(from: Color, to: Color) -> Self {
        Self {
            from,
            to,
            direction: GradientDirection::Down,
        }
    }
    pub const fn direction(mut self, direction: GradientDirection) -> Self {
        self.direction = direction;
        self
    }
    pub const fn horizontal(self) -> Self {
        self.direction(GradientDirection::Right)
    }
    pub const fn diagonal(self) -> Self {
        self.direction(GradientDirection::DownRight)
    }
}

#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Decoration {
    pub fill: Option<Color>,
    pub gradient: Option<LinearGradient>,
    pub border: Option<(u16, Color)>,
    pub radius: u16,
    pub elevation: u16,
    /// Cut the children at the rounded edge.
    pub clip: bool,
}
impl Decoration {
    /// Fill or first stop and optional last stop, ARGB border and logical
    /// stroke width/radius, then direction, logical elevation and clipping.
    pub fn wire(self) -> [u64; 3] {
        let (first, last, axis) = match self.gradient {
            Some(g) => (g.from.argb(), g.to.argb(), g.direction as u64),
            None => (self.fill.map_or(0, Color::argb), 0, 0),
        };
        let (width, color) = self.border.map_or((0, 0), |(w, c)| (w, c.argb()));
        [
            u64::from(first) | (u64::from(last) << 32),
            u64::from(color) | (u64::from(width) << 32) | (u64::from(self.radius) << 48),
            axis | (u64::from(self.elevation) << 8) | (u64::from(self.clip) << 24),
        ]
    }
}
