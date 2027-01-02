//! Paint values carry no layout state or platform resources.

mod decoration;
mod typography;
pub use decoration::{Decoration, GradientDirection, LinearGradient, SurfaceShadow};
pub use typography::{Font, FontWeight, TextAlign, TextStyle};

/// Opaque sRGB. The native protocol reserves zero for the system default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Color(pub u8, pub u8, pub u8);

impl Color {
    pub const WHITE: Self = Self(255, 255, 255);

    pub const fn rgb(red: u8, green: u8, blue: u8) -> Self {
        Self(red, green, blue)
    }

    /// With an alpha from 0, which is clear, to 255. For a background, shadows
    /// and the ends of a gradient.
    pub const fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Rgba {
        Self(red, green, blue).with_alpha(alpha)
    }

    pub const fn argb(self) -> u32 {
        u32::from_be_bytes([255, self.0, self.1, self.2])
    }
}

/// Affects an existing surface. Does not clip children or change hit testing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Paint {
    pub background: Option<Color>,
    pub foreground: Option<Color>,
    pub radius: u16,
}

/// Straight alpha in sRGB. Native adapters premultiply only if required.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba {
    pub color: Color,
    pub alpha: u8,
}
impl Color {
    pub const fn with_alpha(self, alpha: u8) -> Rgba {
        Rgba { color: self, alpha }
    }
    pub fn opacity(self, opacity: f32) -> Rgba {
        self.with_alpha((opacity.clamp(0., 1.) * 255.).round() as u8)
    }
}
impl Rgba {
    pub const fn argb(self) -> u32 {
        u32::from_be_bytes([self.alpha, self.color.0, self.color.1, self.color.2])
    }
}
impl From<Color> for Rgba {
    fn from(color: Color) -> Self {
        color.with_alpha(255)
    }
}

/// A typed adaptive value. Use plain Rust fields to group and override tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token<T> {
    light: T,
    dark: T,
    contrast: Option<(T, T)>,
}
impl<T: Copy> Token<T> {
    pub const fn new(light: T, dark: T) -> Self {
        Self {
            light,
            dark,
            contrast: None,
        }
    }
    pub const fn high_contrast(mut self, light: T, dark: T) -> Self {
        self.contrast = Some((light, dark));
        self
    }
    pub fn resolve(self, appearance: rnkit_layout::Appearance) -> T {
        let (light, dark) = if appearance.high_contrast {
            self.contrast.unwrap_or((self.light, self.dark))
        } else {
            (self.light, self.dark)
        };
        match appearance.scheme {
            rnkit_layout::ColorScheme::Light => light,
            rnkit_layout::ColorScheme::Dark => dark,
        }
    }
}
pub type ColorToken = Token<Color>;
