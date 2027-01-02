//! Portable path and observation settings. Only stable document IDs are saved.
use crate::{Node, NodeId, SceneDocument, SceneError, SceneResult, Value};
use rnkit_game_navigation::{PatrolRoute, TravelMode, TravelPlane};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(crate) mod reference {
    use super::*;
    #[derive(Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Link {
        #[serde(rename = "$node")]
        id: NodeId,
    }
    pub fn serialize<S: serde::Serializer>(id: &Option<NodeId>, s: S) -> Result<S::Ok, S::Error> {
        id.map(|id| Link { id }).serialize(s)
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<NodeId>, D::Error> {
        Ok(Option::<Link>::deserialize(d)?.map(|link| link.id))
    }
}

/// A stop in the coordinate space of a route group. Siblings are visited
/// in order, with node ID as a stable tie breaker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Waypoint {
    pub order: u16,
    pub wait_seconds: f32,
}
impl Waypoint {
    pub const KEY: &'static str = "rnkit.waypoint";
    pub fn validate(&self) -> Result<(), String> {
        if !(0.0..=PatrolRoute::MAX_WAIT_SECONDS).contains(&self.wait_seconds) {
            return Err("Set wait_seconds between 0 and 86400 seconds.".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PatrolDrive {
    /// Apply unobstructed world-space motion before velocity integration.
    #[default]
    Direct,
    /// Leave collision response and all movement to the project.
    Intent,
}

/// Add to the actor, with a route group, a target, or both. A route group
/// may be shared by several actors. A target alone makes a stationary guard
/// that pursues nearby targets and returns to its initial position.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Patrol {
    pub enabled: bool,
    #[serde(with = "reference")]
    pub route: Option<NodeId>,
    pub speed: f32,
    pub mode: TravelMode,
    pub plane: TravelPlane,
    pub drive: PatrolDrive,
    #[serde(with = "reference")]
    pub target: Option<NodeId>,
    pub notice: f32,
    pub reach: f32,
    pub leash: f32,
    pub memory_seconds: f32,
    pub windup_seconds: f32,
    pub strike_seconds: f32,
    pub recover_seconds: f32,
}
impl Default for Patrol {
    fn default() -> Self {
        Self {
            enabled: true,
            route: None,
            speed: 2.,
            mode: TravelMode::PingPong,
            plane: TravelPlane::Xyz,
            drive: PatrolDrive::Direct,
            target: None,
            notice: 6.,
            reach: 1.,
            leash: 12.,
            memory_seconds: 1.,
            windup_seconds: 0.35,
            strike_seconds: 0.1,
            recover_seconds: 0.7,
        }
    }
}

impl Patrol {
    pub const KEY: &'static str = "rnkit.patrol";
    pub const LIMIT: usize = 4096;

    pub fn new(route: NodeId) -> Self {
        Self {
            route: Some(route),
            ..Self::default()
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        for (key, v, max) in [
            ("speed", self.speed, 1_000_000.),
            ("notice", self.notice, 1_000_000.),
            ("reach", self.reach, 1_000_000.),
            ("leash", self.leash, 1_000_000.),
            ("memory_seconds", self.memory_seconds, 60.),
            ("windup_seconds", self.windup_seconds, 60.),
            ("strike_seconds", self.strike_seconds, 60.),
            ("recover_seconds", self.recover_seconds, 60.),
        ] {
            if !(0.0..=max).contains(&v) {
                return Err(format!("Set {key} between 0 and {max}."));
            }
        }
        if self.reach > self.notice || self.notice > self.leash {
            return Err("Keep reach at or below notice, and notice at or below leash.".into());
        }
        Ok(())
    }
}

/// Optional top-down pathfinding for a patrol actor. Select a wall layer
/// and use XY motion. A missing layer selection leaves movement unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TileNavigation {
    #[serde(with = "reference")]
    pub layer: Option<NodeId>,
    /// Extra cells around both endpoints. Increase this for wider detours.
    pub margin: u8,
    /// Keep this many entire cells clear between the agent cell and walls.
    pub clearance: u8,
    /// Allow diagonal steps only when both side cells are free.
    pub diagonal: bool,
}
impl Default for TileNavigation {
    fn default() -> Self {
        Self {
            layer: None,
            margin: 12,
            clearance: 0,
            diagonal: true,
        }
    }
}
impl TileNavigation {
    pub const KEY: &'static str = "rnkit.tile_navigation";
    pub const MAX_MARGIN: u8 = 64;
    pub const MAX_CLEARANCE: u8 = 8;
    pub fn new(layer: NodeId) -> Self {
        Self {
            layer: Some(layer),
            ..Self::default()
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.margin > Self::MAX_MARGIN {
            return Err("Choose a detour margin between 0 and 64 tiles.".into());
        }
        if self.clearance > Self::MAX_CLEARANCE {
            return Err("Choose a wall clearance between 0 and 8 tiles.".into());
        }
        Ok(())
    }
}

/// Built during the normal document traversal. Unrelated scenes allocate no
/// additional map entries. Cross references are checked after the cycle test.
#[derive(Default)]
pub(crate) struct PatrolChecks {
    agents: Vec<(NodeId, Patrol)>,
    walls: Vec<(NodeId, NodeId)>,
    floors: Vec<(NodeId, NodeId)>,
    surfaces: Vec<crate::FloorNavigation>,
    counts: BTreeMap<NodeId, usize>,
}
impl PatrolChecks {
    pub(crate) fn read(
        &mut self,
        id: NodeId,
        node: &Node,
        key: &str,
        data: &Value,
    ) -> SceneResult<()> {
        let bad = |reason: String| SceneError::Component(id, format!("{key} ({reason})"));
        if key == Patrol::KEY {
            let actor = Patrol::deserialize(data).map_err(|e| bad(e.to_string()))?;
            actor.validate().map_err(bad)?;
            if self.agents.len() >= Patrol::LIMIT {
                return Err(SceneError::Limit("4,096 patrol actors"));
            }
            self.agents.push((id, actor));
        } else if key == crate::FloorNavigation::KEY {
            let navigation =
                crate::FloorNavigation::deserialize(data).map_err(|e| bad(e.to_string()))?;
            navigation.validate().map_err(bad)?;
            if let Some(floor) = navigation.floor {
                let patrol = node
                    .read::<Patrol>(Patrol::KEY)?
                    .ok_or_else(|| bad("Add Patrol first or clear Floor.".into()))?;
                if patrol.plane != TravelPlane::Xz {
                    return Err(bad(
                        "Choose XZ in Patrol → Axes or clear Floor before changing axes.".into(),
                    ));
                }
                if !self.surfaces.contains(&navigation) {
                    let limit = crate::FloorNavigation::MAX_SURFACES;
                    if self.surfaces.len() >= limit {
                        return Err(bad(format!(
                            "More than {limit} navigation surfaces. Reuse a Floor, Radius and Height combination or split this scene."
                        )));
                    }
                    self.surfaces.push(navigation);
                }
                self.floors.push((id, floor));
            }
        } else if key == TileNavigation::KEY {
            let navigation = TileNavigation::deserialize(data).map_err(|e| bad(e.to_string()))?;
            navigation.validate().map_err(bad)?;
            if let Some(layer) = navigation.layer {
                let patrol = node
                    .read::<Patrol>(Patrol::KEY)?
                    .ok_or_else(|| bad("Add Patrol first or clear Walls.".into()))?;
                if patrol.plane != TravelPlane::Xy {
                    return Err(bad(
                        "Choose XY in Patrol → Axes or clear Walls before changing axes.".into(),
                    ));
                }
                self.walls.push((id, layer));
            }
        } else if key == Waypoint::KEY {
            let point = Waypoint::deserialize(data).map_err(|e| bad(e.to_string()))?;
            point.validate().map_err(bad)?;
            if let Some(group) = node.parent() {
                let count = self.counts.entry(group).or_default();
                *count += 1;
                if *count > PatrolRoute::LIMIT {
                    return Err(bad(format!(
                        "Split route #{group} into groups of at most {} stops.",
                        PatrolRoute::LIMIT
                    )));
                }
            }
        }
        Ok(())
    }
    pub(crate) fn check(
        &self,
        doc: &SceneDocument,
        spatial: &BTreeMap<NodeId, crate::Spatial>,
    ) -> SceneResult<()> {
        for &(actor, floor) in &self.floors {
            let world = spatial.get(&floor).ok_or(SceneError::Missing(floor))?.world;
            crate::floor_navigation::check_binding(doc, actor, floor, world)?;
        }
        for &(actor, layer) in &self.walls {
            let bad = |reason: String| {
                SceneError::Component(actor, format!("{} ({reason})", TileNavigation::KEY))
            };
            if !doc
                .node(layer)?
                .components
                .contains_key(crate::TileMap2D::KEY)
            {
                return Err(bad(format!(
                    "Node #{layer} has no tilemap. Choose a 2D tilemap for Walls."
                )));
            }
            let mut cursor = Some(layer);
            while let Some(id) = cursor {
                if actor == id {
                    return Err(bad(
                        "Choose a wall layer outside this actor's hierarchy.".into()
                    ));
                }
                cursor = doc.node(id)?.parent();
            }
        }
        for &(actor, settings) in &self.agents {
            let bad = |reason: String| {
                SceneError::Component(actor, format!("{} ({reason})", Patrol::KEY))
            };
            for (field, reference) in [("route", settings.route), ("target", settings.target)] {
                let mut cursor = reference;
                while let Some(id) = cursor {
                    if actor == id {
                        return Err(bad(format!(
                            "Choose a {field} outside this actor's hierarchy."
                        )));
                    }
                    cursor = doc.node(id)?.parent();
                }
            }
            if let Some(group) = settings.route {
                if !self.counts.contains_key(&group) {
                    return Err(bad(format!(
                        "Add a waypoint directly under route group #{group}, or clear the route."
                    )));
                }
                let node = doc.node(actor)?;
                if node.parent() == Some(group) && node.components.contains_key(Waypoint::KEY) {
                    return Err(bad(
                        "The actor cannot also be a stop on its own route.".into()
                    ));
                }
            }
        }
        Ok(())
    }
}

impl crate::Edit {
    /// Link walls to an XY patrol. Reassigning a layer preserves the actor's
    /// existing clearance and search settings. Pass `None` to detach the walls.
    pub fn set_patrol_walls(&mut self, actor: NodeId, layer: Option<NodeId>) -> SceneResult<()> {
        let node = self.node(actor)?;
        let mut settings = node
            .read::<TileNavigation>(TileNavigation::KEY)?
            .unwrap_or_default();
        settings.layer = layer;
        if layer.is_none() && settings == TileNavigation::default() {
            node.components.remove(TileNavigation::KEY);
            return Ok(());
        }
        node.set(TileNavigation::KEY, settings)
    }
}
