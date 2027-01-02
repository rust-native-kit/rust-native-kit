//! Scene graphs, prefabs and editing. Tile levels remain standalone assets.
mod animator;
pub use animator::{
    AnimatorCondition, AnimatorEvent, AnimatorGraph, AnimatorMix, AnimatorPart, AnimatorRepeat,
    AnimatorState, AnimatorTest, AnimatorTransition,
};
mod body;
mod brain;
pub use body::{Body, BodyKind, BodyShape, BodySpace};
pub use brain::{Brain, BrainLine, BrainOp, BrainStep, BrainTest};
mod character;
pub use character::{
    Character, CharacterControl, CharacterMode, CharacterView, ScenePhysicsSummary, SupportIssue,
};
mod catalog;
pub use catalog::{
    ComponentCatalog, ComponentSpec, FieldKind, FieldSpec, MAX_CATALOG_BYTES, PRIMITIVE_KEY,
    VELOCITY_KEY,
};
mod distance;
pub use distance::DrawDistance;
mod cutscene;
mod exit;
mod vehicle;
pub use vehicle::{Drive, Vehicle};
mod puppet;
pub use cutscene::{CutLine, CutStep, Cutscene};
pub use puppet::{PartTrack, PartValue, Puppet, PuppetClip};
mod talker;
pub use exit::{ChangeStyle, ExitTrigger, LevelExit, SceneChange};
pub use talker::{TalkStart, Talker};
mod floor_navigation;
mod graph;
pub use floor_navigation::FloorNavigation;
mod collision_mesh;
pub use collision_mesh::CollisionMesh;
mod collider;
pub use collider::Collider;
mod joint;
pub use joint::{Joint, JointKind};
mod light;
mod light2d;
pub use light::{Environment, Light3D, LightKind};
pub use light2d::{Ambient2D, Light2D};
mod decal;
mod model;
mod navigation_link;
mod patrol;
mod picture;
mod probe;
mod reach;
mod reverb;
mod scatter;
mod sound_zone;
mod surface;
mod terrain;
mod water;
pub use decal::Decal3D;
pub use navigation_link::{LinkKind, NavigationLink};
pub use picture::{Picture, Smoothing, Tone};
pub use probe::{Probe3D, ProbeDetail};
pub use reach::{Reach, ReachKind};
pub use reverb::ReverbZone;
pub use scatter::Scatter3D;
pub use sound_zone::{DuckBy, SoundGroup, SoundZone};
pub use surface::{Surface3D, SurfaceUse};
pub use terrain::{Sculpt, Terrain, TerrainLayer, TerrainPatch};
pub use water::Water3D;
mod sounds;
mod sprite;
mod tile;
mod tween;
pub use model::{Model3D, ModelAsset, ModelPlayback, ModelSelection};
pub use patrol::{Patrol, PatrolDrive, TileNavigation, Waypoint};
pub use rnkit_game_assets::{ModelBounds, ModelClip, ModelInfo, ModelScene};
pub use sounds::{SoundAsset, SoundBus, SoundListenerData, SoundSettings, SoundSourceData};
pub use sprite::{Sprite2D, SpriteImage, SpritePlayback};
pub use tile::{
    TileArchive, TileArchiveBuilder, TileChunk, TileEdge, TileGrid, TileLoadStats, TileMap2D,
    TileRect, TileRoute, TileSheet, TileStream, TileStyle, TileWindow,
};
pub use tween::{Ease, Tween, TweenRepeat};
pub mod import;
pub use graph::*;
pub use rnkit_game_assets::AssetId;
pub use rnkit_game_ui::Widget as WidgetData;
pub use serde_json::{self, Value, json};

