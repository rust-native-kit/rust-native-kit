//! Player art is a six-frame horizontal strip. Use the same decoder in
//! packaging and live preview, without requiring a renderer at build time.
use std::{
    fs::File,
    io::{Cursor, Read},
    path::Path,
};

pub const FRAMES: u32 = 6;
const MAX_BYTES: usize = 4 * 1024 * 1024;
pub struct Strip {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub fn read(path: &Path) -> Result<Strip, String> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|f| f.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    decode(&bytes)
}

pub fn decode(bytes: &[u8]) -> Result<Strip, String> {
    if bytes.len() > MAX_BYTES {
        return Err("Player PNG exceeds 4 MiB".into());
    }
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_limits(png::Limits {
        bytes: 16 * 1024 * 1024,
    });
    decoder.set_ignore_text_chunk(true);
    decoder.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let (width, height) = reader.info().size();
    if !width.is_multiple_of(FRAMES)
        || width > FRAMES * 512
        || height > 512
        || reader.info().animation_control.is_some()
    {
        return Err("Use six equal frames in one row, up to 512 x 512 each".into());
    }
    let mut rgba = vec![0; reader.output_buffer_size().ok_or("Invalid PNG size")?];
    let info = reader.next_frame(&mut rgba).map_err(|e| e.to_string())?;
    reader.finish().map_err(|e| e.to_string())?;
    match info.color_type {
        png::ColorType::Rgba => (),
        png::ColorType::GrayscaleAlpha => {
            rgba = rgba
                .chunks_exact(2)
                .flat_map(|p| [p[0], p[0], p[0], p[1]])
                .collect();
        }
        _ => return Err("Expected an RGB or grayscale PNG".into()),
    }
    Ok(Strip {
        width,
        height,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn image(width: u32, height: u32, kind: png::ColorType) -> Vec<u8> {
        let mut data = Vec::new();
        let mut enc = png::Encoder::new(&mut data, width, height);
        enc.set_color(kind);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().unwrap();
        writer
            .write_image_data(&vec![22; (width * height) as usize * kind.samples()])
            .unwrap();
        writer.finish().unwrap();
        data
    }
    #[test]
    fn convert_six_frames_to_rgba() {
        for kind in [png::ColorType::Rgb, png::ColorType::Grayscale] {
            let s = decode(&image(60, 20, kind)).unwrap();
            assert_eq!((s.width, s.height), (60, 20));
            assert_eq!(s.rgba.len(), 60 * 20 * 4);
            assert_eq!(&s.rgba[..4], &[22, 22, 22, 255]);
        }
    }
    #[test]
    fn bad_or_oversized_strips_are_rejected() {
        let source = image(42, 9, png::ColorType::Rgba);
        assert!(decode(&source[..source.len() - 10]).is_err());
        assert!(decode(&image(20, 8, png::ColorType::Rgb)).is_err());
        assert!(decode(&image(6, 513, png::ColorType::Rgb)).is_err());
        assert!(decode(&vec![0; MAX_BYTES + 1]).is_err());
    }
}
