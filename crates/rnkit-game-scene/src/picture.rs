//! How the camera turns the light of a 3D scene into a picture.
use crate::{NodeId, SceneError, SceneResult};
use serde::{Deserialize, Serialize};

/// How bright light becomes color. All of them keep highlights from clipping.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    /// Close to the eye. Bright colors stay believable.
    #[default]
    Natural,
    /// More contrast and warmth, like film.
    Film,
    /// Soft, with muted highlights.
    Soft,
    /// Colors as they were authored, for products and flat styles.
    Exact,
}
/// How stair steps along edges are smoothed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Smoothing {
    /// Over several pictures on computers, cheaply on phones.
    #[default]
    Auto,
    Off,
    /// Cheapest. Slightly blurs textures.
    Fast,
    /// Clean edges without blur.
    Sharp,
    /// Also calms far details that would flicker while the camera moves.
    Steady,
}

/// Camera effects of the whole 3D scene. At most one. The defaults suit most
/// games, and expensive effects adapt to the graphics quality of the device.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Picture {
    /// Brighter or darker in photographic stops.
    pub exposure: f32,
    /// Adjust to dark and bright places like the eye.
    pub auto_exposure: bool,
    pub tone: Tone,
    pub smoothing: Smoothing,
    /// Restores details that smoothing softens.
    pub sharpen: f32,
    /// Glow around bright things.
    pub bloom: f32,
    /// Soft shade where surfaces meet, and in folds.
    pub occlusion: bool,
    /// Small shadows right at the contact that a shadow map is too coarse for.
    pub contact_shadows: bool,
    pub saturation: f32,
    pub contrast: f32,
    /// From cold (-1) to warm (1).
    pub warmth: f32,
    /// Darker corners.
    pub vignette: f32,
    /// Color fringes near the edges, as in a cheap lens.
    pub fringe: f32,
    pub motion_blur: f32,
    /// Meters to what is sharp. 0 keeps everything sharp.
    pub focus: f32,
    /// Opening of the lens in f-stops. Smaller blurs more.
    pub aperture: f32,
}
impl Default for Picture {
    fn default() -> Self {
        Self {
            exposure: 0.,
            auto_exposure: false,
            tone: Tone::Natural,
            smoothing: Smoothing::Auto,
            sharpen: 0.3,
            bloom: 0.3,
            occlusion: true,
            contact_shadows: true,
            saturation: 1.,
            contrast: 1.,
            warmth: 0.,
            vignette: 0.,
            fringe: 0.,
            motion_blur: 0.,
            focus: 0.,
            aperture: 2.8,
        }
    }
}
impl Picture {
    pub const KEY: &'static str = "rnkit.picture";

    pub fn validate(&self) -> Result<(), String> {
        for (name, value, lo, hi) in [
            ("exposure", self.exposure, -10., 10.),
            ("sharpen", self.sharpen, 0., 1.),
            ("bloom", self.bloom, 0., 1.),
            ("saturation", self.saturation, 0., 2.),
            ("contrast", self.contrast, 0.5, 2.),
            ("warmth", self.warmth, -1., 1.),
            ("vignette", self.vignette, 0., 1.),
            ("fringe", self.fringe, 0., 1.),
            ("motion_blur", self.motion_blur, 0., 1.),
            ("focus", self.focus, 0., 100000.),
            ("aperture", self.aperture, 0.1, 64.),
        ] {
            if !(lo..=hi).contains(&value) {
                return Err(format!("Set {name} between {lo} and {hi}."));
            }
        }
        Ok(())
    }
    pub(crate) fn read(
        id: NodeId,
        name: &str,
        value: &serde_json::Value,
        first: &mut Option<NodeId>,
    ) -> SceneResult<()> {
        let fail = |e: String| SceneError::Component(id, format!("{name:?} · {} ({e})", Self::KEY));
        Self::deserialize(value)
            .map_err(|e| fail(e.to_string()))?
            .validate()
            .map_err(fail)?;
        if let Some(other) = first.replace(id) {
            return Err(fail(format!(
                "Object #{other} already has one. A scene has one picture."
            )));
        }
        Ok(())
    }
}
