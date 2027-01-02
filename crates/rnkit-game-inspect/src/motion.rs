//! Portable results only. Frame sampling belongs to the renderer.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum MotionCheck {
    Compared {
        /// Number of primary-window readbacks, including the reference.
        frames: u8,
        samples: u32,
        changed: u32,
    },
    Uniform,
    Resized,
    Unsupported,
    TimedOut,
}

impl MotionCheck {
    pub const MIN_CHANGED: u32 = 8;
    pub const CHANNEL_DELTA: u8 = 16;
    /// A uniform stride caps retained data at 512² RGB samples per image.
    /// Limit the full readback itself to 16 megapixels.
    pub fn stride([width, height]: [u32; 2]) -> Option<u32> {
        let area = width.checked_mul(height)?;
        (width.max(height) <= 8192 && (1..=4096 * 4096).contains(&area))
            .then(|| width.max(height).div_ceil(512))
    }

    pub fn valid_for(self, pixels: [u32; 2]) -> bool {
        if let Self::Compared {
            frames,
            samples,
            changed,
        } = self
        {
            let Some(step) = Self::stride(pixels) else {
                return false;
            };
            (2..=3).contains(&frames)
                && changed <= samples
                && samples == pixels[0].div_ceil(step) * pixels[1].div_ceil(step)
        } else {
            true
        }
    }

    pub fn passed(self) -> bool {
        matches!(self, Self::Compared { changed, .. } if changed>=Self::MIN_CHANGED)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CaptureRequest;

    #[test]
    fn bounded_stride_and_consistent_counts() {
        for size in [[2424, 1080], [1, 1], [301, 801], [8192, 2048]] {
            let step = MotionCheck::stride(size).unwrap();
            let samples = size[0].div_ceil(step) * size[1].div_ceil(step);
            assert!(samples <= 512 * 512);
            assert!(
                MotionCheck::Compared {
                    frames: 2,
                    samples,
                    changed: samples
                }
                .valid_for(size)
            );
            assert!(
                !MotionCheck::Compared {
                    frames: 2,
                    samples,
                    changed: samples + 1
                }
                .valid_for(size)
            );
        }
        for size in [[0, 1], [u32::MAX, 2], [8192, 8192]] {
            assert_eq!(MotionCheck::stride(size), None);
        }
    }

    #[test]
    fn old_wire_format_stays_valid_and_motion_has_to_be_explicit() {
        let r = CaptureRequest {
            id: "abc-1".into(),
            frames: 200,
            warmup: 10,
            render_timing: false,
            gpu_passes: false,
            target_hz: None,
        };
        for verify in [true, false] {
            let text = r.encode_with_motion(verify).unwrap();
            assert_eq!(
                CaptureRequest::parse_with_motion(text.as_bytes()),
                Some((r.clone(), verify))
            );
            assert_eq!(CaptureRequest::parse(text.as_bytes()).is_some(), !verify);
        }
        for s in [
            "\"verify_motion\":1",
            "\"verify_motion\":true,\"verify_motion\":true",
            "\"mode\":1",
        ] {
            let data = r
                .encode_with_motion(false)
                .unwrap()
                .replacen('{', &format!("{{{s},"), 1);
            assert!(CaptureRequest::parse_with_motion(data.as_bytes()).is_none());
        }
    }
}
