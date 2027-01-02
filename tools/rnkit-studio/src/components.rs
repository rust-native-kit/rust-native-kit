//! Snapshot only the selected node's editable values. Keep the full objects
//! in the document, including project-specific data the inspector cannot see.
use crate::Inspector;
use anyhow::{Context, Result, bail, ensure};
use rnkit_game::scene::{
    AssetId, Body, BodySpace, Character, ComponentCatalog, ComponentSpec, Edit, FieldKind,
    FieldSpec, FloorNavigation, Joint, JointKind, Node, NodeId, Patrol, SceneError, SceneResult,
    TileNavigation, Value, asset_reference,
};
use std::{collections::BTreeMap, sync::Arc};

type Fields = BTreeMap<String, Value>;
type Attached = BTreeMap<String, Arc<Fields>>;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Components {
    catalog: Arc<ComponentCatalog>,
    attached: Arc<Attached>,
}

fn exposed(spec: &ComponentSpec, object: &Value) -> Arc<Fields> {
    // Both a document entering the editor and all defaults have been validated.
    Arc::new(
        spec.fields
            .iter()
            .map(|f| {
                (
                    f.key.clone(),
                    object.get(&f.key).unwrap_or(&spec.defaults[&f.key]).clone(),
                )
            })
            .collect(),
    )
}

impl Components {
    pub fn capture(catalog: &Arc<ComponentCatalog>, node: &Node) -> Option<Self> {
        if catalog.is_empty() {
            return None;
        }
        let attached = node
            .components
            .iter()
            .filter_map(|(key, raw)| {
                let spec = catalog.get(key)?;
                Some((key.clone(), exposed(spec, raw)))
            })
            .collect();
        Some(Self {
            catalog: catalog.clone(),
            attached: Arc::new(attached),
        })
    }
}

