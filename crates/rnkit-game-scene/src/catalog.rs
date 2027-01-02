//! Opt-in project component metadata. Public fields are a whitelist of
//! properties to edit, never a replacement for the component's JSON object.
use crate::{
    AssetId, Edit, NodeId, PrefabLink, SceneDocument, SceneError, SceneResult, SoundAsset,
    SoundListenerData, Value,
};
use serde::Deserialize;
use serde_json::Number;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub const MAX_CATALOG_BYTES: usize = 256 * 1024;
pub const PRIMITIVE_KEY: &str = "rnkit.primitive";
pub const VELOCITY_KEY: &str = "rnkit.velocity";

/// A validated catalog can be shared between documents or attached to a
/// runtime component registry. Loading one never runs a project's code.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComponentCatalog {
    definitions: BTreeMap<String, ComponentSpec>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentSpec {
    pub label: String,
    /// The entire initial object, including fields private to the game.
    pub defaults: Value,
    /// Display order, independent of the serialization order of object keys.
    pub fields: Vec<FieldSpec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    Boolean,
    Integer,
    Number,
    Text,
    Choice,
    Vec2,
    Vec3,
    Rgb,
    Node,
    Asset,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldSpec {
    pub key: String,
    pub label: Option<String>,
    pub kind: FieldKind,
    pub min: Option<Number>,
    pub max: Option<Number>,
    #[serde(default)]
    pub choices: Vec<String>,
    pub max_bytes: Option<usize>,
    /// Text may contain line breaks.
    #[serde(default)]
    pub multiline: bool,
}

fn name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 128 && s.trim() == s && !s.chars().any(char::is_control)
}

impl ComponentCatalog {
    pub const FILE_NAME: &'static str = "game.components.json";
    /// Projects without a catalog accept opaque component data as before.
    /// Invalid, unreadable and linked files must not disable validation.
    pub fn from_project(root: impl AsRef<Path>) -> SceneResult<Self> {
        let path = root.as_ref().join(Self::FILE_NAME);
        match std::fs::symlink_metadata(&path) {
            Ok(_) => Self::load(&path),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(SceneError::File(format!("{} ({e})", path.display()))),
        }
    }

    pub fn load(path: impl AsRef<Path>) -> SceneResult<Self> {
        let path = path.as_ref();
        let bytes = rnkit_game_save::read_bounded(path, MAX_CATALOG_BYTES)
            .map_err(|e| SceneError::File(format!("{} ({e})", path.display())))?;
        Self::parse(&bytes)
    }

