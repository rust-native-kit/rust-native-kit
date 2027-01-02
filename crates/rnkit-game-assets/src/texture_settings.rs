use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TextureSettings {
    pub srgb: bool,
    pub nearest: bool,
    pub mipmaps: bool,
    pub max_edge: Option<u32>,
    pub mobile_max_edge: Option<u32>,
}
impl Default for TextureSettings {
    fn default() -> Self {
        Self {
            srgb: true,
            nearest: false,
            mipmaps: true,
            max_edge: None,
            mobile_max_edge: None,
        }
    }
}
impl TextureSettings {
    /// The same source on the surface of a 3D shape. Import defaults suit
    /// sprites, but surfaces shrink in the distance and measurements such as
    /// bumps must not be read as colors.
    pub fn for_surface(self, color: bool) -> Self {
        Self {
            srgb: color,
            nearest: false,
            mipmaps: true,
            ..self
        }
    }
}
