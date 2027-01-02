//! Map the immutable hierarchy of authored nodes to mutable simulation state.
//! Never read render interpolation here. Parents may move during Gameplay.
use super::*;

pub(super) struct Binding {
    pub(super) id: NodeId,
    pub(super) entity: Entity,
    parents: Box<[Entity]>,
    pub(super) settings: Body,
    pub(super) sampled: Sample,
    parts: Box<[parts::Part]>,
    /// The shapes Rapier currently has besides the body's own.
    pub(super) placed: Vec<parts::Placed>,
}
#[derive(Clone, Copy)]
pub(super) struct Sample {
    parent: Transform,
    pub(super) local: Transform,
    pub(super) global: Transform,
    pub(super) geometry: ColliderGeometry,
    pub(super) terrain: Option<u64>,
}
type Touched = Or<(
    Changed<Transform>,
    Changed<SceneBody>,
    Changed<Primitive>,
    Changed<SceneSprite>,
    Changed<SceneModel>,
    Changed<SceneTerrain>,
)>;
/// Bodies that anything but the solver touched since its last step. Bodies
/// that sleep and are not among them need no work at all.
#[derive(Default)]
pub(super) struct Changes {
    query: Option<QueryState<Entity, (With<SceneBody>, Touched)>>,
    touched: bevy::platform::collections::HashSet<Entity>,
    all: bool,
}
impl Changes {
    pub(super) fn collect(&mut self, w: &mut World) {
        let query = self.query.get_or_insert_with(|| w.query_filtered());
        self.touched.clear();
        self.touched.extend(query.iter(w));
        // What a removed component meant for a body is not worth tracking.
        self.all = w.removed::<Primitive>().next().is_some()
            || w.removed::<SceneSprite>().next().is_some()
            || w.removed::<SceneModel>().next().is_some()
            || w.removed::<SceneBody>().next().is_some()
            || w.removed::<Transform>().next().is_some();
    }
    pub(super) fn has(&self, entity: Entity) -> bool {
        self.all || self.touched.contains(&entity)
    }
}
impl Binding {
    /// Whether only its own components decide where it is and how it looks.
    pub(super) fn alone(&self) -> bool {
        self.parents.is_empty() && self.parts.is_empty()
    }
    pub(super) fn new(player: &ScenePlayer, i: usize) -> SceneResult<Self> {
        let entity = player.poses[i].entity;
        let id = player.frame[i].id;
        let settings = player
            .world()
            .get::<SceneBody>(entity)
            .expect("registered body")
            .settings;
        let mut parents = Vec::new();
        let mut cursor = player.poses[i].parent;
        while let Some(p) = cursor {
            parents.push(player.poses[p].entity);
            cursor = player.poses[p].parent;
        }
        parents.reverse();
        let sampled = Sample::read(player.world(), entity, &parents, &settings)
            .map_err(|reason| SceneError::Component(id, reason))?;
        let mut binding = Self {
            id,
            entity,
            settings,
            parents: parents.into_boxed_slice(),
            sampled,
            parts: parts::find(player, i),
            placed: Vec::new(),
        };
        binding
            .refresh_parts(player.world(), sampled.global.scale)
            .map_err(|reason| SceneError::Component(id, reason))?;
        Ok(binding)
    }

    #[cfg(feature = "physics3d")]
    pub(super) fn placed(
        &self,
        w: &World,
        scale: Vec3,
    ) -> Result<impl Iterator<Item = (NodeId, parts::Placed)>, String> {
        let mut placed = Vec::with_capacity(self.parts.len());
        for part in &self.parts {
            if let Some(shape) = part.place(w, &self.settings, scale)? {
                placed.push((part.id, shape));
            }
        }
        Ok(placed.into_iter())
    }
    /// Returns whether a child shape moved, changed or disappeared.
    pub(super) fn refresh_parts(&mut self, w: &World, scale: Vec3) -> Result<bool, String> {
        if self.parts.is_empty() {
            return Ok(false);
        }
        let mut changed = false;
        let mut count = 0;
        for part in &self.parts {
            let Some(shape) = part.place(w, &self.settings, scale)? else {
                continue;
            };
            if self.placed.get(count) != Some(&shape) {
                self.placed.truncate(count);
                self.placed.push(shape);
                changed = true;
            }
            count += 1;
        }
        changed |= self.placed.len() != count;
        self.placed.truncate(count);
        Ok(changed)
    }

    pub(super) fn sample(&self, w: &World) -> Result<Sample, String> {
        Sample::read(w, self.entity, &self.parents, &self.settings)
    }

    pub(super) fn initial_velocity(&self, w: &World) -> SceneResult<Velocity> {
        if self.settings.kind != BodyKind::Dynamic {
            return Ok(Velocity::default());
        }
        let Some(v) = w.get::<Velocity>(self.entity) else {
            return Ok(Velocity::default());
        };
        self.settings
            .check_velocity(v.linear, v.angular)
            .map_err(|e| SceneError::Component(self.id, e))?;
        let velocity = Velocity {
            linear: self.sampled.parent.rotation * (v.linear * self.sampled.parent.scale),
            angular: if self.settings.lock_rotation {
                Vec3::ZERO
            } else {
                self.sampled.global.rotation * v.angular
            },
        };
        if !velocity.linear.length().is_finite() || !velocity.angular.length().is_finite() {
            return Err(SceneError::Component(
                self.id,
                "Reduce the starting body velocity or group scale.".into(),
            ));
        }
        Ok(velocity)
    }