    pub fn parse(bytes: &[u8]) -> SceneResult<Self> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Document {
            version: u32,
            components: BTreeMap<String, ComponentSpec>,
        }
        if bytes.len() > MAX_CATALOG_BYTES {
            return Err(SceneError::Limit("256 KiB component catalog"));
        }
        let raw: Document = serde_json::from_value(rnkit_game_save::unique_json(bytes)?)?;
        if raw.version != 1 {
            return Err(SceneError::Json(format!(
                "unsupported component catalog version {}",
                raw.version
            )));
        }
        if raw.components.len() > 128 {
            return Err(SceneError::Limit("128 component definitions"));
        }
        let catalog = Self {
            definitions: raw.components,
        };
        // Check the defaults with the same reference and nesting rules as a
        // real edit. A template cannot assume that any scene node exists.
        let mut demo = SceneDocument::new("Defaults")?;
        demo.edit(|edit| {
            let owner = edit.insert("Defaults", None)?;
            for (key, spec) in catalog.iter() {
                if !name(key)
                    || key.starts_with('$')
                    || matches!(
                        key,
                        PRIMITIVE_KEY
                            | VELOCITY_KEY
                            | rnkit_particles::Effect::KEY
                            | rnkit_game_ui::Widget::KEY
                            | crate::Model3D::KEY
                            | crate::Sprite2D::KEY
                            | crate::TileMap2D::KEY
                            | crate::CollisionMesh::KEY
                            | crate::DrawDistance::KEY
                            | crate::ReverbZone::KEY
                            | crate::Reach::KEY
                            | crate::Picture::KEY
                            | crate::Surface3D::KEY
                            | crate::Terrain::KEY
                            | crate::Decal3D::KEY
                            | crate::Probe3D::KEY
                            | crate::Water3D::KEY
                            | crate::Scatter3D::KEY
                            | crate::NavigationLink::KEY
                            | crate::SoundZone::KEY
                            | crate::Tween::KEY
                            | crate::LevelExit::KEY
                            | crate::Talker::KEY
                            | crate::Cutscene::KEY
                            | crate::Puppet::KEY
                            | crate::Vehicle::KEY
                            | crate::Collider::KEY
                            | crate::Joint::KEY
                            | crate::Brain::KEY
                            | crate::AnimatorGraph::KEY
                            | crate::Light2D::KEY
                            | crate::Ambient2D::KEY
                            | crate::Light3D::KEY
                            | crate::Environment::KEY
                            | crate::Body::KEY
                            | crate::Character::KEY
                            | crate::Patrol::KEY
                            | crate::TileNavigation::KEY
                            | crate::FloorNavigation::KEY
                            | crate::Waypoint::KEY
                            | SoundAsset::SOURCE_KEY
                            | SoundListenerData::KEY
                            | PrefabLink::KEY
                    )
                {
                    return Err(SceneError::Json(format!(
                        "invalid or reserved component key {key:?}"
                    )));
                }
                spec.check()
                    .map_err(|err| SceneError::Json(format!("{key} ({err})")))?;
                edit.node(owner)?
                    .components
                    .insert(key.into(), spec.defaults.clone());
            }
            Ok(())
        })?;
        Ok(catalog)
    }
    /// A separate editor view of the project metadata. Built-in types are
    /// always validated by the scene codec, even without a project catalog.
    pub fn with_builtins(&self) -> SceneResult<Self> {
        let mut catalog = self.clone();
        let particles = ComponentSpec {
            label: "Particle emitter".into(),
            defaults: serde_json::to_value(rnkit_particles::Effect::default())?,
            fields: serde_json::from_str(include_str!("effect_fields.json"))?,
        };
        particles.check().map_err(SceneError::Json)?;
        catalog
            .definitions
            .insert(rnkit_particles::Effect::KEY.into(), particles);
        let widget = ComponentSpec {
            label: "HUD widget".into(),
            defaults: serde_json::to_value(rnkit_game_ui::Widget::default())?,
            fields: serde_json::from_str(include_str!("widget_fields.json"))?,
        };
        widget.check().map_err(SceneError::Json)?;
        catalog
            .definitions
            .insert(rnkit_game_ui::Widget::KEY.into(), widget);
        let mut sprite_fields = serde_json::to_value(crate::Sprite2D::new(
            AssetId::new("source").map_err(|e| SceneError::Json(e.to_string()))?,
        ))?;
        // The required image is assigned through the project browser. The
        // editable metadata contains only settings, never a fabricated ID.
        sprite_fields
            .as_object_mut()
            .ok_or_else(|| SceneError::Json("Expected sprite settings".into()))?
            .remove("image");
        let mut model_fields = serde_json::to_value(crate::Model3D::new(
            AssetId::new("source").map_err(|e| SceneError::Json(e.to_string()))?,
        ))?;
        model_fields
            .as_object_mut()
            .ok_or_else(|| SceneError::Json("Expected model settings".into()))?
            .remove("asset");
        for (key, label, defaults, fields) in [
            (
                crate::TileMap2D::KEY,
                "2D tilemap",
                serde_json::to_value(crate::TileMap2D::default())?,
                include_str!("tile_fields.json"),
            ),
            (
                crate::Model3D::KEY,
                "3D model",
                model_fields,
                include_str!("model_fields.json"),
            ),
            (
                crate::Reach::KEY,
                "Hand or look goal",
                serde_json::to_value(crate::Reach::default())?,
                include_str!("reach_fields.json"),
            ),
            (
                crate::Scatter3D::KEY,
                "Grass and scatter",
                serde_json::to_value(crate::Scatter3D::default())?,
                include_str!("scatter_fields.json"),
            ),
            (
                crate::Water3D::KEY,
                "Water",
                serde_json::to_value(crate::Water3D::default())?,
                include_str!("water_fields.json"),
            ),
            (
                crate::Decal3D::KEY,
                "Decal",
                serde_json::to_value(crate::Decal3D::default())?,
                include_str!("decal_fields.json"),
            ),
            (
                crate::Probe3D::KEY,
                "Reflection probe",
                serde_json::to_value(crate::Probe3D::default())?,
                include_str!("probe_fields.json"),
            ),
            (
                crate::Terrain::KEY,
                "Terrain",
                serde_json::to_value(crate::Terrain::default())?,
                include_str!("terrain_fields.json"),
            ),
            (
                crate::Surface3D::KEY,
                "Surface",
                serde_json::to_value(crate::Surface3D::default())?,
                include_str!("surface_fields.json"),
            ),
            (
                crate::Picture::KEY,
                "Picture",
                serde_json::to_value(crate::Picture::default())?,
                include_str!("picture_fields.json"),
            ),
            (
                crate::NavigationLink::KEY,
                "Ladder or jump",
                serde_json::to_value(crate::NavigationLink::default())?,
                include_str!("navigation_link_fields.json"),
            ),
            (
                crate::DrawDistance::KEY,
                "Draw distance",
                serde_json::to_value(crate::DrawDistance::default())?,
                include_str!("distance_fields.json"),
            ),
            (
                crate::ReverbZone::KEY,
                "Reverb zone",
                serde_json::to_value(crate::ReverbZone::default())?,
                include_str!("reverb_fields.json"),
            ),
            (
                crate::SoundZone::KEY,
                "Sound zone",
                serde_json::to_value(crate::SoundZone::default())?,
                include_str!("sound_zone_fields.json"),
            ),
            (
                crate::Tween::KEY,
                "Tween",
                serde_json::to_value(crate::Tween::default())?,
                include_str!("tween_fields.json"),
            ),
            (
                crate::LevelExit::KEY,
                "Level exit",
                serde_json::to_value(crate::LevelExit::default())?,
                include_str!("exit_fields.json"),
            ),
            (
                crate::Talker::KEY,
                "Talker",
                serde_json::to_value(crate::Talker::default())?,
                include_str!("talker_fields.json"),
            ),
            (
                crate::Cutscene::KEY,
                "Cutscene",
                serde_json::to_value(crate::Cutscene::default())?,
                include_str!("cutscene_fields.json"),
            ),
            (
                crate::Puppet::KEY,
                "Puppet",
                serde_json::to_value(crate::Puppet::default())?,
                include_str!("puppet_fields.json"),
            ),
            (
                crate::Vehicle::KEY,
                "Vehicle",
                serde_json::to_value(crate::Vehicle::default())?,
                include_str!("vehicle_fields.json"),
            ),
            (
                crate::Collider::KEY,
                "Collider",
                serde_json::to_value(crate::Collider::default())?,
                include_str!("collider_fields.json"),
            ),
            (
                crate::Joint::KEY,
                "Joint",
                serde_json::to_value(crate::Joint::default())?,
                include_str!("joint_fields.json"),
            ),
            (
                crate::Brain::KEY,
                "Brain",
                serde_json::to_value(crate::Brain::default())?,
                include_str!("brain_fields.json"),
            ),
            (
                crate::AnimatorGraph::KEY,
                "Animator",
                serde_json::to_value(crate::AnimatorGraph::default())?,
                include_str!("animator_fields.json"),
            ),
            (
                crate::Light2D::KEY,
                "2D light",
                serde_json::to_value(crate::Light2D::default())?,
                include_str!("light2d_fields.json"),
            ),
            (
                crate::Ambient2D::KEY,
                "2D ambient light",
                serde_json::to_value(crate::Ambient2D::default())?,
                include_str!("ambient2d_fields.json"),
            ),
            (
                crate::Light3D::KEY,
                "3D light",
                serde_json::to_value(crate::Light3D::default())?,
                include_str!("light_fields.json"),
            ),
            (
                crate::Environment::KEY,
                "3D environment",
                serde_json::to_value(crate::Environment::default())?,
                include_str!("environment_fields.json"),
            ),
            (
                crate::Body::KEY,
                "Rigid body",
                serde_json::to_value(crate::Body::default())?,
                include_str!("body_fields.json"),
            ),
            (
                crate::Character::KEY,
                "Character",
                serde_json::to_value(crate::Character::default())?,
                include_str!("character_fields.json"),
            ),
            (
                crate::Sprite2D::KEY,
                "2D sprite",
                sprite_fields,
                include_str!("sprite_fields.json"),
            ),
            (
                crate::Patrol::KEY,
                "Patrol",
                serde_json::to_value(crate::Patrol::default())?,
                include_str!("patrol_fields.json"),
            ),
            (
                crate::TileNavigation::KEY,
                "Tile navigation",
                serde_json::to_value(crate::TileNavigation::default())?,
                include_str!("tile_navigation_fields.json"),
            ),
            (
                crate::FloorNavigation::KEY,
                "Floor navigation",
                serde_json::to_value(crate::FloorNavigation::default())?,
                include_str!("floor_navigation_fields.json"),
            ),
            (
                crate::Waypoint::KEY,
                "Waypoint",
                serde_json::to_value(crate::Waypoint::default())?,
                include_str!("waypoint_fields.json"),
            ),
        ] {
            let spec = ComponentSpec {
                label: label.into(),
                defaults,
                fields: serde_json::from_str(fields)?,
            };
            spec.check().map_err(SceneError::Json)?;
            catalog.definitions.insert(key.into(), spec);
        }
        Ok(catalog)
    }
    pub fn get(&self, key: &str) -> Option<&ComponentSpec> {
        self.definitions.get(key)
    }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&str, &ComponentSpec)> {
        self.definitions
            .iter()
            .map(|(key, spec)| (key.as_str(), spec))
    }
    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty()
    }
    /// Validate the declared components only. Other project data is opaque.
    pub fn validate(&self, doc: &SceneDocument) -> SceneResult<()> {
        if self.is_empty() {
            return Ok(());
        }
        for (id, node) in doc.nodes() {
            for (key, raw) in &node.components {
                if let Some(spec) = self.get(key) {
                    if matches!(
                        key.as_str(),
                        rnkit_game_ui::Widget::KEY
                            | crate::Sprite2D::KEY
                            | crate::TileMap2D::KEY
                            | crate::Model3D::KEY
                            | crate::DrawDistance::KEY
                            | crate::ReverbZone::KEY
                            | crate::Reach::KEY
                            | crate::Picture::KEY
                            | crate::Surface3D::KEY
                            | crate::Terrain::KEY
                            | crate::Decal3D::KEY
                            | crate::Probe3D::KEY
                            | crate::Water3D::KEY
                            | crate::Scatter3D::KEY
                            | crate::NavigationLink::KEY
                            | crate::SoundZone::KEY
                            | crate::Tween::KEY
                            | crate::LevelExit::KEY
                            | crate::Talker::KEY
                            | crate::Cutscene::KEY
                            | crate::Puppet::KEY
                            | crate::Vehicle::KEY
                            | crate::Collider::KEY
                            | crate::Joint::KEY
                            | crate::Brain::KEY
                            | crate::AnimatorGraph::KEY
                            | crate::Light2D::KEY
                            | crate::Ambient2D::KEY
                            | crate::Light3D::KEY
                            | crate::Environment::KEY
                            | crate::Body::KEY
                            | crate::Character::KEY
                    ) {
                        // The scene codec validates these settings and applies defaults.
                        continue;
                    }
                    spec.validate(raw)
                        .map_err(|err| SceneError::Component(id, format!("{key} ({err})")))?;
                }
            }
        }
        Ok(())
    }
    /// Insert a complete default object. An existing component cannot be
    /// overwritten by a repeated Add command.
    pub fn add(&self, edit: &mut Edit, id: NodeId, key: &str) -> SceneResult<()> {
        let spec = self
            .get(key)
            .ok_or_else(|| SceneError::Component(id, format!("unknown component {key}")))?;
        if key == crate::Model3D::KEY {
            return Err(SceneError::Component(
                id,
                "Choose a GLB model in Project and use Assign.".into(),
            ));
        }
        if key == crate::Sprite2D::KEY {
            return Err(SceneError::Component(
                id,
                "Choose an image in Project and use Assign.".into(),
            ));
        }
        let node = edit.node(id)?;
        if node.components.contains_key(key) {
            return Err(SceneError::Component(
                id,
                format!("{key} is already attached"),
            ));
        }
        if key == crate::Body::KEY && node.components.contains_key(crate::TileMap2D::KEY) {
            return edit.set_tile_collision(id, true);
        }
        if key == crate::Character::KEY {
            let c = match node.read::<crate::Body>(crate::Body::KEY)? {
                Some(b) if b.space == crate::BodySpace::Spatial => crate::Character::walker(),
                _ => crate::Character::platformer(),
            };
            return c.attach(node);
        }
        node.components.insert(key.into(), spec.defaults.clone());
        Ok(())
    }
    /// Modify exactly one exposed field inside a normal scene transaction.
    pub fn set(
        &self,
        edit: &mut Edit,
        id: NodeId,
        key: &str,
        field: &str,
        value: Value,
    ) -> SceneResult<()> {
        let input = self
            .get(key)
            .and_then(|c| c.field(field))
            .ok_or_else(|| SceneError::Component(id, format!("{key}.{field} is not exposed")))?;
        input
            .validate(&value)
            .map_err(|err| SceneError::Component(id, format!("{key}.{field} ({err})")))?;
        if matches!(
            key,
            crate::TileMap2D::KEY
                | rnkit_game_ui::Widget::KEY
                | crate::Sprite2D::KEY
                | crate::Model3D::KEY
                | crate::DrawDistance::KEY
                | crate::ReverbZone::KEY
                | crate::Reach::KEY
                | crate::Picture::KEY
                | crate::Surface3D::KEY
                | crate::Terrain::KEY
                | crate::Decal3D::KEY
                | crate::Probe3D::KEY
                | crate::Water3D::KEY
                | crate::Scatter3D::KEY
                | crate::NavigationLink::KEY
                | crate::SoundZone::KEY
                | crate::Tween::KEY
                | crate::LevelExit::KEY
                | crate::Talker::KEY
                | crate::Cutscene::KEY
                | crate::Puppet::KEY
                | crate::Vehicle::KEY
                | crate::Collider::KEY
                | crate::Joint::KEY
                | crate::Brain::KEY
                | crate::AnimatorGraph::KEY
                | crate::Light2D::KEY
                | crate::Ambient2D::KEY
                | crate::Light3D::KEY
                | crate::Environment::KEY
                | crate::Body::KEY
                | crate::Character::KEY
        ) {
            let target = edit
                .node(id)?
                .components
                .get_mut(key)
                .and_then(Value::as_object_mut)
                .ok_or_else(|| SceneError::Component(id, format!("missing {key}")))?;
            target.insert(field.to_owned(), value);
            return Ok(());
        }
        let target = edit
            .node(id)?
            .components
            .get_mut(key)
            .and_then(|v| v.get_mut(field))
            .ok_or_else(|| SceneError::Component(id, format!("missing {key}.{field}")))?;
        *target = value;
        Ok(())
    }
}

