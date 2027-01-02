//! One conversion recipe for editor preview, development builds and packaging.
use crate::{Payload, Platform, TextureSettings, bundle::PAYLOAD_LIMIT};
fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}
use image::{ImageReader, Limits, Rgba, RgbaImage};
use std::io::{self, Cursor};

/// The standard Studio and starter limits. Games may choose a different
/// LoadingBudget and check their own entry scene with the low-level compiler.
pub const SPRITE_FRAME_BYTES: usize = 24 << 20;
pub const SPRITE_STAGING_BYTES: usize = 96 << 20;
pub const SPRITE_STAGING_REQUESTS: usize = 256;

fn reader(input: &[u8]) -> io::Result<ImageReader<Cursor<&[u8]>>> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(PAYLOAD_LIMIT as u64);
    let mut reader = ImageReader::new(Cursor::new(input)).with_guessed_format()?;
    reader.limits(limits);
    Ok(reader)
}

fn layout(
    (w, h): (u32, u32),
    target: Platform,
    settings: TextureSettings,
) -> io::Result<(Payload, usize)> {
    if !(1..=16384).contains(&w) || !(1..=16384).contains(&h) {
        return Err(invalid("image dimensions must be in 1..16384"));
    }
    if [settings.max_edge, settings.mobile_max_edge]
        .into_iter()
        .flatten()
        .any(|v| !(1..=8192).contains(&v))
    {
        return Err(invalid("texture dimensions must be in 1..8192"));
    }
    let edge = settings.max_edge.unwrap_or(4096);
    let edge = if target.mobile() {
        settings.mobile_max_edge.unwrap_or(1024).min(edge)
    } else {
        edge
    };

    let size = w.max(h);
    let scale = |n: u32| {
        if size <= edge {
            n
        } else {
            ((u64::from(n) * u64::from(edge) + u64::from(size) / 2) / u64::from(size)).max(1) as u32
        }
    };
    let (width, height) = (scale(w), scale(h));
    let mips = if settings.mipmaps {
        width.max(height).ilog2() + 1
    } else {
        1
    };
    let info = Payload::Rgba8 {
        width,
        height,
        mips,
        srgb: settings.srgb,
        nearest: settings.nearest,
    };
    let bytes = info
        .texture_bytes()
        .filter(|n| *n <= PAYLOAD_LIMIT)
        .ok_or_else(|| invalid("mip chain exceeds 256 MiB"))?;

    Ok((info, bytes))
}

/// Predict the post-conversion dimensions and bytes using only the header.
/// Use convert when verifying the content or checking for damaged pixels.
pub fn inspect(
    input: &[u8],
    target: Platform,
    settings: TextureSettings,
) -> io::Result<(Payload, usize)> {
    let size = reader(input)?
        .into_dimensions()
        .map_err(|e| invalid(e.to_string()))?;
    layout(size, target, settings)
}

pub fn convert(
    input: &[u8],
    target: Platform,
    settings: TextureSettings,
) -> io::Result<(Payload, Vec<u8>)> {
    let img = reader(input)?
        .decode()
        .map_err(|e| invalid(e.to_string()))?;
    let (info, bytes) = layout((img.width(), img.height()), target, settings)?;
    let Payload::Rgba8 {
        width,
        height,
        mips,
        ..
    } = info
    else {
        unreachable!()
    };
    let mut source = img.into_rgba8();
    if (width, height) != source.dimensions() {
        source = resample(&source, width, height, settings);
    }
    // With no mip chain we can hand the allocation directly to the renderer.
    if mips == 1 {
        return Ok((info, source.into_raw()));
    }
    let mut result = Vec::with_capacity(bytes);
    for level in 0..mips {
        result.extend_from_slice(source.as_raw());
        if level + 1 < mips {
            source = resample(
                &source,
                (source.width() / 2).max(1),
                (source.height() / 2).max(1),
                settings,
            );
        }
    }
    Ok((info, result))
}

