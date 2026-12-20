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

/// Two sRGB stops in physical coordinates. Logical direction changes
/// text order but leaves the lighting of a surface alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct LinearGradient {
    pub from: Color,
    pub to: Color,
    pub direction: GradientDirection,
    pub alpha: [u8; 2],
}
impl LinearGradient {
    pub const fn new(from: Color, to: Color) -> Self {
        Self {
            from,
            to,
            direction: GradientDirection::Down,
            alpha: [255; 2],
        }
    }
    /// Preserve independent opacity at both stops, including transparent black.
    pub const fn rgba(from: crate::Rgba, to: crate::Rgba) -> Self {
        Self {
            from: from.color,
            to: to.color,
            direction: GradientDirection::Down,
            alpha: [from.alpha, to.alpha],
        }
    }
    pub fn stops(self) -> [u32; 2] {
        [
            self.from.with_alpha(self.alpha[0]).argb(),
            self.to.with_alpha(self.alpha[1]).argb(),
        ]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct SurfaceShadow {
    pub argb: u32,
    pub blur: u16,
    pub x: i16,
    pub y: i16,
}

#[doc(hidden)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Decoration {
    pub fill: Option<Color>,
    pub gradient: Option<LinearGradient>,
    pub border: Option<(u16, Color)>,
    pub radius: u16,
    pub corners: Option<[u16; 4]>,
    pub continuous: bool,
    pub shadow: Option<SurfaceShadow>,
    pub elevation: u16,
    /// Cut the children at the rounded edge.
    pub clip: bool,
}
impl Decoration {
    pub fn radii(self) -> [u16; 4] {
        self.corners.unwrap_or([self.radius; 4])
    }
    /// Extra style data for native adapters. Corner order is clockwise from top left.
    pub fn effects(self) -> [u64; 3] {
        let [a, b, c, d] = self.radii().map(u64::from);
        let mut flags = u64::from(self.continuous) << 63;
        let mut offset = 0;
        if let Some(s) = self.shadow {
            flags |= (1u64 << 62) | u64::from(s.argb) | (u64::from(s.blur) << 32);
            offset = u64::from(s.x as u16) | (u64::from(s.y as u16) << 16);
        }
        [a | (b << 16) | (c << 32) | (d << 48), flags, offset]
    }

    /// Fill or first stop and optional last stop, ARGB border and logical
    /// stroke width/radius, then direction, logical elevation and clipping.
    pub fn wire(self) -> [u64; 3] {
        let (first, last, axis) = match self.gradient {
            Some(g) => {
                let [a, b] = g.stops();
                (a, b, g.direction as u64)
            }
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