fn has_node(v: &Value) -> bool {
    match v {
        Value::Object(x) => x.contains_key("$node") || x.values().any(has_node),
        Value::Array(x) => x.iter().any(has_node),
        _ => false,
    }
}
impl ComponentSpec {
    pub fn field(&self, key: &str) -> Option<&FieldSpec> {
        self.fields.iter().find(|field| field.key == key)
    }
    fn check(&self) -> Result<(), String> {
        if !name(&self.label) || !(1..=32).contains(&self.fields.len()) {
            return Err("expected a label and 1 to 32 fields".into());
        }
        let mut keys = BTreeSet::new();
        for field in &self.fields {
            if !keys.insert(&field.key) {
                return Err(format!("duplicate field {}", field.key));
            }
            field.check().map_err(|e| format!("{} ({e})", field.key))?;
        }
        if has_node(&self.defaults) {
            return Err("node references must start empty".into());
        }
        self.validate(&self.defaults)
    }
    pub fn validate(&self, value: &Value) -> Result<(), String> {
        let values = value.as_object().ok_or("expected a component object")?;
        for input in &self.fields {
            let value = values
                .get(&input.key)
                .ok_or_else(|| format!("missing {}", input.key))?;
            input
                .validate(value)
                .map_err(|e| format!("{} ({e})", input.key))?;
        }
        Ok(())
    }
}

