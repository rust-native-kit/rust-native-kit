//! Metadata and edits are independent of renderer handles and the asset worker.
use super::*;
use rnkit_game::{
    assets::{ModelInfo, ModelUsage},
    scene::{AnimatorGraph, Collider, CollisionMesh},
};
use std::sync::Arc;

/// Points of a unit primitive, closed so that it can also be a mesh.
fn solid(shape: Shape) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (rings, sides): (&[(f32, f32)], u32) = match shape {
        Shape::Sphere => (
            &[
                (-0.5, 0.),
                (-0.433, 0.25),
                (-0.25, 0.433),
                (0., 0.5),
                (0.25, 0.433),
                (0.433, 0.25),
                (0.5, 0.),
            ],
            16,
        ),
        Shape::Cylinder | Shape::Disc => (&[(-0.5, 0.), (-0.5, 0.5), (0.5, 0.5), (0.5, 0.)], 24),
        Shape::Box | Shape::Rectangle => (
            &[
                (-0.5, 0.),
                (-0.5, std::f32::consts::FRAC_1_SQRT_2),
                (0.5, std::f32::consts::FRAC_1_SQRT_2),
                (0.5, 0.),
            ],
            4,
        ),
    };
    // A disc faces Z instead of standing on Y.
    let turned = shape == Shape::Disc;
    let mut points = Vec::new();
    let mut triangles = Vec::new();
    for &(y, r) in rings {
        for i in 0..sides {
            let a = (i as f32 + 0.5) / sides as f32 * std::f32::consts::TAU;
            let p = vec3(a.cos() * r, y, a.sin() * r);
            points.push(if turned { vec3(p.x, p.z, p.y) } else { p });
        }
    }
    for ring in 0..rings.len() as u32 - 1 {
        for i in 0..sides {
            let j = (i + 1) % sides;
            let [a, b] = [ring * sides + i, ring * sides + j];
            let [c, d] = [a + sides, b + sides];
            for t in [[a, c, b], [b, c, d]] {
                let flat = |i: u32, k: u32| points[i as usize] == points[k as usize];
                if !flat(t[0], t[1]) && !flat(t[1], t[2]) && !flat(t[0], t[2]) {
                    triangles.push(if turned { [t[0], t[2], t[1]] } else { t });
                }
            }
        }
    }
    (points, triangles)
}

impl Inspector {
    pub fn model_info(&self) -> Option<&ModelInfo> {
        self.model_info.as_deref()
    }

    /// Refresh bounds in the same transaction as the scene selection. Missing
    /// models may still be moved, removed or replaced while a load is failing.
    pub(super) fn bind_model_changes(&self, draft: &Self, edit: &mut Edit) -> SceneResult<()> {
        let key = Model3D::KEY;
        if !draft.component_attached(key)
            || ["scene", "clip", "playback"]
                .iter()
                .all(|field| self.field_value(key, field) == draft.field_value(key, field))
        {
            return Ok(());
        }
        let node = edit.node(self.id)?;
        let Some(mut model) = node.read::<Model3D>(key)? else {
            return Ok(());
        };
        let info = self.model_info().ok_or_else(|| SceneError::Component(self.id, format!(
            "Waiting for {}. Check the GLB in Project and refresh before changing animations.", model.asset.id
        )))?;
        model
            .bind(info)
            .map_err(|e| SceneError::Component(self.id, e))?;
        if let Some(mut graph) = node.read::<AnimatorGraph>(AnimatorGraph::KEY)? {
            graph
                .bind(&model, info)
                .map_err(|e| SceneError::Component(self.id, e))?;
            node.set(AnimatorGraph::KEY, graph)?;
        }
        // The generic inspector retains fields not exposed by this version.
        if let Some(value) = node.components.get_mut(key) {
            value["bounds"] = serde_json::to_value(model.bounds)?;
        }
        Ok(())
    }
}

impl Editor {
    /// Collision points for a body or collider that was just set to a hull or
    /// mesh, or whose model scene changed. `None` leaves the data alone.
    pub(super) fn bake_collision(
        &self,
        original: &Inspector,
        draft: &Inspector,
    ) -> Result<Option<CollisionMesh>> {
        let kind = |p: &Inspector| {
            [Body::KEY, Collider::KEY]
                .iter()
                .find_map(|key| p.field_value(key, "shape")?.as_str().map(str::to_owned))
                .filter(|shape| matches!(shape.as_str(), "hull" | "mesh"))
        };
        let Some(shape) = kind(draft) else {
            return Ok(None);
        };
        let scene = |p: &Inspector| p.field_value(Model3D::KEY, "scene").cloned();
        if kind(original).as_ref() == Some(&shape) && scene(original) == scene(draft) {
            return Ok(None);
        }
        let node = self.history.scene().node(draft.id)?;
        let (points, triangles) = if let Some(model) = node.read::<Model3D>(Model3D::KEY)? {
            let id = model.asset.id;
            let index = draft
                .field_value(Model3D::KEY, "scene")
                .and_then(|v| v.as_u64())
                .map_or(model.scene, |v| v as u16);
            let files = rnkit_game::assets::model_paths(
                &self.project.root,
                &self.project.assets,
                [id.clone()],
            )?;
            let bytes =
                rnkit_game::save::read_bounded(&files[&id], rnkit_game::assets::MAX_GLB_BYTES)?;
            let (points, triangles) = rnkit_game::assets::glb_surface(&bytes, index)?;
            (
                points.into_iter().map(Vec3::from_array).collect(),
                triangles,
            )
        } else if let Some(primitive) = draft.primitive {
            solid(primitive.shape)
        } else {
            bail!("Assign a GLB model or a shape first. The collider follows its surface.");
        };
        let mesh = if shape == "mesh" {
            CollisionMesh::surface(points, triangles)
        } else {
            CollisionMesh::hull(&points)
        };
        mesh.map(Some).map_err(anyhow::Error::msg)
    }

