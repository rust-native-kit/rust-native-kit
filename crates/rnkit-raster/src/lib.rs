#![doc = include_str!("../README.md")]

#[cfg(target_os = "android")]
#[path = "android.rs"]
mod target;
#[cfg(target_os = "ios")]
#[path = "ios.rs"]
mod target;
#[cfg(not(any(target_os = "ios", target_os = "android")))]
#[path = "none.rs"]
mod target;

/// Which letters to use. A family that the system does not have becomes the
/// font of the system.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Face {
    pub family: String,
    /// Drawn thicker where the font has no bold letters of its own.
    pub bold: bool,
    /// Slanted where the font has no italic letters of its own.
    pub italic: bool,
    /// Move pairs such as `AV` closer, as the font asks for.
    pub kerning: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Join {
    #[default]
    Miter,
    Round,
    Bevel,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Cap {
    #[default]
    Butt,
    Round,
    Square,
}
/// Only the outline of the letters.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Outline {
    /// In parts of the size of the letters.
    pub width: f32,
    pub join: Join,
    pub cap: Cap,
}

/// Letters as pixels, without the space around them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Letters {
    pub width: u32,
    pub height: u32,
    /// From the start of the baseline to the first pixel.
    pub left: i32,
    pub top: i32,
    /// Whether some letters bring their own colors, such as emoji.
    pub color: bool,
    /// How much each pixel is covered, one byte each. With `color` it is red,
    /// green, blue and alpha, and the colors are not multiplied by the alpha.
    pub pixels: Vec<u8>,
}

impl Face {
    pub fn new(family: impl Into<String>) -> Self {
        Self {
            family: family.into(),
            ..Self::default()
        }
    }

    /// Where each UTF-16 unit of a line starts, and where the last one ends,
    /// for letters of size 1. They stand in the same places at every size.
    pub fn positions(&self, text: &str) -> Vec<f64> {
        target::positions(self, text)
    }

    /// How wide a line is for letters of size 1.
    pub fn width(&self, text: &str) -> f64 {
        self.positions(text).last().copied().unwrap_or_default()
    }

    /// The box that the letters cover, for letters of size 1: left, top, right
    /// and bottom from the start of the baseline.
    pub fn bounds(&self, text: &str) -> [f64; 4] {
        target::bounds(self, text)
    }

    /// Draw a line with letters of so many pixels. It is empty for text that
    /// shows nothing or needs more than 4096 pixels on a side.
    pub fn draw(&self, text: &str, size: f32, outline: Option<Outline>) -> Letters {
        target::draw(self, text, size, outline)
    }
}

/// Rows of pixels: red, green, blue and alpha, the colors not multiplied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Read a picture file and make it exactly this large. A turn that a camera
/// noted in the file is not applied.
pub fn decode(file: &[u8], width: u32, height: u32) -> Option<Picture> {
    if width == 0 || height == 0 {
        return None;
    }
    let rgba = target::decode(file, width, height)?;
    (rgba.len() == width as usize * height as usize * 4).then_some(Picture {
        width,
        height,
        rgba,
    })
}

/// Read a photo the way it was held, with about `most` pixels at most.
pub fn decode_photo(file: &[u8], most: u64) -> Option<Picture> {
    let (width, height, rgba) = target::photo(file, most.max(1) as f64)?;
    Some(Picture {
        width,
        height,
        rgba,
    })
}

/// From letters drawn in black, each pixel 0xAARRGGBB with its colors not
/// multiplied.
#[cfg(any(target_os = "ios", target_os = "android"))]
fn letters([left, top]: [i32; 2], [width, height]: [u32; 2], argb: &[u32]) -> Letters {
    let colored = |p: &u32| p >> 24 > 0 && (p >> 16 | p >> 8 | p) & 255 > 8;
    let color = argb.iter().any(colored);
    let pixels = if color {
        let rgba = argb.iter().map(|p| p.rotate_left(8).to_be_bytes());
        rgba.flatten().collect()
    } else {
        argb.iter().map(|p| (p >> 24) as u8).collect()
    };
    Letters {
        width,
        height,
        left,
        top,
        color,
        pixels,
    }
}