impl FieldSpec {
    pub fn title(&self) -> &str {
        self.label.as_deref().unwrap_or(&self.key)
    }
    fn check(&self) -> Result<(), String> {
        use FieldKind::*;
        if !name(&self.key) || self.key.starts_with('$') || !name(self.title()) {
            return Err("invalid field name or label".into());
        }
        if self.min.is_some() || self.max.is_some() {
            match self.kind {
                Integer
                    if self
                        .min
                        .iter()
                        .chain(&self.max)
                        .any(|v| v.as_i64().is_none()) =>
                {
                    return Err("expected signed integer bounds".into());
                }
                Integer | Number | Vec2 | Vec3 => {}
                _ => return Err("ranges require a numeric field".into()),
            }
            if let (Some(a), Some(b)) = (&self.min, &self.max) {
                let reversed = if self.kind == Integer {
                    a.as_i64() > b.as_i64()
                } else {
                    a.as_f64() > b.as_f64()
                };
                if reversed {
                    return Err("minimum exceeds maximum".into());
                }
            }
        }
        if self.max_bytes.is_some_and(|n| {
            self.kind != Text || !(1..=if self.multiline { 65536 } else { 4096 }).contains(&n)
        }) {
            return Err(
                "max_bytes is for text and must be 1 to 4096, or 65536 with several lines".into(),
            );
        }
        if self.kind == Choice {
            let mut values = BTreeSet::new();
            if !(1..=64).contains(&self.choices.len())
                || self.choices.iter().any(|s| !name(s) || !values.insert(s))
            {
                return Err("expected 1 to 64 distinct choices".into());
            }
        } else if !self.choices.is_empty() {
            return Err("only a choice field accepts choices".into());
        }
        Ok(())
    }
    fn number(&self, v: &Value) -> Result<(), String> {
        let x = v
            .as_f64()
            .filter(|x| x.is_finite())
            .ok_or("expected a finite number")?;
        if let Some(n) = self.min.as_ref().and_then(Number::as_f64)
            && x < n
        {
            return Err(format!("minimum is {n}"));
        }
        if let Some(n) = self.max.as_ref().and_then(Number::as_f64)
            && x > n
        {
            return Err(format!("maximum is {n}"));
        }
        Ok(())
    }
    pub fn validate(&self, v: &Value) -> Result<(), String> {
        use FieldKind::*;
        match self.kind {
            Number => self.number(v),
            Integer => {
                let x = v.as_i64().ok_or("expected a signed integer")?;
                if let Some(n) = self.min.as_ref().and_then(serde_json::Number::as_i64)
                    && x < n
                {
                    return Err(format!("minimum is {n}"));
                }
                if let Some(n) = self.max.as_ref().and_then(serde_json::Number::as_i64)
                    && x > n
                {
                    return Err(format!("maximum is {n}"));
                }
                Ok(())
            }
            Vec2 | Vec3 => {
                let count = if self.kind == Vec2 { 2 } else { 3 };
                let values = v
                    .as_array()
                    .filter(|a| a.len() == count)
                    .ok_or_else(|| format!("expected {count} numbers"))?;
                for x in values {
                    self.number(x)?;
                }
                Ok(())
            }
            Rgb if v.as_array().is_some_and(|a| {
                a.len() == 3 && a.iter().all(|n| n.as_u64().is_some_and(|x| x <= 255))
            }) =>
            {
                Ok(())
            }
            Boolean if v.is_boolean() => Ok(()),
            Text => {
                let limit = self.max_bytes.unwrap_or(1024);
                if v.as_str().is_some_and(|x| {
                    x.len() <= limit
                        && !x
                            .chars()
                            .any(|c| c.is_control() && !(self.multiline && c == '\n'))
                }) {
                    Ok(())
                } else {
                    Err(format!(
                        "expected single-line text of at most {limit} bytes"
                    ))
                }
            }
            Choice
                if v.as_str()
                    .is_some_and(|s| self.choices.iter().any(|c| c == s)) =>
            {
                Ok(())
            }
            Node | Asset if v.is_null() => Ok(()),
            Node if v.as_object().is_some_and(|m| {
                m.len() == 1
                    && m.get("$node")
                        .and_then(Value::as_u64)
                        .is_some_and(|n| n > 0)
            }) =>
            {
                Ok(())
            }
            Asset
                if v.as_object().is_some_and(|m| {
                    m.len() == 1
                        && m.get("$asset")
                            .and_then(Value::as_str)
                            .is_some_and(AssetId::valid)
                }) =>
            {
                Ok(())
            }
            _ => Err(format!("invalid {:?} value", self.kind)),
        }
    }
}
