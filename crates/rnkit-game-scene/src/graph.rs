//! A checked, deterministic scene format. Runtime entities, editor gizmos,
//! file paths and transient selection never enter a scene file.
use crate::AssetId;
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fmt, io,
    path::Path,
};

#[path = "linked.rs"]
mod linked;
#[path = "lookup.rs"]
mod lookup;
#[path = "stored.rs"]
mod stored;
pub use linked::{ConflictPolicy, PrefabChanges, PrefabLink, PrefabRevision};
use stored::StoredNode;

pub const SCENE_VERSION: u32 = 1;
pub const MAX_SCENE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_NODES: usize = 65_536;
pub const MAX_DEPTH: usize = 128;
pub const MAX_SCENE_EMITTERS: usize = 256;
pub const MAX_SCENE_PARTICLES: usize = 16_384;
const MAX_PROPERTIES_DEPTH: usize = 48;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SceneError {
    File(String),
    Json(String),
    /// Missing or ambiguous project binding in a valid document.
    Lookup(String),
    Version(u64),
    Limit(&'static str),
    Name,
    Missing(NodeId),
    Parent {
        child: NodeId,
        parent: NodeId,
    },
    Cycle(NodeId),
    Transform(NodeId),
    Shear(NodeId),
    Component(NodeId, String),
    BrokenLink {
        owner: NodeId,
        target: NodeId,
    },
    PrefabLink(NodeId),
    PrefabConflict {
        node: NodeId,
        field: String,
    },
    MultipleRoots,
    InvalidIds,
    EmptyHistory,
    EditingDuringPlay,
}
pub type SceneResult<T> = Result<T, SceneError>;
impl fmt::Display for SceneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lookup(m) => f.write_str(m),
            Self::File(m) => write!(f, "file operation failed ({m})"),
            Self::Json(m) => write!(f, "invalid scene JSON ({m})"),
            Self::Version(v) => write!(f, "unsupported scene version {v}"),
            Self::Limit(s) => write!(f, "scene exceeds limit ({s})"),
            Self::Name => write!(
                f,
                "names must contain 1 to 256 bytes and no control characters"
            ),
            Self::Missing(id) => write!(f, "node {id} was not found"),
            Self::Parent { child, parent } => write!(f, "node {child} has missing parent {parent}"),
            Self::Cycle(id) => write!(f, "parent cycle at or above node {id}"),
            Self::Transform(id) => write!(f, "invalid transform at node {id}"),
            Self::Shear(id) => write!(
                f,
                "cannot preserve the world pose of node {id} without shear"
            ),
            Self::Component(id, name) => {
                write!(f, "invalid component or reference on node {id} ({name})")
            }
            Self::BrokenLink { owner, target } => {
                write!(f, "node {owner} refers to missing node {target}")
            }
            Self::PrefabLink(id) => write!(f, "invalid or outdated prefab link on node {id}"),
            Self::PrefabConflict { node, field } => write!(
                f,
                "prefab change conflicts with local edits on node {node} ({field})"
            ),
            Self::MultipleRoots => write!(f, "a prefab requires exactly one root"),
            Self::InvalidIds => write!(f, "missing, duplicate or exhausted scene identifier"),
            Self::EmptyHistory => write!(f, "no history entry for the requested operation"),
            Self::EditingDuringPlay => {
                write!(f, "stop play mode before editing the source document")
            }
        }
    }
}
impl std::error::Error for SceneError {}
impl From<serde_json::Error> for SceneError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e.to_string())
    }
}
impl From<io::Error> for SceneError {
    fn from(e: io::Error) -> Self {
        Self::File(e.to_string())
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NodeId(pub u64);
impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
impl NodeId {
    pub fn reference(self) -> Value {
        serde_json::json!({"$node":self.0})
    }
}
pub fn asset_reference(id: &AssetId) -> Value {
    serde_json::json!({"$asset":id})
}

/// Right-handed Y up. Scales may mirror an axis. A zero scale would make
/// parent inversion and world-space editing ambiguous.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct LocalTransform {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}
impl Default for LocalTransform {
    fn default() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
}
impl LocalTransform {
    pub fn at(position: Vec3) -> Self {
        Self {
            translation: position,
            ..Self::default()
        }
    }
    pub fn matrix(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.translation)
    }
    fn valid(&self) -> bool {
        self.translation.is_finite()
            && self.rotation.is_normalized()
            && self.scale.is_finite()
            && self.scale.abs().min_element() >= 1e-6
    }
    fn from_matrix(id: NodeId, m: Mat4) -> SceneResult<Self> {
        if !m.is_finite() || m.determinant() == 0. {
            return Err(SceneError::Transform(id));
        }
        let axes = [
            m.x_axis.truncate(),
            m.y_axis.truncate(),
            m.z_axis.truncate(),
        ];
        if axes
            .iter()
            .any(|a| !a.length().is_finite() || a.length() < 1e-6)
        {
            return Err(SceneError::Transform(id));
        }
        let [x, y, z] = axes.map(|a| a.normalize());
        if x.dot(y).abs().max(y.dot(z).abs()).max(x.dot(z).abs()) > 1e-5 {
            return Err(SceneError::Shear(id));
        }
        let (scale, rotation, translation) = m.to_scale_rotation_translation();
        let result = Self {
            translation,
            rotation,
            scale,
        };
        if !result.valid() {
            return Err(SceneError::Transform(id));
        }
        let reconstructed = result.matrix().to_cols_array();
        if m.to_cols_array()
            .iter()
            .zip(reconstructed)
            .any(|(&a, b)| (a - b).abs() > 1e-4 * a.abs().max(1.))
        {
            return Err(SceneError::Shear(id));
        }
        Ok(result)
    }
}
fn on() -> bool {
    true
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parent: Option<NodeId>,
    #[serde(default)]
    pub local: LocalTransform,
    #[serde(default = "on")]
    pub visible: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub components: BTreeMap<String, Value>,
}
impl Node {
    pub fn parent(&self) -> Option<NodeId> {
        self.parent
    }
    pub fn set(&mut self, key: impl Into<String>, component: impl Serialize) -> SceneResult<()> {
        self.components
            .insert(key.into(), serde_json::to_value(component)?);
        Ok(())
    }
    pub fn read<T: serde::de::DeserializeOwned>(&self, key: &str) -> SceneResult<Option<T>> {
        self.components
            .get(key)
            .map(T::deserialize)
            .transpose()
            .map_err(Into::into)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Spatial {
    pub world: Mat4,
    pub visible: bool,
    pub depth: usize,
}
#[derive(Clone, Debug)]
pub struct Hierarchy {
    pub order: Vec<NodeId>,
    pub spatial: BTreeMap<NodeId, Spatial>,
    pub assets: BTreeSet<AssetId>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preserve {
    Local,
    World,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SceneDocument {
    version: u32,
    name: String,
    pub(crate) next_id: u64,
    nodes: BTreeMap<NodeId, StoredNode>,
}
fn valid_name(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 256 && !s.chars().any(char::is_control)
}
impl SceneDocument {
    pub fn new(name: impl Into<String>) -> SceneResult<Self> {
        let name = name.into();
        if !valid_name(&name) {
            return Err(SceneError::Name);
        }
        Ok(Self {
            version: SCENE_VERSION,
            name,
            next_id: 1,
            nodes: BTreeMap::new(),
        })
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn nodes(&self) -> impl ExactSizeIterator<Item = (NodeId, &Node)> {
        self.nodes.iter().map(|(&id, node)| (id, &**node))
    }
    pub fn node(&self, id: NodeId) -> SceneResult<&Node> {
        self.nodes
            .get(&id)
            .map(|n| &**n)
            .ok_or(SceneError::Missing(id))
    }
    pub fn roots(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.nodes()
            .filter_map(|(id, n)| n.parent.is_none().then_some(id))
    }
    pub fn load(path: impl AsRef<Path>) -> SceneResult<Self> {
        let path = path.as_ref();
        let bytes = rnkit_game_save::read_bounded(path, MAX_SCENE_BYTES)
            .map_err(|e| SceneError::File(format!("{} ({e})", path.display())))?;
        Self::parse(&bytes)
    }
    pub fn parse(bytes: &[u8]) -> SceneResult<Self> {
        if bytes.len() > MAX_SCENE_BYTES {
            return Err(SceneError::Limit("16 MiB"));
        }
        let value = rnkit_game_save::unique_json(bytes)?;
        let version = value
            .get("version")
            .and_then(Value::as_u64)
            .ok_or_else(|| SceneError::Json("expected numeric version".into()))?;
        if version != SCENE_VERSION as u64 {
            return Err(SceneError::Version(version));
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            version: u32,
            name: String,
            next_id: u64,
            nodes: BTreeMap<String, Node>,
        }
        let raw: Wire = serde_json::from_value(value)?;
        let mut nodes = BTreeMap::new();
        for (key, n) in raw.nodes {
            let id = key.parse::<u64>().map_err(|_| SceneError::InvalidIds)?;
            if id.to_string() != key || nodes.insert(NodeId(id), n.into()).is_some() {
                return Err(SceneError::InvalidIds);
            }
        }
        let doc = Self {
            version: raw.version,
            name: raw.name,
            next_id: raw.next_id,
            nodes,
        };
        doc.hierarchy()?;
        Ok(doc)
    }
    pub fn bytes(&self) -> SceneResult<Vec<u8>> {
        self.hierarchy()?;
        let bytes = serde_json::to_vec_pretty(self)?;
        if bytes.len() > MAX_SCENE_BYTES {
            return Err(SceneError::Limit("16 MiB"));
        }
        Ok(bytes)
    }
    pub fn save(&self, path: impl AsRef<Path>) -> SceneResult<()> {
        let bytes = self.bytes()?;
        rnkit_game_save::checked_replace(path, &bytes, MAX_SCENE_BYTES, |b| {
            Self::parse(b)
                .map(|_| ())
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
        })?;
        Ok(())
    }
    /// Parents precede descendants. Siblings of a parent are ordered by ID.
    /// The walk is iterative, including when a file contains a parent cycle.
    pub fn hierarchy(&self) -> SceneResult<Hierarchy> {
        if !valid_name(&self.name) {
            return Err(SceneError::Name);
        }
        if self.nodes.len() > MAX_NODES {
            return Err(SceneError::Limit("65,536 nodes"));
        }
        if self.next_id == 0
            || self
                .nodes
                .keys()
                .any(|id| id.0 == 0 || id.0 >= self.next_id)
        {
            return Err(SceneError::InvalidIds);
        }
        let (mut emitters, mut capacity, mut widgets) = (0, 0, 0);
        let mut bodies = Vec::new();
        let mut characters = Vec::new();
        let mut joints = Vec::new();
        let mut parts = Vec::new();
        let mut exits = Vec::new();
        let mut tweens = Vec::new();
        let mut reaches = Vec::new();
        let mut picture = None;
        let mut links = Vec::new();
        let mut rooms = 0;
        let mut terrains = 0;
        let mut decals = 0;
        let mut probes = 0;
        let mut waters = 0;
        let mut scatters = 0;
        let mut sound_zones = 0;
        let mut tiles = crate::tile::Limits::default();
        let mut paths = crate::patrol::PatrolChecks::default();
        let mut lights = crate::light::LightChecks::default();
        let mut assets = BTreeSet::new();
        let mut children = BTreeMap::<NodeId, Vec<NodeId>>::new();
        let mut queue = VecDeque::new();
        for (id, node) in self.nodes() {
            if !valid_name(&node.name) {
                return Err(SceneError::Name);
            }
            if !node.local.valid() {
                return Err(SceneError::Transform(id));
            }
            if let Some(parent) = node.parent {
                if !self.nodes.contains_key(&parent) {
                    return Err(SceneError::Parent { child: id, parent });
                }
                children.entry(parent).or_default().push(id);
            } else {
                queue.push_back(id);
            }
            for (key, value) in &node.components {
                if !valid_name(key) || !value.is_object() || key.starts_with('$') {
                    return Err(SceneError::Component(id, key.clone()));
                }
                if matches!(
                    key.as_str(),
                    crate::Patrol::KEY
                        | crate::Waypoint::KEY
                        | crate::TileNavigation::KEY
                        | crate::FloorNavigation::KEY
                ) {
                    paths.read(id, node, key, value)?;
                }
                if key == crate::Brain::KEY
                    && let Some(brain) = node.read::<crate::Brain>(key)?
                {
                    brain.check_node(id, node)?;
                }
                if key == crate::AnimatorGraph::KEY
                    && let Some(animator) = node.read::<crate::AnimatorGraph>(key)?
                {
                    animator.check_node(id, node)?;
                }
                if matches!(
                    key.as_str(),
                    crate::Light3D::KEY
                        | crate::Environment::KEY
                        | crate::Light2D::KEY
                        | crate::Ambient2D::KEY
                ) {
                    lights.read(id, node, key, value)?;
                }
                if key == crate::TileMap2D::KEY {
                    // The tile schema is closed and bounded. Its only
                    // external reference is a validated SpriteImage asset.
                    let layer = self.tilemap(id)?.expect("tilemap key present");
                    tiles.read(id, node, layer)?;
                    if let Some(sheet) = layer.sheet() {
                        assets.insert(sheet.image.id.clone());
                    }
                    continue;
                }
                if key == crate::Character::KEY {
                    let character = crate::Character::deserialize(value).map_err(|e| {
                        SceneError::Component(id, format!("{} · {key} ({e})", node.name))
                    })?;
                    characters.push((id, character));
                }
                if key == crate::DrawDistance::KEY {
                    crate::DrawDistance::read(id, &node.name, value)?;
                }
                if key == crate::ReverbZone::KEY {
                    crate::ReverbZone::read(id, &node.name, value, &mut rooms)?;
                }
                if key == crate::NavigationLink::KEY {
                    let link = crate::NavigationLink::deserialize(value).map_err(|e| {
                        SceneError::Component(id, format!("{} · {key} ({e})", node.name))
                    })?;
                    links.push((id, link));
                    if links.len() > crate::NavigationLink::LIMIT {
                        return Err(SceneError::Limit("1,024 ladders and jumps"));
                    }
                }
                if key == crate::Picture::KEY {
                    crate::Picture::read(id, &node.name, value, &mut picture)?;
                }
                if key == crate::Scatter3D::KEY {
                    crate::Scatter3D::read(id, node, value)?;
                    scatters += 1;
                    if scatters > crate::Scatter3D::LIMIT {
                        return Err(SceneError::Limit("64 scattered areas"));
                    }
                }
                if key == crate::Water3D::KEY {
                    crate::Water3D::read(id, node, value)?;
                    waters += 1;
                    if waters > crate::Water3D::LIMIT {
                        return Err(SceneError::Limit("256 water surfaces"));
                    }
                }
                if key == crate::Decal3D::KEY {
                    crate::Decal3D::read(id, &node.name, value)?;
                    decals += 1;
                    if decals > crate::Decal3D::LIMIT {
                        return Err(SceneError::Limit("4,096 decals"));
                    }
                }
                if key == crate::Probe3D::KEY {
                    crate::Probe3D::read(id, &node.name, value)?;
                    probes += 1;
                    if probes > crate::Probe3D::LIMIT {
                        return Err(SceneError::Limit("64 reflection probes"));
                    }
                }
                if key == crate::Terrain::KEY {
                    crate::Terrain::read(id, node, value)?;
                    terrains += 1;
                    if terrains > crate::Terrain::LIMIT {
                        return Err(SceneError::Limit("16 terrains"));
                    }
                }
                if key == crate::Surface3D::KEY {
                    crate::Surface3D::read(id, node, value)?;
                }
                if key == crate::Reach::KEY {
                    let reach = crate::Reach::deserialize(value).map_err(|e| {
                        SceneError::Component(id, format!("{} · {key} ({e})", node.name))
                    })?;
                    reaches.push((id, reach));
                    if reaches.len() > crate::Reach::LIMIT {
                        return Err(SceneError::Limit("1,024 hand or look goals"));
                    }
                }
                if key == crate::SoundZone::KEY {
                    crate::SoundZone::read(id, &node.name, value, &mut sound_zones)?;
                }
                if key == crate::Tween::KEY {
                    let tween = crate::Tween::deserialize(value).map_err(|e| {
                        SceneError::Component(id, format!("{} · {key} ({e})", node.name))
                    })?;
                    tweens.push((id, tween));
                }
                if key == crate::Cutscene::KEY {
                    crate::Cutscene::deserialize(value)
                        .map_err(|e| e.to_string())
                        .and_then(|cut| cut.check(self).map_err(|e| e.to_string()))
                        .map_err(|e| {
                            SceneError::Component(id, format!("{} · {key} ({e})", node.name))
                        })?;
                }
                if key == crate::Puppet::KEY {
                    crate::Puppet::deserialize(value)
                        .map_err(|e| e.to_string())
                        .and_then(|puppet| {
                            puppet.validate()?;
                            puppet
                                .parts(self, id)
                                .map(|_| ())
                                .map_err(|e| e.to_string())
                        })
                        .map_err(|e| {
                            SceneError::Component(id, format!("{} · {key} ({e})", node.name))
                        })?;
                }
                if key == crate::Vehicle::KEY {
                    crate::Vehicle::deserialize(value)
                        .map_err(|e| SceneError::Component(id, format!("{key} ({e})")))?
                        .check(id, node)?;
                }
                if key == crate::Talker::KEY {
                    crate::Talker::deserialize(value)
                        .map_err(|e| e.to_string())
                        .and_then(|talker| talker.validate())
                        .map_err(|e| {
                            SceneError::Component(id, format!("{} · {key} ({e})", node.name))
                        })?;
                }
                if key == crate::LevelExit::KEY {
                    let exit = crate::LevelExit::deserialize(value).map_err(|e| {
                        SceneError::Component(id, format!("{} · {key} ({e})", node.name))
                    })?;
                    exits.push((id, exit));
                }
                if key == crate::Collider::KEY {
                    let part = crate::Collider::deserialize(value).map_err(|e| {
                        SceneError::Component(id, format!("{} · {key} ({e})", node.name))
                    })?;
                    parts.push((id, part));
                }
                if key == crate::Joint::KEY {
                    let joint = crate::Joint::deserialize(value).map_err(|e| {
                        SceneError::Component(id, format!("{} · {key} ({e})", node.name))
                    })?;
                    joints.push((id, joint));
                }
                if key == crate::Body::KEY {
                    let body = crate::Body::deserialize(value)
                        .map_err(|e| SceneError::Component(id, format!("{key} ({e})")))?;
                    bodies.push((id, body));
                }
                if key == crate::Model3D::KEY {
                    let model = crate::Model3D::deserialize(value).map_err(|e| {
                        SceneError::Component(id, format!("{} · {key} ({e})", node.name))
                    })?;
                    model.validate().map_err(|e| {
                        SceneError::Component(id, format!("{} · {key} ({e})", node.name))
                    })?;
                }
                if key == crate::Sprite2D::KEY {
                    let sprite = crate::Sprite2D::deserialize(value)
                        .map_err(|e| SceneError::Component(id, format!("{key} ({e})")))?;
                    sprite
                        .validate()
                        .map_err(|e| SceneError::Component(id, format!("{key} ({e})")))?;
                }
                if key == rnkit_game_ui::Widget::KEY {
                    let widget = rnkit_game_ui::Widget::deserialize(value)
                        .map_err(|e| SceneError::Component(id, format!("{key} ({e})")))?;
                    widget
                        .validate()
                        .map_err(|e| SceneError::Component(id, format!("{key} ({e})")))?;
                    widgets += 1;
                    if widgets > rnkit_game_ui::Widget::LIMIT {
                        return Err(SceneError::Limit("1,024 HUD widgets"));
                    }
                }
                if key == rnkit_particles::Effect::KEY {
                    let effect = rnkit_particles::Effect::deserialize(value)
                        .map_err(|e| SceneError::Component(id, format!("{key} ({e})")))?;
                    effect
                        .validate()
                        .map_err(|e| SceneError::Component(id, format!("{key} ({e})")))?;
                    emitters += 1;
                    capacity += usize::from(effect.capacity);
                    if emitters > MAX_SCENE_EMITTERS {
                        return Err(SceneError::Limit("256 particle emitters"));
                    }
                    if capacity > MAX_SCENE_PARTICLES {
                        return Err(SceneError::Limit("16,384 particle slots"));
                    }
                }
                self.walk(id, key, value, 0, &mut assets)?;
            }
        }
        let mut order = Vec::with_capacity(self.nodes.len());
        let mut spatial = BTreeMap::<NodeId, Spatial>::new();
        while let Some(id) = queue.pop_front() {
            let n = &self.nodes[&id];
            let mut s = Spatial {
                world: n.local.matrix(),
                visible: n.visible,
                depth: 1,
            };
            if let Some(p) = n.parent {
                let parent = spatial[&p];
                s.world = parent.world * s.world;
                s.visible &= parent.visible;
                s.depth += parent.depth;
            }
            if s.depth > MAX_DEPTH {
                return Err(SceneError::Limit("128 hierarchy levels"));
            }
            if !s.world.is_finite()
                || !s.world.determinant().is_finite()
                || s.world.determinant() == 0.
            {
                return Err(SceneError::Transform(id));
            }
            order.push(id);
            spatial.insert(id, s);
            if let Some(kids) = children.get(&id) {
                queue.extend(kids);
            }
        }
        if spatial.len() != self.nodes.len() {
            return Err(SceneError::Cycle(
                *self
                    .nodes
                    .keys()
                    .find(|id| !spatial.contains_key(id))
                    .unwrap(),
            ));
        }
        self.validate_links()?;
        paths.check(self, &spatial)?;
        for (id, link) in links {
            link.check_node(self, id)?;
        }
        for (id, reach) in reaches {
            reach.check_node(self, id)?;
        }
        for (id, tween) in tweens {
            tween.check_node(self, id)?;
        }
        for (id, exit) in exits {
            exit.check_node(self, id)?;
        }
        let mut shapes = BTreeMap::<NodeId, usize>::new();
        for (id, part) in parts {
            let count = shapes.entry(part.check_node(self, id)?).or_default();
            *count += 1;
            if *count > crate::Collider::LIMIT {
                return Err(SceneError::Limit("64 colliders on one body"));
            }
        }
        // Validate ancestors only after the cycle and depth checks.
        for (id, body) in bodies {
            body.check_node(self, id, shapes.contains_key(&id))?;
        }
        for (id, joint) in joints {
            joint.check_node(self, id)?;
        }
        let mut controls = crate::character::CharacterChecks::default();
        for (id, c) in characters {
            controls.check(self, id, c)?;
        }

        Ok(Hierarchy {
            order,
            spatial,
            assets,
        })
    }
    fn walk(
        &self,
        owner: NodeId,
        key: &str,
        value: &Value,
        depth: usize,
        assets: &mut BTreeSet<AssetId>,
    ) -> SceneResult<()> {
        if depth > MAX_PROPERTIES_DEPTH {
            return Err(SceneError::Limit("48 levels of component properties"));
        }
        let bad = || SceneError::Component(owner, key.to_owned());
        match value {
            Value::Object(m) if m.contains_key("$node") => {
                if m.len() != 1 {
                    return Err(bad());
                }
                let target = NodeId(m["$node"].as_u64().ok_or_else(bad)?);
                if !self.nodes.contains_key(&target) {
                    return Err(SceneError::BrokenLink { owner, target });
                }
            }
            Value::Object(m) if m.contains_key("$asset") => {
                if m.len() != 1 {
                    return Err(bad());
                }
                let id = m["$asset"].as_str().ok_or_else(bad)?;
                assets.insert(AssetId::new(id).map_err(|_| bad())?);
            }
            Value::Object(m) => {
                for v in m.values() {
                    self.walk(owner, key, v, depth + 1, assets)?;
                }
            }
            Value::Array(a) => {
                for v in a {
                    self.walk(owner, key, v, depth + 1, assets)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub fn edit<T>(&mut self, f: impl FnOnce(&mut Edit) -> SceneResult<T>) -> SceneResult<T> {
        let (new, _, v, _) = self.modified(None, f)?;
        *self = new;
        Ok(v)
    }
    pub(crate) fn modified<T>(
        &self,
        selection: Option<NodeId>,
        f: impl FnOnce(&mut Edit) -> SceneResult<T>,
    ) -> SceneResult<(Self, Option<NodeId>, T, usize)> {
        let mut edit = Edit {
            doc: self.clone(),
            selection,
        };
        let v = f(&mut edit)?;
        let len = edit.doc.encoded_len()?;
        if let Some(id) = edit.selection {
            edit.doc.node(id)?;
        }
        Ok((edit.doc, edit.selection, v, len))
    }
    fn subtree(&self, root: NodeId) -> SceneResult<BTreeSet<NodeId>> {
        self.node(root)?;
        let mut ids = BTreeSet::from([root]);
        for id in self.hierarchy()?.order {
            if self.nodes[&id]
                .parent
                .is_some_and(|parent| ids.contains(&parent))
            {
                ids.insert(id);
            }
        }
        Ok(ids)
    }
}

/// Only available inside an edit transaction. The caller can make coordinated
/// changes, including replacing references and then deleting their old targets.
pub struct Edit {
    pub(crate) doc: SceneDocument,
    selection: Option<NodeId>,
}
impl Edit {
    pub fn document(&self) -> &SceneDocument {
        &self.doc
    }
    pub fn rename_scene(&mut self, name: impl Into<String>) {
        self.doc.name = name.into();
    }
    pub fn node(&mut self, id: NodeId) -> SceneResult<&mut Node> {
        self.doc
            .nodes
            .get_mut(&id)
            .map(|n| &mut **n)
            .ok_or(SceneError::Missing(id))
    }
    pub fn select(&mut self, id: Option<NodeId>) {
        self.selection = id;
    }
    pub fn selection(&self) -> Option<NodeId> {
        self.selection
    }
    fn allocate(&mut self) -> SceneResult<NodeId> {
        if self.doc.nodes.len() >= MAX_NODES {
            return Err(SceneError::Limit("65,536 nodes"));
        }
        let id = NodeId(self.doc.next_id);
        self.doc.next_id = self
            .doc
            .next_id
            .checked_add(1)
            .ok_or(SceneError::InvalidIds)?;
        Ok(id)
    }
    pub fn insert(
        &mut self,
        name: impl Into<String>,
        parent: Option<NodeId>,
    ) -> SceneResult<NodeId> {
        if let Some(p) = parent {
            self.doc.node(p)?;
        }
        let id = self.allocate()?;
        self.doc.nodes.insert(
            id,
            Node {
                name: name.into(),
                parent,
                local: LocalTransform::default(),
                visible: true,
                components: BTreeMap::new(),
            }
            .into(),
        );
        Ok(id)
    }
    pub fn reparent(&mut self, id: NodeId, to: Option<NodeId>, keep: Preserve) -> SceneResult<()> {
        if self.doc.node(id)?.parent == to {
            return Ok(());
        }
        let mut at = to;
        for _ in 0..=MAX_DEPTH {
            let Some(a) = at else {
                break;
            };
            if a == id {
                return Err(SceneError::Cycle(id));
            }
            at = self.doc.node(a)?.parent;
        }
        if at.is_some() {
            return Err(SceneError::Limit("parent depth"));
        }
        if keep == Preserve::World {
            let info = self.doc.hierarchy()?;
            let parent = to.map_or(Mat4::IDENTITY, |p| info.spatial[&p].world);
            let inverse = parent
                .try_inverse()
                .filter(|m| m.is_finite())
                .ok_or(SceneError::Transform(to.unwrap_or(id)))?;
            let local = inverse * info.spatial[&id].world;
            self.node(id)?.local = LocalTransform::from_matrix(id, local)?;
        }
        self.node(id)?.parent = to;
        Ok(())
    }
    pub fn delete(&mut self, id: NodeId) -> SceneResult<usize> {
        let ids = self.doc.subtree(id)?;
        if self.selection.is_some_and(|s| ids.contains(&s)) {
            self.selection = self.doc.nodes[&id].parent;
        }
        for key in &ids {
            self.doc.nodes.remove(key);
        }
        Ok(ids.len())
    }
    pub fn instantiate(
        &mut self,
        prefab: &Prefab,
        parent: Option<NodeId>,
    ) -> SceneResult<Instance> {
        if let Some(p) = parent {
            self.doc.node(p)?;
        }
        self.copy(&prefab.doc, prefab.root, parent)
    }
    /// Duplicate in the same document. Links outside the subtree stay local
    /// to the document. Prefab export requires a self-contained tree.
    pub fn duplicate(&mut self, root: NodeId) -> SceneResult<Instance> {
        let parent = self.doc.node(root)?.parent;
        let copy = self.doc.extract(root)?;
        self.copy(&copy, root, parent)
    }
    fn copy(
        &mut self,
        src: &SceneDocument,
        root: NodeId,
        parent: Option<NodeId>,
    ) -> SceneResult<Instance> {
        if self.doc.nodes.len() + src.nodes.len() > MAX_NODES {
            return Err(SceneError::Limit("65,536 nodes"));
        }
        let mut ids = BTreeMap::new();
        for (id, _) in src.nodes() {
            ids.insert(id, self.allocate()?);
        }
        for (id, node) in src.nodes() {
            let mut n = node.clone();
            n.parent = if root == id {
                parent
            } else {
                node.parent.map(|p| ids[&p])
            };
            for v in n.components.values_mut() {
                remap(v, &ids);
            }
            self.doc.nodes.insert(ids[&id], n.into());
        }
        let root = ids[&root];
        self.select(Some(root));
        Ok(Instance { root, ids })
    }
}
fn remap(value: &mut Value, ids: &BTreeMap<NodeId, NodeId>) {
    match value {
        Value::Object(obj) => {
            if let Some(old) = obj.get("$node").and_then(Value::as_u64) {
                if let Some(new) = ids.get(&NodeId(old)) {
                    obj.insert("$node".into(), new.0.into());
                }
            } else {
                for child in obj.values_mut() {
                    remap(child, ids);
                }
            }
        }
        Value::Array(arr) => {
            for child in arr {
                remap(child, ids);
            }
        }
        _ => {}
    }
}
#[derive(Clone, Debug)]
pub struct Instance {
    pub root: NodeId,
    pub ids: BTreeMap<NodeId, NodeId>,
}
#[derive(Clone, Debug)]
pub struct Prefab {
    doc: SceneDocument,
    root: NodeId,
}
impl SceneDocument {
    fn extract(&self, root: NodeId) -> SceneResult<Self> {
        let tree = self.subtree(root)?;
        let mut nodes: BTreeMap<_, _> = tree
            .into_iter()
            .map(|id| (id, self.nodes[&id].clone()))
            .collect();
        nodes.get_mut(&root).unwrap().parent = None;
        Ok(Self {
            version: SCENE_VERSION,
            name: nodes[&root].name.clone(),
            next_id: self.next_id,
            nodes,
        })
    }
}
impl Prefab {
    pub fn capture(doc: &SceneDocument, root: NodeId) -> SceneResult<Self> {
        Self::from_scene(doc.extract(root)?)
    }
    pub fn from_scene(doc: SceneDocument) -> SceneResult<Self> {
        doc.hierarchy()?;
        let doc = doc.into_runtime();
        let mut roots = doc.roots();
        let root = roots.next().ok_or(SceneError::MultipleRoots)?;
        if roots.next().is_some() {
            return Err(SceneError::MultipleRoots);
        }
        drop(roots);
        Ok(Self { doc, root })
    }
    pub fn load(path: impl AsRef<Path>) -> SceneResult<Self> {
        Self::from_scene(SceneDocument::load(path)?)
    }
    pub fn save(&self, path: impl AsRef<Path>) -> SceneResult<()> {
        self.doc.save(path)
    }
    pub fn scene(&self) -> &SceneDocument {
        &self.doc
    }
    pub fn root(&self) -> NodeId {
        self.root
    }
}
