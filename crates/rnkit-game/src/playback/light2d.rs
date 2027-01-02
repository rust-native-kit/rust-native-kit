//! 2D lights in the simulation world and what casts their shadows.
use super::*;
use crate::scene::{Ambient2D, BodyShape, BodySpace, ColliderGeometry, Light2D};

/// Change `light` from a fixed-tick system or [`ScenePlayer::set_light_2d`].
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SceneLight2D {
    pub light: Light2D,
}
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SceneAmbient2D {
    pub settings: Ambient2D,
}

#[derive(Default)]
pub(super) struct Lights2D {
    pub lights: Vec<usize>,
    pub ambient: Option<usize>,
    /// Solid 2D bodies. Empty in a scene without 2D lights.
    pub casters: Vec<usize>,
}

/// What stops light, in world meters.
pub(crate) struct Caster {
    pub layers: u16,
    /// Closed and counterclockwise, or loose pieces of a tilemap with the
    /// solid side on their left.
    pub edges: Vec<[Vec2; 2]>,
    pub center: Vec2,
    pub radius: f32,
    /// Node and offset of a tilemap. Anything else is convex.
    tiles: Option<(usize, Vec2)>,
}
impl Caster {
    /// A lamp inside a solid object shines out of it.
    pub fn contains(&self, player: &ScenePlayer, p: Vec2) -> bool {
        let Some((i, offset)) = self.tiles else {
            return self
                .edges
                .iter()
                .all(|[a, b]| (*b - *a).perp_dot(p - *a) > 0.);
        };
        let Some(layer) = player.world().get::<SceneTileMap>(player.poses[i].entity) else {
            return false;
        };
        let local = player.frame[i]
            .world
            .inverse()
            .transform_point3(p.extend(0.));
        let cell = ((local.truncate() - offset) / layer.map.cell_size()).floor();
        cell.is_finite() && layer.map.is_solid([cell.x as i32, cell.y as i32])
    }
}

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Light2D, _, _>(Light2D::KEY, Light2D::validate, |light, e, _| {
            e.insert(SceneLight2D { light: *light });
        })
        .expect("reserved 2D light component");
    registry
        .register_with::<Ambient2D, _, _>(Ambient2D::KEY, Ambient2D::validate, |v, e, _| {
            e.insert(SceneAmbient2D { settings: *v });
        })
        .expect("reserved 2D ambient component");
}