    /// Provide metadata for files already loaded by Play after opening a
    /// saved scene. No disk I/O or GPU handles enter a property snapshot.
    pub fn sync_model_info(&mut self, mut info: impl FnMut(&AssetId) -> Option<Arc<ModelInfo>>) {
        let mut files = std::collections::BTreeMap::new();
        for (_, model) in self.editing.models() {
            let id = &model.asset.id;
            if !files.contains_key(id)
                && let Some(data) = info(id)
            {
                files.insert(id.clone(), data);
            }
            if files.len() >= ModelUsage::MAX_FILES {
                break;
            }
        }
        self.model_files = files;
    }

    /// Place a GLB in meters at the viewport center or change the source of
    /// the selected node. One undo restores the previous scene and selection.
    pub fn place_model(
        &mut self,
        asset: AssetId,
        info: Arc<ModelInfo>,
        target: Option<NodeId>,
    ) -> Result<NodeId> {
        let mut model = Model3D::from_info(asset.clone(), &info).map_err(anyhow::Error::msg)?;
        let id = if let Some(id) = target {
            ensure!(
                self.selected() == Some(id),
                "Select the intended object and assign the model again."
            );
            let node = self.history.scene().node(id)?;
            ensure!(
                !node.components.contains_key(rnkit_game::ui::Widget::KEY)
                    && !node.components.contains_key(Waypoint::KEY),
                "Choose a world object. HUD controls and waypoints use separate positioning."
            );
            if let Some(old) = node.read::<Model3D>(Model3D::KEY)? {
                // Preserve settings independently. A new scene may have no
                // animation targets even in an otherwise animated file.
                if info
                    .scenes
                    .get(old.scene as usize)
                    .is_some_and(|s| s.bounds.is_some())
                {
                    model.scene = old.scene;
                }
                let clip = info
                    .clips
                    .get(old.clip as usize)
                    .filter(|c| c.scenes.contains(&model.scene))
                    .map(|_| old.clip)
                    .or_else(|| info.first_clip(model.scene));
                model.clip = clip.unwrap_or_default();
                model.playback = if clip.is_some() {
                    old.playback
                } else {
                    ModelPlayback::Still
                };
                model.speed = old.speed;
                model.start = old.start;
                model.bind(&info).map_err(anyhow::Error::msg)?;
            }
            // The lengths and names of the clips belong to the new file.
            let mut graph = node.read::<AnimatorGraph>(AnimatorGraph::KEY)?;
            if let Some(graph) = &mut graph {
                graph.bind(&model, &info).map_err(|e| {
                    anyhow::anyhow!("{e} Remove or change that animation state first.")
                })?;
            }
            self.edit("Assign model", move |edit| {
                let node = edit.node(id)?;
                node.set(Model3D::KEY, model)?;
                if let Some(graph) = graph {
                    node.set(AnimatorGraph::KEY, graph)?;
                }
                Ok(id)
            })?
        } else {
            let name = asset
                .as_str()
                .strip_prefix("model.")
                .unwrap_or(asset.as_str())
                .replace(['-', '_'], " ");
            let title = self.new_asset_name(if name.trim().is_empty() {
                "Model"
            } else {
                name.trim()
            });
            let center = model.bounds.context("Missing model bounds")?.center;
            let origin = self.rig.center - Vec3::from_array(center);
            self.edit("Place model", move |edit| {
                let id = edit.insert(title, None)?;
                let node = edit.node(id)?;
                node.local.translation = origin;
                node.set(Model3D::KEY, model)?;
                edit.select(Some(id));
                Ok(id)
            })?
        };
        self.model_files
            .retain(|k, _| self.editing.models().any(|(_, m)| &m.asset.id == k));
        self.model_files.insert(asset, info);
        self.rig.mode = ViewMode::Spatial;
        if target.is_none() {
            self.focus();
        }
        Ok(id)
    }
}
