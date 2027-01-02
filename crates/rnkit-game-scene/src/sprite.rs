//! Format shared by the editor, server, asset compiler and 2D renderer.
//! Coordinates start at the top left of a sheet and run left to right.
use super::{AssetId, SceneDocument, SceneError, SceneResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpriteImage {
    #[serde(rename = "$asset")]
    pub id: AssetId,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpritePlayback {
    #[default]
    Loop,
    Once,
    PingPong,
}

fn one() -> u16 {
    1
}
fn speed() -> u16 {
    12
}
fn white() -> [u8; 3] {
    [255; 3]
}
fn opaque() -> u8 {
    255
}

/// A single image by default. For a sheet, set columns and rows. A zero
/// frame count means all remaining cells. A zero rate holds the first cell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sprite2D {
    pub image: SpriteImage,
    #[serde(default = "one")]
    pub columns: u16,
    #[serde(default = "one")]
    pub rows: u16,
    #[serde(default)]
    pub first: u32,
    #[serde(default)]
    pub frames: u32,
    #[serde(default = "speed")]
    pub fps: u16,
    #[serde(default)]
    pub playback: SpritePlayback,
    #[serde(default)]
    pub flip_x: bool,
    #[serde(default)]
    pub flip_y: bool,
    /// sRGB tint.
    #[serde(default = "white")]
    pub tint: [u8; 3],
    /// Straight alpha, 0 through 255.
    #[serde(default = "opaque")]
    pub opacity: u8,
    /// Width / height of the whole source. Zero fills the unit square.
    /// Persisted so simulations and tools can compute bounds without a GPU.
    #[serde(default)]
    pub aspect: f32,
}
impl Sprite2D {
    pub const KEY: &'static str = "rnkit.sprite";
    pub fn new(id: AssetId) -> Self {
        Self {
            image: SpriteImage { id },
            columns: 1,
            rows: 1,
            first: 0,
            frames: 0,
            fps: speed(),
            playback: SpritePlayback::Loop,
            flip_x: false,
            flip_y: false,
            tint: white(),
            opacity: opaque(),
            aspect: 0.,
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        let cells = u32::from(self.columns) * u32::from(self.rows);
        let image = &self.image.id;
        if !(1..=8192).contains(&self.columns) || !(1..=8192).contains(&self.rows) {
            return Err(format!("{image} needs 1 to 8192 columns and rows"));
        }
        if self.first >= cells || self.frames > cells - self.first {
            return Err(format!(
                "{image} has {cells} cells. Choose a first cell from 0 to {} and a frame count within the sheet (0 for all remaining).",
                cells - 1
            ));
        }
        if self.fps > 240 {
            return Err(format!("{image} needs 0 to 240 frames per second"));
        }
        if self.aspect != 0. && !(1. / 16384. ..=16384.).contains(&self.aspect) {
            return Err(format!(
                "{image} needs a positive source aspect ratio or 0 for stretch"
            ));
        }
        Ok(())
    }
    /// World units before the owning node's transform. The longer side is 1.
    pub fn size(&self) -> [f32; 2] {
        if self.aspect == 0. {
            return [1.; 2];
        }
        let ratio = self.aspect * f32::from(self.rows.max(1)) / f32::from(self.columns.max(1));
        if ratio >= 1. {
            [1., ratio.recip()]
        } else {
            [ratio, 1.]
        }
    }
    pub fn frame_count(&self) -> u32 {
        let available = (u32::from(self.columns) * u32::from(self.rows)).saturating_sub(self.first);
        if self.frames == 0 {
            available
        } else {
            self.frames.min(available)
        }
    }
    /// Integer time makes a seek equivalent to sampling every preceding tick.
    pub fn frame_at(&self, tick: u64, tick_hz: u32) -> u32 {
        let n = self.frame_count();
        if n <= 1 || self.fps == 0 || tick_hz == 0 {
            return self.first;
        }
        let elapsed = u128::from(tick) * u128::from(self.fps) / u128::from(tick_hz);
        let offset = match self.playback {
            SpritePlayback::Once => elapsed.min(u128::from(n - 1)) as u32,
            SpritePlayback::Loop => (elapsed % u128::from(n)) as u32,
            SpritePlayback::PingPong => {
                let end = n - 1;
                let phase = (elapsed % (2 * u128::from(end))) as u32;
                end - phase.abs_diff(end)
            }
        };
        self.first + offset
    }
    /// Normalized texture bounds. Flips reverse only the texture coordinates.
    pub fn uv_at(&self, tick: u64, tick_hz: u32) -> [[f32; 2]; 2] {
        self.uv_of(self.frame_at(tick, tick_hz))
    }
    /// Texture bounds of a given cell.
    pub fn uv_of(&self, cell: u32) -> [[f32; 2]; 2] {
        let columns = u32::from(self.columns.max(1));
        let rows = u32::from(self.rows.max(1));
        let x = (cell % columns) as f32;
        let y = (cell / columns) as f32;
        let mut min = [x / columns as f32, y / rows as f32];
        let mut max = [(x + 1.) / columns as f32, (y + 1.) / rows as f32];
        if self.flip_x {
            std::mem::swap(&mut min[0], &mut max[0]);
        }
        if self.flip_y {
            std::mem::swap(&mut min[1], &mut max[1]);
        }
        [min, max]
    }
}
impl SceneDocument {
    /// Minimum dimensions for each unique texture referenced by this scene,
    /// including hidden nodes that can become visible during play.
    pub fn sprite_grids(&self) -> SceneResult<BTreeMap<AssetId, [u32; 2]>> {
        let mut grids = BTreeMap::new();
        for (id, node) in self.nodes() {
            if let Some(map) = self.tilemap(id)?
                && let Some(sheet) = map.sheet()
            {
                let size = grids.entry(sheet.image.id.clone()).or_insert([0u32; 2]);
                size[0] = size[0].max(sheet.columns.into());
                size[1] = size[1].max(sheet.rows.into());
            }
            if let Some(sprite) = node.read::<Sprite2D>(Sprite2D::KEY)? {
                sprite
                    .validate()
                    .map_err(|e| SceneError::Component(id, e))?;
                let size = grids.entry(sprite.image.id).or_insert([0u32; 2]);
                size[0] = size[0].max(sprite.columns.into());
                size[1] = size[1].max(sprite.rows.into());
            }
        }
        Ok(grids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sheet() -> Sprite2D {
        Sprite2D {
            columns: 4,
            rows: 2,
            first: 2,
            frames: 3,
            aspect: 2.,
            ..Sprite2D::new("hero.run".parse().unwrap())
        }
    }
    #[test]
    fn sheet_time_matches_across_tick_rates_and_huge_seeks() {
        let mut p = sheet();
        for (mode, expected) in [
            (SpritePlayback::Loop, [2, 3, 4, 2, 3, 4]),
            (SpritePlayback::Once, [2, 3, 4, 4, 4, 4]),
            (SpritePlayback::PingPong, [2, 3, 4, 3, 2, 3]),
        ] {
            p.playback = mode;
            for hz in [24, 60, 120, 240] {
                assert_eq!(
                    std::array::from_fn::<_, 6, _>(
                        |i| p.frame_at(i as u64 * u64::from(hz) / 12, hz)
                    ),
                    expected
                );
                assert!((2..=4).contains(&p.frame_at(u64::MAX, hz)));
            }
            for i in 0..600 {
                assert_eq!(p.frame_at(i, 60), p.frame_at(i * 2, 120));
            }
        }
        p.fps = 0;
        assert_eq!(p.frame_at(u64::MAX, 60), 2);
    }
    #[test]
    fn flips_follow_cell_boundaries_and_source_aspect() {
        let mut p = sheet();
        assert_eq!(p.size(), [1., 1.]);
        assert_eq!(p.uv_at(9, 60), [[0.75, 0.], [1., 0.5]]);
        p.flip_x = true;
        p.flip_y = true;
        assert_eq!(p.uv_at(10, 60), [[0.25, 1.], [0., 0.5]]);
        p.aspect = 1.;
        assert_eq!(p.size(), [0.5, 1.]);
        p.aspect = 4.;
        assert_eq!(p.size(), [1., 0.5]);
    }
    #[test]
    fn minimal_image_and_invalid_grid_have_clear_defaults_and_errors() {
        let mut p: Sprite2D = serde_json::from_str(r#"{"image":{"$asset":"sky"}}"#).unwrap();
        assert_eq!(p, Sprite2D::new("sky".parse().unwrap()));
        assert_eq!(p.frame_at(u64::MAX, 120), 0);
        p.first = u32::MAX;
        assert!(p.validate().unwrap_err().contains("sky"));
        p.first = 0;
        p.frames = u32::MAX;
        assert!(p.validate().is_err());
        p.frames = 0;
        p.columns = 0;
        assert!(p.validate().is_err());
        p.columns = 1;
        p.fps = 241;
        assert!(p.validate().is_err());
        p.fps = 12;
        p.aspect = f32::NAN;
        assert!(p.validate().is_err());
    }
}