impl Inspector {
    pub fn catalog(&self) -> Option<&ComponentCatalog> {
        self.components.as_ref().map(|c| c.catalog.as_ref())
    }
    pub fn component_attached(&self, key: &str) -> bool {
        self.components
            .as_ref()
            .is_some_and(|c| c.attached.contains_key(key))
    }
    pub fn field_value(&self, key: &str, field: &str) -> Option<&Value> {
        self.components.as_ref()?.attached.get(key)?.get(field)
    }
    pub fn add_component(&mut self, key: &str) -> Result<()> {
        ensure!(
            key != rnkit_game::scene::Sprite2D::KEY,
            "Choose an image in Project and use Assign."
        );
        ensure!(
            key != rnkit_game::scene::Model3D::KEY,
            "Choose a GLB model in Project and use Assign."
        );
        if matches!(key, TileNavigation::KEY | FloorNavigation::KEY) {
            ensure!(
                self.component_attached(Patrol::KEY),
                "Add a patrol or attach a route before choosing walls."
            );
            let (plane, name) = if key == FloorNavigation::KEY {
                ("xz", "floor")
            } else {
                ("xy", "tile")
            };
            ensure!(
                self.field_value(Patrol::KEY, "plane")
                    .and_then(Value::as_str)
                    == Some(plane),
                "Choose {} in Patrol → Axes to use {name} navigation.",
                plane.to_ascii_uppercase()
            );
        }
        if key == Joint::KEY && !self.component_attached(Body::KEY) {
            self.add_component(Body::KEY)?;
        }
        let route = self.component_attached(Patrol::KEY)
            && self
                .field_value(Patrol::KEY, "drive")
                .and_then(Value::as_str)
                != Some("intent");
        let c = self.components.as_mut().context("No project components")?;
        let spec = c
            .catalog
            .get(key)
            .with_context(|| format!("Unknown component {key}"))?;
        ensure!(!c.attached.contains_key(key), "{key} already attached");
        let mut values = exposed(spec, &spec.defaults);
        if key == Character::KEY {
            ensure!(
                self.velocity.is_none(),
                "Use Create → Make player to replace Velocity, or remove Velocity first."
            );
            if !c.attached.contains_key(Body::KEY) {
                let spec = c
                    .catalog
                    .get(Body::KEY)
                    .context("Missing rigid body definition")?;
                let shape = exposed(spec, &serde_json::to_value(self.character_body)?);
                Arc::make_mut(&mut c.attached).insert(Body::KEY.to_owned(), shape);
            }
            values = exposed(spec, &serde_json::to_value(self.default_character)?);
        }
        if key == Body::KEY {
            let fields = Arc::make_mut(&mut values);
            fields.insert(
                "space".into(),
                Value::from(if self.body_space == BodySpace::Planar {
                    "2d"
                } else {
                    "3d"
                }),
            );
            if c.attached.contains_key(crate::TileMap2D::KEY) {
                fields.insert("space".into(), Value::from("2d"));
                fields.insert("kind".into(), Value::from("fixed"));
            } else if route {
                fields.insert("kind".into(), Value::from("kinematic"));
            }
        }
        Arc::make_mut(&mut c.attached).insert(key.to_owned(), values);
        Ok(())
    }
    pub fn remove_component(&mut self, key: &str) -> Result<()> {
        let c = self.components.as_mut().context("No project components")?;
        ensure!(c.attached.contains_key(key), "{key} is not attached");
        ensure!(
            key != Patrol::KEY || !c.attached.contains_key(TileNavigation::KEY),
            "Remove Tile navigation before removing this Patrol."
        );
        ensure!(
            key != Patrol::KEY || !c.attached.contains_key(FloorNavigation::KEY),
            "Remove Floor navigation before removing this Patrol."
        );
        Arc::make_mut(&mut c.attached).remove(key);
        Ok(())
    }
    fn field(&self, key: &str, field: &str) -> Result<&FieldSpec> {
        self.catalog()
            .and_then(|c| c.get(key)?.field(field))
            .with_context(|| format!("{key}.{field} is not exposed"))
    }
    pub fn set_field(&mut self, key: &str, field: &str, value: Value) -> Result<()> {
        let spec = self.field(key, field)?;
        spec.validate(&value).map_err(|why| {
            let title = spec.title();
            if let (Some(min), Some(max)) = (&spec.min, &spec.max) {
                anyhow::anyhow!("{title} must be between {min} and {max} ({key}.{field}, {why})")
            } else {
                anyhow::anyhow!("{title} ({key}.{field}) · {why}")
            }
        })?;
        let Some(before) = self.field_value(key, field) else {
            bail!("{key} is not attached")
        };
        if *before == value {
            return Ok(());
        }
        if key == Joint::KEY && field == "kind" {
            self.follow_joint_kind(&value);
        }
        let c = self.components.as_mut().unwrap();
        let fields = Arc::make_mut(&mut c.attached).get_mut(key).unwrap();
        *Arc::make_mut(fields).get_mut(field).unwrap() = value;
        Ok(())
    }
    /// Degrees and meters share the same fields. Values the user never touched
    /// change to a useful start for the new type, edited ones stay.
    fn follow_joint_kind(&mut self, next: &Value) {
        let kind = |v: Option<&Value>| {
            v.and_then(|v| serde_json::from_value::<JointKind>(v.clone()).ok())
                .and_then(|kind| serde_json::to_value(Joint::new(kind, None)).ok())
        };
        let (Some(old), Some(new)) = (kind(self.field_value(Joint::KEY, "kind")), kind(Some(next)))
        else {
            return;
        };
        let c = self.components.as_mut().unwrap();
        let fields = Arc::make_mut(&mut c.attached).get_mut(Joint::KEY).unwrap();
        for name in ["axis", "min", "max", "speed"] {
            if fields.get(name) == old.get(name) {
                Arc::make_mut(fields).insert(name.into(), new[name].clone());
            }
        }
    }
    /// Human-readable representation for the native controls. Never expose
    /// arbitrary JSON. Keep project-defined field precision intact.
    pub fn field_text(&self, key: &str, field: &str) -> Option<String> {
        let spec = self.field(key, field).ok()?;
        let v = self.field_value(key, field)?;
        use FieldKind::*;
        Some(match spec.kind {
            // The input has one line. Show a break as it is typed.
            Text if spec.multiline => v.as_str()?.replace('\n', "\\n"),
            Text | Choice => v.as_str()?.to_owned(),
            Vec2 | Vec3 => v
                .as_array()?
                .iter()
                .map(|v| number_text(key, v))
                .collect::<Vec<_>>()
                .join(", "),
            Rgb => format!(
                "#{:02X}{:02X}{:02X}",
                v[0].as_u64()?,
                v[1].as_u64()?,
                v[2].as_u64()?
            ),
            Node | Asset if v.is_null() => String::new(),
            Node => format!("#{}", v["$node"].as_u64()?),
            Asset => v["$asset"].as_str()?.to_owned(),
            Number => number_text(key, v),
            Boolean | Integer => v.to_string(),
        })
    }
    pub fn set_field_text(&mut self, key: &str, field: &str, input: &str) -> Result<()> {
        if self.field_text(key, field).as_deref() == Some(input) {
            return Ok(());
        }
        let spec = self.field(key, field)?;
        let kind = spec.kind;
        let broken = spec.multiline.then(|| input.replace("\\n", "\n"));
        let value = parse(kind, broken.as_deref().unwrap_or(input))
            .map_err(|err| anyhow::anyhow!("{key}.{field} ({err})"))?;
        self.set_field(key, field, value)
    }

