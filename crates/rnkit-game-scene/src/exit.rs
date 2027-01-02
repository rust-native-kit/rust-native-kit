//! A sensor that leads to another scene of the project.
use crate::{AssetId, Body, NodeId, SceneDocument, SceneError, SceneResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExitTrigger {
    /// Objects with a character controller.
    #[default]
    Character,
    /// Every body that enters, for example a ball in a goal.
    AnyBody,
}

/// How the picture changes from one level to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeStyle {
    /// At once.
    #[default]
    Cut,
    /// The whole picture turns into the color and back.
    Fade,
    /// A circle closes around the middle and opens again.
    Circle,
    /// The color sweeps over the picture from left to right.
    Wipe,
}

/// A curtain that closes before the next level and opens after it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SceneChange {
    pub style: ChangeStyle,
    pub color: [u8; 3],
    /// To close and to open again, together.
    pub seconds: f32,
}
impl Default for SceneChange {
    fn default() -> Self {
        Self {
            style: ChangeStyle::Cut,
            color: [0; 3],
            seconds: 0.8,
        }
    }
}
impl SceneChange {
    pub const LONGEST: f32 = 10.;
    pub fn new(style: ChangeStyle, seconds: f32) -> Self {
        Self {
            style,
            seconds,
            ..Self::default()
        }
    }
}

/// Add it to a sensor body. The game opens `level` when something enters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LevelExit {
    /// ID of a scene in the project's asset list. Empty restarts this level.
    pub level: String,
    pub trigger: ExitTrigger,
    pub style: ChangeStyle,
    pub color: [u8; 3],
    /// To close and to open again, together.
    pub seconds: f32,
}
impl Default for LevelExit {
    fn default() -> Self {
        let SceneChange {
            style,
            color,
            seconds,
        } = SceneChange::default();
        Self {
            level: String::new(),
            trigger: ExitTrigger::default(),
            style,
            color,
            seconds,
        }
    }
}
impl LevelExit {
    pub const KEY: &'static str = "rnkit.level_exit";

    pub fn to(level: impl Into<String>) -> Self {
        Self {
            level: level.into(),
            ..Self::default()
        }
    }
    /// The curtain between the two levels.
    pub fn change(&self) -> SceneChange {
        SceneChange {
            style: self.style,
            color: self.color,
            seconds: self.seconds,
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if !(0. ..=SceneChange::LONGEST).contains(&self.seconds) {
            return Err("The change takes 0 to 10 seconds.".into());
        }
        if !self.level.is_empty() && !AssetId::valid(&self.level) {
            return Err(format!(
                "{:?} is not a scene ID. Use the name from the asset list.",
                self.level
            ));
        }
        Ok(())
    }
    pub(crate) fn check_node(&self, doc: &SceneDocument, id: NodeId) -> SceneResult<()> {
        let node = doc.node(id)?;
        let fail =
            |e: String| SceneError::Component(id, format!("{:?} · {} ({e})", node.name, Self::KEY));
        self.validate().map_err(fail)?;
        match node.read::<Body>(Body::KEY)? {
            Some(body) if body.sensor => Ok(()),
            _ => Err(fail(
                "Add a rigid body with Sensor on, so that it notices who enters.".into(),
            )),
        }
    }
}

impl SceneDocument {
    /// Whether an exit of this scene draws something between two levels, for
    /// which a 3D game needs a canvas.
    pub fn has_level_curtain(&self) -> bool {
        self.nodes().any(|(_, node)| {
            let exit = node.read::<LevelExit>(LevelExit::KEY);
            exit.is_ok_and(|exit| exit.is_some_and(|exit| exit.style != ChangeStyle::Cut))
        })
    }
    /// Scenes that this one leads to. Restarts are not listed.
    pub fn level_exits(&self) -> SceneResult<BTreeSet<AssetId>> {
        let mut levels = BTreeSet::new();
        for (id, node) in self.nodes() {
            if let Some(exit) = node.read::<LevelExit>(LevelExit::KEY)?
                && !exit.level.is_empty()
            {
                levels.insert(
                    AssetId::new(&exit.level)
                        .map_err(|e| SceneError::Component(id, e.to_string()))?,
                );
            }
        }
        Ok(levels)
    }
}