use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, VecDeque},
    fs,
    io::Read,
    path::Path,
};
const MAX_FILE: usize = 65536;
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Level {
    version: u8,
    rows: Vec<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    values: BTreeMap<String, i32>,
}
impl Level {
    pub fn load(path: &Path) -> Result<Self, String> {
        let mut bytes = Vec::new();
        fs::File::open(path)
            .and_then(|f| f.take(MAX_FILE as u64 + 1).read_to_end(&mut bytes))
            .map_err(|e| e.to_string())?;
        Self::parse(&bytes)
    }
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > MAX_FILE {
            return Err("level exceeds 64 KiB".into());
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Raw {
            version: u8,
            rows: Vec<String>,
            #[serde(default)]
            values: BTreeMap<String, i32>,
        }
        let Raw {
            version,
            rows,
            values,
        } = serde_json::from_value(rnkit_game_save::unique_json(bytes).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        let scene = Self {
            version,
            rows,
            values,
        };
        scene.validate()?;
        Ok(scene)
    }
    pub fn number(&self, key: &str) -> Option<i32> {
        self.values.get(key).copied()
    }
    pub fn size(&self) -> (usize, usize) {
        (self.rows[0].len(), self.rows.len())
    }
    pub fn at(&self, x: usize, y: usize) -> Option<u8> {
        self.rows.get(y)?.as_bytes().get(x).copied()
    }
    pub fn cells(&self) -> impl Iterator<Item = (usize, usize, u8)> + '_ {
        self.rows
            .iter()
            .enumerate()
            .flat_map(|(y, row)| row.bytes().enumerate().map(move |(x, b)| (x, y, b)))
    }
    fn validate(&self) -> Result<(), String> {
        if self.version != 1 || !(1..=128).contains(&self.rows.len()) {
            return Err("invalid version or height".into());
        }
        if self.values.len() > 32
            || self.values.keys().any(|s| {
                s.is_empty()
                    || s.len() > 48
                    || s.bytes().any(|b| !b.is_ascii_alphanumeric() && b != b'_')
            })
        {
            return Err("invalid property name or too many properties".into());
        }
        let (w, _) = self.size();
        if !(1..=128).contains(&w)
            || self
                .rows
                .iter()
                .any(|r| r.len() != w || r.bytes().any(|b| !b".#S*!=/".contains(&b)))
        {
            return Err("expected a rectangular grid of . # S * ! = /".into());
        }
        if self.cells().filter(|c| c.2 == b'S').count() != 1 || !self.cells().any(|c| c.2 == b'*') {
            return Err("need one start and at least one pickup".into());
        }
        Ok(())
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let bytes = serde_json::to_vec_pretty(self)?;
        rnkit_game_save::checked_replace(path, &bytes, MAX_FILE, |data| {
            Self::parse(data)
                .map(|_| ())
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
        })
    }
    /// One reverse BFS serves every pursuer targeting the same cell.
    pub fn distances(&self, target: (usize, usize)) -> Vec<u16> {
        let mut cost = Vec::new();
        self.distances_into(target, &mut cost, &mut VecDeque::new());
        cost
    }
    /// Reuse both buffers when a moving target crosses a cell boundary.
    pub fn distances_into(
        &self,
        target: (usize, usize),
        cost: &mut Vec<u16>,
        queue: &mut VecDeque<(usize, usize)>,
    ) {
        let (w, h) = self.size();
        cost.clear();
        cost.resize(w * h, u16::MAX);
        queue.clear();
        let (x, y) = target;
        if self.at(x, y).is_none_or(|v| v == b'#') {
            return;
        }
        cost[y * w + x] = 0;
        queue.push_back((x, y));
        while let Some((x, y)) = queue.pop_front() {
            for (a, b) in neighbours(x, y) {
                if a < w && b < h && self.at(a, b) != Some(b'#') && cost[b * w + a] == u16::MAX {
                    cost[b * w + a] = cost[y * w + x] + 1;
                    queue.push_back((a, b));
                }
            }
        }
    }
}
pub fn neighbours(x: usize, y: usize) -> [(usize, usize); 4] {
    [
        (x.wrapping_sub(1), y),
        (x.wrapping_add(1), y),
        (x, y.wrapping_sub(1)),
        (x, y.wrapping_add(1)),
    ]
}
pub struct Document {
    current: Level,
    undo: VecDeque<Level>,
    redo: Vec<Level>,
    stroke: Stroke,
}
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Stroke {
    #[default]
    Off,
    Started,
    Painting,
}
impl Document {
    pub fn new(current: Level) -> Self {
        Self {
            current,
            undo: VecDeque::new(),
            redo: vec![],
            stroke: Stroke::Off,
        }
    }
    pub fn level(&self) -> &Level {
        &self.current
    }
    /// Group the next valid tile edits into a single undo operation. A stroke
    /// made entirely of rejected or redundant edits leaves history untouched.
    pub fn begin_stroke(&mut self) {
        self.stroke = Stroke::Started;
    }
    pub fn end_stroke(&mut self) {
        self.stroke = Stroke::Off;
    }
    /// Named integer properties are part of the same undo history as tiles.
    pub fn set_number(&mut self, key: &str, value: i32) -> Result<(), String> {
        if self.current.number(key) == Some(value) {
            return Ok(());
        }
        let mut next = self.current.clone();
        next.values.insert(key.to_owned(), value);
        next.validate()?;
        self.replace(next);
        Ok(())
    }
    pub fn edit(&mut self, x: usize, y: usize, tile: u8) -> Result<(), String> {
        let old = self.current.at(x, y).ok_or("outside the grid")?;
        if old == tile {
            return Ok(());
        }
        let mut next = self.current.clone();
        if tile == b'S' {
            for row in &mut next.rows {
                *row = row.replace('S', ".")
            }
        }
        next.rows[y].replace_range(x..x + 1, &char::from(tile).to_string());
        next.validate()?;
        match self.stroke {
            Stroke::Painting => self.current = next,
            Stroke::Started => {
                self.replace(next);
                self.stroke = Stroke::Painting;
            }
            Stroke::Off => self.replace(next),
        }
        Ok(())
    }
    pub fn replace(&mut self, next: Level) {
        self.end_stroke();
        if self.undo.len() == 64 {
            self.undo.pop_front();
        }
        self.undo
            .push_back(std::mem::replace(&mut self.current, next));
        self.redo.clear();
    }
    pub fn undo(&mut self) {
        self.end_stroke();
        if let Some(v) = self.undo.pop_back() {
            self.redo.push(std::mem::replace(&mut self.current, v))
        }
    }
    pub fn redo(&mut self) {
        self.end_stroke();
        if let Some(v) = self.redo.pop() {
            self.undo.push_back(std::mem::replace(&mut self.current, v))
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_invalid_documents() {
        for rows in [
            "[]",
            r#"["S*","x"]"#,
            r#"["S*S"]"#,
            r#"["*."]"#,
            r#"["S#"]"#,
        ] {
            assert!(Level::parse(format!(r#"{{"version":1,"rows":{rows}}}"#).as_bytes()).is_err());
        }
        assert!(Level::parse(&vec![0; MAX_FILE + 1]).is_err());
    }
    #[test]
    fn navigation_reuses_buffers_and_clears_unreachable_cells() {
        let a = Level::parse(br#"{"version":1,"rows":["S#*","..#"]}"#).unwrap();
        let mut cost = Vec::with_capacity(6);
        let mut q = VecDeque::with_capacity(6);
        a.distances_into((0, 0), &mut cost, &mut q);
        assert_eq!(cost, [0, u16::MAX, u16::MAX, 1, 2, u16::MAX]);
        a.distances_into((1, 0), &mut cost, &mut q);
        assert_eq!(cost, [u16::MAX; 6]);
        assert_eq!(cost.capacity(), 6);
    }
    #[test]
    fn metadata_roundtrip_and_history() {
        let a = Level::parse(br#"{"version":1,"rows":["S*"]}"#).unwrap();
        let mut d = Document::new(a);
        d.set_number("speed", 135).unwrap();
        assert!(d.set_number("../wrong", 0).is_err());
        let bytes = serde_json::to_vec(d.level()).unwrap();
        assert_eq!(Level::parse(&bytes).unwrap().number("speed"), Some(135));
        d.undo();
        assert_eq!(d.level().number("speed"), None);
    }
    #[test]
    fn reversible() {
        let a = Level::parse(br#"{"version":1,"rows":["S.*"]}"#).unwrap();
        let mut d = Document::new(a.clone());
        assert!(d.edit(2, 0, b'.').is_err());
        d.edit(1, 0, b'S').unwrap();
        d.undo();
        assert_eq!(d.level(), &a);
        d.redo();
        assert_eq!(d.level().at(1, 0), Some(b'S'));
        assert_eq!(d.level().distances((0, 0)), vec![0, 1, 2]);
    }
}
mod history;
pub use history::{HistoryBudget, SceneHistory};
#[cfg(test)]
mod graph_tests;
