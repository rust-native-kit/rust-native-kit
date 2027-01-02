//! Short clip loading budgets. Manifest resolution is shared with textures.
mod settings;
#[cfg(feature = "audio")]
use super::AssetId;
#[cfg(feature = "audio")]
use rnkit_game_save::read_bounded;
pub use settings::{SoundBus, SoundSettings};
#[cfg(feature = "audio")]
use std::{io, path::Path};
#[cfg(feature = "audio")]
fn invalid(msg: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.into())
}

#[cfg(feature = "audio")]
use rnkit_game_audio::Clip;

/// Limits for loading a collection of short clips. Successful loads consume
/// the remaining count and PCM bytes. Streaming tracks have their own limits.
#[cfg(feature = "audio")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClipBudget {
    pub clips_left: usize,
    pub pcm_bytes_left: usize,
    pub max_file_bytes: usize,
    pub max_frames_per_clip: usize,
}
#[cfg(feature = "audio")]
impl Default for ClipBudget {
    fn default() -> Self {
        Self {
            clips_left: 256,
            pcm_bytes_left: 32 << 20,
            max_file_bytes: 16 << 20,
            max_frames_per_clip: 480_000,
        }
    }
}
#[cfg(feature = "audio")]
impl ClipBudget {
    fn frame_limit(&self) -> io::Result<usize> {
        let frames = self
            .max_frames_per_clip
            .min(self.pcm_bytes_left / std::mem::size_of::<[f32; 2]>());
        if self.clips_left == 0 || frames == 0 {
            return Err(invalid("Short clip count or PCM budget exhausted"));
        }
        Ok(frames)
    }
    /// Account for the same stereo PCM as the runtime without retaining
    /// decoded samples. A failed validation leaves this budget unchanged.
    pub fn check_file(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        let limit = self.frame_limit()?;
        let data = read_bounded(path, self.max_file_bytes)?;
        let info = rnkit_game_audio::validate(&data, limit as u64)?;
        // validate is bounded by both the frame count and remaining bytes.
        self.pcm_bytes_left -= info.frames as usize * std::mem::size_of::<[f32; 2]>();
        self.clips_left -= 1;
        Ok(())
    }
    fn decode(&mut self, read: impl FnOnce(usize) -> io::Result<Clip>) -> io::Result<Clip> {
        let clip = read(self.frame_limit()?)?;
        self.pcm_bytes_left -= clip.bytes();
        self.clips_left -= 1;
        Ok(clip)
    }
    pub fn load_file(&mut self, path: impl AsRef<Path>) -> io::Result<Clip> {
        let max = self.max_file_bytes;
        self.decode(|frames| Clip::decode(&read_bounded(path, max)?, frames))
    }
    pub fn load_bundle<R: io::Read + io::Seek>(
        &mut self,
        bundle: &mut super::Bundle<R>,
        id: &AssetId,
    ) -> io::Result<Clip> {
        let record = bundle
            .index()
            .get(id.as_str())
            .ok_or_else(|| invalid(format!("Missing clip {id}")))?;
        if !matches!(record.payload, super::Payload::Audio) {
            return Err(invalid(format!("{id} is not an audio clip")));
        }
        if record.size.max(record.stored) as usize > self.max_file_bytes {
            return Err(invalid(format!("{id} exceeds the short clip byte limit")));
        }
        self.decode(|frames| bundle.load(id.as_str())?.into_clip(frames))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn empty_source_lists_do_no_io() {
        assert!(
            crate::texture_paths("missing", "absent.json", [])
                .unwrap()
                .is_empty()
        );
        assert!(
            crate::sound_paths("missing", "absent.json", [])
                .unwrap()
                .is_empty()
        );
    }
}