impl ScenePlayer {
    /// Whether the scene uses 2D light at all.
    pub fn has_lights_2d(&self) -> bool {
        self.lights_2d.ambient.is_some() || !self.lights_2d.lights.is_empty()
    }
    /// Visible 2D lights with their interpolated world matrix.
    pub fn lights_2d(&self) -> impl Iterator<Item = (NodeId, Light2D, Mat4)> + '_ {
        self.lights_2d.lights.iter().filter_map(|&i| {
            let node = &self.frame[i];
            let light = self
                .world()
                .get::<SceneLight2D>(self.poses[i].entity)?
                .light;
            node.visible.then_some((node.id, light, node.world))
        })
    }
    pub fn light_2d(&self, id: NodeId) -> Option<Light2D> {
        let entity = self.instance.entity(id)?;
        Some(self.world().get::<SceneLight2D>(entity)?.light)
    }
    /// Replace the settings of an authored light. The saved scene is unchanged.
    pub fn set_light_2d(&mut self, id: NodeId, light: Light2D) -> SceneResult<()> {
        use crate::scene::SceneError;
        light.validate().map_err(|e| SceneError::Component(id, e))?;
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        self.sim
            .world_mut()
            .get_mut::<SceneLight2D>(entity)
            .ok_or_else(|| SceneError::Component(id, "Add a 2D light to this object first".into()))?
            .light = light;
        Ok(())
    }
    /// Brightness away from the lights. None if the scene uses no 2D light.
    pub fn ambient_2d(&self) -> Option<Ambient2D> {
        if !self.has_lights_2d() {
            return None;
        }
        let authored = self.lights_2d.ambient.and_then(|i| {
            let entity = self.poses[i].entity;
            Some(self.world().get::<SceneAmbient2D>(entity)?.settings)
        });
        Some(authored.unwrap_or_default())
    }
    /// Turn day into night while playing.
    pub fn set_ambient_2d(&mut self, settings: Ambient2D) -> SceneResult<()> {
        use crate::scene::SceneError;
        let i = self.lights_2d.ambient.ok_or_else(|| {
            SceneError::Lookup("Add a 2D ambient object to the scene first".into())
        })?;
        settings
            .validate()
            .map_err(|e| SceneError::Component(self.frame[i].id, e))?;
        let entity = self.poses[i].entity;
        if let Some(mut current) = self.sim.world_mut().get_mut::<SceneAmbient2D>(entity) {
            current.settings = settings;
        }
        Ok(())
    }

    /// Outlines near a rectangle in world meters, as they are displayed now.
    pub(crate) fn casters_2d(&self, min: Vec2, max: Vec2) -> Vec<Caster> {
        let mut out = Vec::new();
        for &i in &self.lights_2d.casters {
            let entity = self.poses[i].entity;
            let Some(body) = self.world().get::<SceneBody>(entity) else {
                continue;
            };
            let layers = body.settings().layers;
            if let Some(layer) = self.world().get::<SceneTileMap>(entity) {
                let (world, size) = (self.frame[i].world, layer.map.cell_size());
                let offset = body.settings().offset.truncate();
                let grid = |cell: [i32; 2]| {
                    let p = Vec2::from_array(cell.map(|v| v as f32)) * size + offset;
                    world.transform_point3(p.extend(0.)).truncate()
                };
                let edges: Vec<_> = layer
                    .outline()
                    .iter()
                    .map(|e| [grid(e.a), grid(e.b)])
                    .filter(|[a, b]| a.min(*b).cmple(max).all() && a.max(*b).cmpge(min).all())
                    .collect();
                if !edges.is_empty() {
                    out.push(Caster {
                        layers,
                        edges,
                        center: Vec2::ZERO,
                        radius: f32::INFINITY,
                        tiles: Some((i, offset)),
                    });
                }
                continue;
            }
            for id in self.collider_nodes(self.frame[i].id) {
                let Some(points) = self.outline_2d(id) else {
                    continue;
                };
                let (lo, hi) = points
                    .iter()
                    .fold((points[0], points[0]), |(a, b), p| (a.min(*p), b.max(*p)));
                if lo.cmpgt(max).any() || hi.cmplt(min).any() {
                    continue;
                }
                let center = (lo + hi) * 0.5;
                out.push(Caster {
                    layers,
                    radius: (hi - lo).length() * 0.5,
                    center,
                    edges: (0..points.len())
                        .map(|i| [points[i], points[(i + 1) % points.len()]])
                        .collect(),
                    tiles: None,
                });
            }
        }
        out
    }
    /// Counterclockwise and convex, or None for a shape without an area.
    fn outline_2d(&self, id: NodeId) -> Option<Vec<Vec2>> {
        let node = &self.frame[*self.index.get(&id)?];
        let settings = self.collider_settings(id)?;
        let axes = [node.world.x_axis, node.world.y_axis].map(|v| v.truncate());
        let scale = vec3(axes[0].length(), axes[1].length(), 1.);
        let geometry = ColliderGeometry::fit_with_model(
            &settings,
            node.primitive.map(|p| p.shape),
            self.sprite(id),
            self.model(id),
            scale,
        );
        let (x, y) = (axes[0].truncate() / scale.x, axes[1].truncate() / scale.y);
        let origin = node.world.w_axis.truncate().truncate();
        let half = geometry.size.truncate() * 0.5;
        let arc = |center: Vec2, r: f32, from: f32, turn: f32, n: usize| {
            (0..n).map(move |i| center + Vec2::from_angle(from + turn * i as f32 / n as f32) * r)
        };
        use std::f32::consts::{PI, TAU};
        let mut points: Vec<Vec2> = match geometry.shape {
            BodyShape::Ball => arc(Vec2::ZERO, half.x, 0., TAU, 24).collect(),
            BodyShape::Capsule => {
                let up = Vec2::Y * (half.y - half.x).max(0.);
                arc(up, half.x, 0., PI + PI / 12., 13)
                    .chain(arc(-up, half.x, PI, PI + PI / 12., 13))
                    .collect()
            }
            BodyShape::Hull if let Some(mesh) = self.collision_mesh(id) => {
                let points = mesh
                    .points
                    .iter()
                    .map(|p| node.world.transform_point3(*p).truncate());
                return convex(points.collect());
            }
            _ => vec![-half, vec2(half.x, -half.y), half, vec2(-half.x, half.y)],
        };
        for p in &mut points {
            let v = *p + geometry.center.truncate();
            *p = origin + x * v.x + y * v.y;
        }
        // A mirrored object turns the other way around.
        if x.perp_dot(y) < 0. {
            points.reverse();
        }
        points.iter().all(|p| p.is_finite()).then_some(points)
    }
}

fn convex(mut points: Vec<Vec2>) -> Option<Vec<Vec2>> {
    points.retain(|p| p.is_finite());
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    points.dedup();
    let half = |points: &mut dyn Iterator<Item = Vec2>| {
        let mut out: Vec<Vec2> = Vec::new();
        for p in points {
            while out.len() > 1 {
                let [a, b] = [out[out.len() - 2], out[out.len() - 1]];
                if (b - a).perp_dot(p - b) > 0. {
                    break;
                }
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        out
    };
    let mut hull = half(&mut points.iter().copied());
    hull.extend(half(&mut points.iter().rev().copied()));
    (hull.len() > 2).then_some(hull)
}

impl Lights2D {
    pub fn read(&mut self, world: &World, entity: Entity, i: usize) {
        if world.get::<SceneLight2D>(entity).is_some() {
            self.lights.push(i);
        }
        if world.get::<SceneAmbient2D>(entity).is_some() {
            self.ambient = Some(i);
        }
        if world.get::<SceneCharacter>(entity).is_none()
            && world
                .get::<SceneBody>(entity)
                .is_some_and(|b| b.settings().space == BodySpace::Planar && !b.settings().sensor)
        {
            self.casters.push(i);
        }
    }
    pub fn finish(mut self) -> Self {
        if self.lights.is_empty() {
            self.casters = Vec::new();
        }
        self
    }
}
