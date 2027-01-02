//! Check only the game's primary window after timing and display sampling.
//! GPU readbacks are asynchronous. Never block a frame or save the image.
use crate::inspect::MotionCheck;
use bevy::{
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
};
use std::{
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};

type ColorSample = [u8; 3];
type Readback = Arc<OnceLock<Result<Sample, MotionCheck>>>;

struct Sample {
    pixels: Vec<ColorSample>,
    detailed: bool,
}

fn differs(a: &ColorSample, b: &ColorSample) -> bool {
    a.iter()
        .zip(b)
        .any(|(x, y)| x.abs_diff(*y) >= MotionCheck::CHANNEL_DELTA)
}

impl Sample {
    fn read(image: &Image, expected: [u32; 2]) -> Result<Self, MotionCheck> {
        let desc = &image.texture_descriptor;
        if [desc.size.width, desc.size.height] != expected {
            return Err(MotionCheck::Resized);
        }
        if desc.size.depth_or_array_layers != 1 {
            return Err(MotionCheck::Unsupported);
        }
        let bgra = match desc.format {
            TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb => true,
            TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb => false,
            _ => return Err(MotionCheck::Unsupported),
        };
        let step = MotionCheck::stride(expected).ok_or(MotionCheck::Unsupported)? as usize;
        let [width, height] = expected.map(|n| n as usize);
        let bytes = image
            .data
            .as_deref()
            .filter(|v| v.len() == width * height * 4)
            .ok_or(MotionCheck::Unsupported)?;
        let mut pixels = Vec::with_capacity(width.div_ceil(step) * height.div_ceil(step));
        for row in bytes.chunks_exact(width * 4).step_by(step) {
            for pixel in row.chunks_exact(4).step_by(step) {
                let [mut r, g, mut b, _] = [pixel[0], pixel[1], pixel[2], pixel[3]];
                if bgra {
                    std::mem::swap(&mut r, &mut b);
                }
                pixels.push([r, g, b]);
            }
        }
        // A uniform clear color changing over time does not prove that
        // any scene content was drawn.
        let detailed = pixels.iter().any(|rgb| differs(&pixels[0], rgb));
        Ok(Self { pixels, detailed })
    }

    fn compare(&self, other: &Self, frames: u8) -> MotionCheck {
        if self.pixels.len() != other.pixels.len() {
            return MotionCheck::Resized;
        }
        if !self.detailed || !other.detailed {
            return MotionCheck::Uniform;
        }
        let changed = self
            .pixels
            .iter()
            .zip(&other.pixels)
            .filter(|(a, b)| differs(a, b))
            .count();
        MotionCheck::Compared {
            frames,
            samples: self.pixels.len() as u32,
            changed: changed as u32,
        }
    }
}

fn request(commands: &mut Commands, size: [u32; 2]) -> Readback {
    let data = Readback::default();
    let output = data.clone();
    commands
        .spawn(Screenshot::primary_window())
        .observe(move |event: On<ScreenshotCaptured>| {
            let _ = output.set(Sample::read(&event.image, size));
        });
    data
}

#[derive(Default)]
pub(super) struct Probe {
    start: Option<Instant>,
    first: Option<Readback>,
    next: Option<Readback>,
    due: Option<Instant>,
    retried: bool,
}
impl Probe {
    pub(super) fn poll(
        &mut self,
        commands: &mut Commands,
        size: [u32; 2],
        current: Option<[u32; 2]>,
    ) -> Option<MotionCheck> {
        if MotionCheck::stride(size).is_none() {
            return Some(MotionCheck::Unsupported);
        }
        if current != Some(size) {
            return Some(MotionCheck::Resized);
        }
        let now = Instant::now();
        if now.saturating_duration_since(*self.start.get_or_insert(now)) >= Duration::from_secs(5) {
            return Some(MotionCheck::TimedOut);
        }
        let first = self.first.get_or_insert_with(|| request(commands, size));
        let reference = match first.get()? {
            Ok(s) => s,
            Err(status) => return Some(*status),
        };
        if now < *self.due.get_or_insert(now + Duration::from_millis(170)) {
            return None;
        }
        let next = self.next.get_or_insert_with(|| request(commands, size));
        let result = match next.get()? {
            Ok(sample) => reference.compare(sample, if self.retried { 3 } else { 2 }),
            Err(status) => return Some(*status),
        };
        // Retry once at a different interval to reduce periodic aliasing.
        if !self.retried && !result.passed() {
            self.next = None;
            self.due = Some(now + Duration::from_millis(310));
            self.retried = true;
            return None;
        }
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(data: &[u8], bgra: bool) -> Sample {
        let mut im = Image::default();
        im.texture_descriptor.size.width = 4;
        im.texture_descriptor.size.height = 4;
        im.texture_descriptor.format = if bgra {
            TextureFormat::Bgra8UnormSrgb
        } else {
            TextureFormat::Rgba8UnormSrgb
        };
        im.data = Some(data.to_vec());
        Sample::read(&im, [4, 4]).unwrap()
    }

    #[test]
    fn compares_color_not_alpha_padding_or_channel_order() {
        let mut bytes = [0u8; 64];
        for rgb in bytes.chunks_exact_mut(4).take(8) {
            rgb[0] = 128;
        }
        let a = read(&bytes, false);
        for rgb in bytes.chunks_exact_mut(4) {
            rgb[3] = 255;
            rgb.swap(0, 2);
            rgb[1] = 6;
        }
        let b = read(&bytes, true);
        assert!(!a.compare(&b, 2).passed());
        for rgb in bytes.chunks_exact_mut(4).take(8) {
            rgb[1] = 64;
        }
        assert!(a.compare(&read(&bytes, true), 2).passed());
        assert_eq!(
            read(&[0; 64], false).compare(&read(&[255; 64], false), 3),
            MotionCheck::Uniform
        );
        assert!(matches!(
            Sample::read(&Image::default(), [17, 13]),
            Err(MotionCheck::Resized)
        ));
    }
}