    pub(super) fn invalidate(&self, w: &mut World, reason: String) {
        if let Some(mut state) = w.get_mut::<SceneBody>(self.entity) {
            state.issue = Some(reason);
            state.requested = None;
            state.impulse = Vec3::ZERO;
        }
    }

    pub(super) fn commands(&self, w: &mut World) -> (Option<Velocity>, Vec3) {
        let mut state = w.get_mut::<SceneBody>(self.entity).expect("active body");
        if state.requested.is_none() && state.impulse == Vec3::ZERO {
            return (None, Vec3::ZERO);
        }
        (state.requested.take(), std::mem::take(&mut state.impulse))
    }

    pub(super) fn publish(&self, w: &mut World, velocity: Velocity, sleeping: bool) {
        let mut state = w.get_mut::<SceneBody>(self.entity).expect("active body");
        if state.velocity != velocity
            || state.sleeping != sleeping
            || state.geometry != self.sampled.geometry
            || state.issue.is_some()
        {
            state.velocity = velocity;
            state.sleeping = sleeping;
            state.geometry = self.sampled.geometry;
            state.issue = None;
        }
    }

    pub(super) fn write_pose(&mut self, w: &mut World, global: Transform) -> Result<(), String> {
        let s = &mut self.sampled;
        let inv = s.parent.rotation.inverse();
        let mut local = Transform {
            translation: (inv * (global.translation - s.parent.translation)) / s.parent.scale,
            rotation: (inv * global.rotation).normalize(),
            scale: s.local.scale,
        };
        if self.settings.space == BodySpace::Planar {
            local.translation.z = s.local.translation.z;
        }
        if !local.translation.is_finite() || !local.rotation.is_normalized() {
            return Err("Invalid solver pose. Reduce the body's speed or group scale.".into());
        }
        if local != s.local {
            w.get_mut::<Transform>(self.entity)
                .expect("sampled transform")
                .set_if_neq(local);
            s.local = local;
            // Use the exact same projection as read() so rounding when
            // converting world → local cannot wake a sleeping body.
            s.global = s.parent.mul_transform(local);
        }
        Ok(())
    }
}
impl Sample {
    fn read(
        w: &World,
        entity: Entity,
        parents: &[Entity],
        settings: &Body,
    ) -> Result<Self, String> {
        fn pose(w: &World, e: Entity, b: &Body, ancestor: bool) -> Result<Transform, String> {
            let t = *w
                .get::<Transform>(e)
                .ok_or("Missing transform in body hierarchy.")?;
            if !t.translation.is_finite()
                || !t.rotation.is_normalized()
                || !t.scale.is_finite()
                || t.scale.abs().min_element() < 1e-6
            {
                return Err(
                    "Use finite transforms with non-zero scale in the body hierarchy.".into(),
                );
            }
            b.check_pose(motion::local(t), ancestor)?;
            Ok(t)
        }
        if w.get::<SceneBody>(entity).is_none() {
            return Err("Missing scene body.".into());
        }
        let mut parent = Transform::IDENTITY;
        for &p in parents {
            parent = parent.mul_transform(pose(w, p, settings, true)?);
        }
        let local = pose(w, entity, settings, false)?;
        let global = parent.mul_transform(local);
        let primitive = w.get::<Primitive>(entity).map(|p| p.shape);
        let sprite = w.get::<SceneSprite>(entity).map(|s| &s.0);
        let model = w.get::<SceneModel>(entity).map(|m| &m.model);
        let layer = if settings.space == BodySpace::Planar && settings.kind == BodyKind::Fixed {
            w.get::<SceneTileMap>(entity)
        } else {
            None
        };
        // Automatic, or every triangle, which is the same for a terrain.
        let ground = (settings.space == BodySpace::Spatial
            && matches!(settings.shape, BodyShape::Auto | BodyShape::Mesh))
        .then(|| w.get::<SceneTerrain>(entity))
        .flatten();
        let geometry = if let Some(ground) = ground {
            let (center, size) = ground.bounds();
            ColliderGeometry {
                shape: BodyShape::Mesh,
                center: (settings.offset + center) * global.scale,
                size: size * global.scale.abs(),
            }
        } else if let Some(layer) = layer {
            layer.box_geometry(
                layer.collision_bounds().unwrap_or_default(),
                global.scale,
                settings.offset,
            )
        } else {
            ColliderGeometry::fit_with_model(settings, primitive, sprite, model, global.scale)
        };
        // Empty layers retain a disabled handle. Validate the size of a single
        // terrain cell even if the full map's bounding box is much larger.
        let size = if let Some(layer) = layer {
            (global.scale.abs() * layer.map.cell_size()).with_z(0.)
        } else {
            geometry.size
        };
        if !global.translation.length().is_finite()
            || !global.rotation.is_normalized()
            || !global.scale.is_finite()
            || !geometry.center.length().is_finite()
            || !size.length().is_finite()
            || !geometry.size.length().is_finite()
            || size.x < 1e-6
            || size.y < 1e-6
            || (settings.space == BodySpace::Spatial && size.z < 1e-6)
        {
            return Err("Check the collider dimensions and group scale. Use finite sizes of at least 0.000001 m.".into());
        }
        Ok(Self {
            parent,
            local,
            global,
            geometry,
            terrain: layer.map(|m| m.revision).or(ground.map(|g| g.revision)),
        })
    }
}