/// [`convert`] for a surface, compressed for the graphics cards of a target.
/// A portable package may run anywhere and stays uncompressed.
pub fn convert_surface(
    input: &[u8],
    target: Platform,
    settings: TextureSettings,
    normal: bool,
) -> io::Result<(Payload, Vec<u8>)> {
    use crate::blocks::{BlockFormat, encode_image};
    let format = match target {
        Platform::Portable => return convert(input, target, settings),
        Platform::Ios | Platform::Android => BlockFormat::Astc4x4,
        Platform::Macos | Platform::Windows if normal => BlockFormat::Bc5,
        Platform::Macos | Platform::Windows => BlockFormat::Bc7,
    };
    let image = reader(input)?
        .decode()
        .map_err(|e| invalid(e.to_string()))?;
    let (info, _) = layout((image.width(), image.height()), target, settings)?;
    let Payload::Rgba8 { width, height, .. } = info else {
        unreachable!()
    };
    // Graphics cards want whole blocks.
    let [width, height] = [width, height].map(|v| v.div_ceil(4) * 4);
    let mips = width.max(height).ilog2() + 1;
    let mut bytes = Vec::new();
    for level in levels(image.into_rgba8(), (width, height), mips, settings) {
        let (w, h) = level.dimensions();
        bytes.extend(encode_image(format, level.as_raw(), w, h));
    }
    let payload = Payload::Blocks {
        width,
        height,
        mips,
        srgb: settings.srgb,
        format,
    };
    Ok((payload, bytes))
}

/// A picture in the given size and its smaller versions, largest first.
pub(crate) fn levels(
    mut image: RgbaImage,
    (width, height): (u32, u32),
    count: u32,
    settings: TextureSettings,
) -> Vec<RgbaImage> {
    if image.dimensions() != (width, height) {
        image = resample(&image, width, height, settings);
    }
    let mut levels = vec![image];
    for _ in 1..count {
        let last = levels.last().expect("starts with one");
        let size = |n: u32| (n / 2).max(1);
        let next = resample(last, size(last.width()), size(last.height()), settings);
        levels.push(next);
    }
    levels
}

fn encode(linear: f32) -> u8 {
    let s = if linear <= 0.0031308 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1. / 2.4) - 0.055
    };
    (s * 255.).round() as u8
}
/// Area filter including the final row and column of odd-sized textures.
/// Color maps are filtered in linear light with premultiplied alpha.
/// Data maps preserve four independent channels, including zero-alpha values.
fn resample(img: &RgbaImage, w: u32, h: u32, settings: TextureSettings) -> RgbaImage {
    if settings.nearest {
        return image::imageops::resize(img, w, h, image::imageops::FilterType::Nearest);
    }
    let sx = img.width() as f32 / w as f32;
    let sy = img.height() as f32 / h as f32;
    let lookup: [f32; 256] = std::array::from_fn(|i| {
        let c = i as f32 / 255.;
        if !settings.srgb {
            c
        } else if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    RgbaImage::from_fn(w, h, |x, y| {
        let x0 = x as f32 * sx;
        let x1 = (x + 1) as f32 * sx;
        let y0 = y as f32 * sy;
        let y1 = (y + 1) as f32 * sy;
        let mut color = [0.; 3];
        let mut alpha = 0.;
        let mut area = 0.;
        for row in y0 as u32..(y1.ceil() as u32).min(img.height()) {
            let fy = (y1.min(row as f32 + 1.) - y0.max(row as f32)).max(0.);
            for col in x0 as u32..(x1.ceil() as u32).min(img.width()) {
                let weight = fy * (x1.min(col as f32 + 1.) - x0.max(col as f32)).max(0.);
                let p = img.get_pixel(col, row).0;
                let a = p[3] as f32 / 255.;
                area += weight;
                alpha += a * weight;
                let factor = if settings.srgb { weight * a } else { weight };
                for i in 0..3 {
                    color[i] += lookup[p[i] as usize] * factor;
                }
            }
        }
        let [r, g, b] = color.map(|c| {
            if settings.srgb {
                encode(c / alpha.max(1e-9))
            } else {
                (c * 255. / area).round() as u8
            }
        });
        Rgba([r, g, b, (255. * alpha / area).round() as u8])
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn odd_edges_contribute_and_transparent_green_does_not_bleed() {
        let mut pixels = RgbaImage::from_pixel(3, 1, Rgba([0, 255, 0, 0]));
        pixels.put_pixel(2, 0, Rgba([255, 0, 0, 255]));
        let result = resample(&pixels, 1, 1, TextureSettings::default());
        assert_eq!(result.get_pixel(0, 0).0, [255, 0, 0, 85]);
        let data = resample(
            &pixels,
            1,
            1,
            TextureSettings {
                srgb: false,
                ..Default::default()
            },
        );
        assert_eq!(data.get_pixel(0, 0).0, [85, 170, 0, 85]);
    }
}