    pub(super) fn apply_components(&self, original: &Self, edit: &mut Edit) -> SceneResult<()> {
        let (before, after) = match (&original.components, &self.components) {
            (None, None) => return Ok(()),
            (Some(a), Some(b)) if Arc::ptr_eq(&a.catalog, &b.catalog) => (a, b),
            _ => {
                return Err(SceneError::Component(
                    self.id,
                    "project definitions changed".into(),
                ));
            }
        };
        let catalog = &before.catalog;
        for (key, spec) in catalog.iter() {
            let old = before.attached.get(key);
            let Some(fields) = after.attached.get(key) else {
                if old.is_some() {
                    edit.node(self.id)?.components.remove(key);
                }
                continue;
            };
            if old.is_none() {
                catalog.add(edit, self.id, key)?;
            }
            for (field, value) in fields.iter() {
                let previous = old
                    .and_then(|m| m.get(field))
                    .unwrap_or(&spec.defaults[field]);
                if value == previous {
                    continue;
                }
                if spec.field(field).is_some_and(|s| s.kind == FieldKind::Node)
                    && let Some(id) = value.get("$node").and_then(Value::as_u64)
                    && edit.document().node(NodeId(id)).is_err()
                {
                    return Err(SceneError::Component(
                        self.id,
                        format!("{key}.{field} (missing node #{id})"),
                    ));
                }
                catalog.set(edit, self.id, key, field, value.clone())?;
            }
        }
        Ok(())
    }
}

// JSON may store an engine f32 widened to f64. Print the shortest spelling
// that recovers the exact engine value. Preserve the original JSON whenever
// the user only reads this field or edits a different one.
fn number_text(key: &str, value: &Value) -> String {
    let builtin = matches!(
        key,
        FloorNavigation::KEY
            | TileNavigation::KEY
            | Patrol::KEY
            | Character::KEY
            | Body::KEY
            | crate::Waypoint::KEY
            | crate::Sprite2D::KEY
            | crate::TileMap2D::KEY
            | crate::Model3D::KEY
            | rnkit_game::scene::Light3D::KEY
            | rnkit_game::scene::Light2D::KEY
            | rnkit_game::scene::AnimatorGraph::KEY
            | rnkit_game::scene::Ambient2D::KEY
            | Joint::KEY
            | rnkit_game::scene::Tween::KEY
            | rnkit_game::scene::DrawDistance::KEY
            | rnkit_game::scene::ReverbZone::KEY
            | rnkit_game::scene::SoundZone::KEY
            | rnkit_game::scene::Reach::KEY
            | rnkit_game::scene::Picture::KEY
            | rnkit_game::scene::Surface3D::KEY
            | rnkit_game::scene::Decal3D::KEY
            | rnkit_game::scene::Probe3D::KEY
            | rnkit_game::scene::Water3D::KEY
            | rnkit_game::scene::Scatter3D::KEY
            | rnkit_game::scene::Terrain::KEY
            | rnkit_game::scene::NavigationLink::KEY
            | rnkit_game::scene::Collider::KEY
            | rnkit_game::scene::Environment::KEY
            | crate::Widget::KEY
            | crate::Effect::KEY
    );
    if builtin
        && value.is_f64()
        && let Some(raw) = value.as_f64()
    {
        let short = raw as f32;
        if short.is_finite() && f64::from(short) == raw {
            return short.to_string();
        }
    }
    value.to_string()
}

fn number(text: &str) -> Result<Value> {
    let v = text.trim().parse::<f64>().context("Enter a number")?;
    ensure!(v.is_finite(), "Enter a finite number");
    Ok(Value::from(v))
}
fn parse(kind: FieldKind, input: &str) -> Result<Value> {
    use FieldKind::*;
    let s = input.trim();
    Ok(match kind {
        Text | Choice => Value::from(input),
        Boolean => Value::from(s.parse::<bool>().context("Use true or false")?),
        Integer => Value::from(s.parse::<i64>().context("Enter a signed integer")?),
        Number => number(s)?,
        Vec2 | Vec3 => {
            let count = if kind == Vec2 { 2 } else { 3 };
            let parts = s
                .split(',')
                .take(count + 1)
                .map(number)
                .collect::<Result<Vec<_>>>()?;
            ensure!(
                parts.len() == count,
                "Enter {count} comma-separated numbers"
            );
            Value::Array(parts)
        }
        Rgb => {
            let hex = s.strip_prefix('#').unwrap_or(s);
            ensure!(
                hex.len() == 6 && hex.bytes().all(|ch| ch.is_ascii_hexdigit()),
                "Use #RRGGBB"
            );
            let n = u32::from_str_radix(hex, 16)?;
            Value::from([n >> 16, (n >> 8) & 255, n & 255])
        }
        Node | Asset if s.is_empty() => Value::Null,
        Node => NodeId(
            s.strip_prefix('#')
                .unwrap_or(s)
                .parse()
                .context("Use a node ID such as #1")?,
        )
        .reference(),
        Asset => asset_reference(&AssetId::new(s)?),
    })
}

#[cfg(test)]
mod number_tests {
    use super::*;
    #[test]
    fn float_controls_use_exact_engine_units_and_keep_project_precision() {
        for v in [0.35f32, 1.8, 0.003, 1.25, -0.7] {
            let number = Value::from(f64::from(v));
            let text = number_text(FloorNavigation::KEY, &number);
            assert_eq!(text, v.to_string());
            assert_eq!(text.parse::<f32>().unwrap().to_bits(), v.to_bits());
            assert_eq!(number_text("project.velocity", &number), number.to_string());
        }
        let exact = Value::from(0.3498765432101234f64);
        assert_eq!(number_text(FloorNavigation::KEY, &exact), exact.to_string());
    }
}
