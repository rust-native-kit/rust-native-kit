//! Use one projection for authored content, pointer hit tests and gizmos.
//! Scene coordinates are Y-up. Screen coordinates are in local layout points.
#[cfg(feature = "2d")]
mod light;
mod tiles;
use crate::{
    render::{CameraPose, Lens2d, Lens3d},
    scene::{NodeId, RenderNode, Shape},
};
use bevy::math::{Mat2, Vec2, Vec3, vec2, vec3};
#[cfg(feature = "2d")]
pub use tiles::TileDrawStats;
pub use tiles::TileProjection;

#[derive(Debug, Clone, Copy)]
pub enum SceneCamera {
    Planar { center: Vec2, points_per_unit: f32 },
    Spatial { pose: CameraPose, fov_y: f32 },
}

#[derive(Clone, Copy, Debug)]
pub enum SceneLens {
    Planar(Lens2d),
    Spatial(Lens3d),
}

fn y_up(v: Vec2) -> Vec2 {
    vec2(v.x, -v.y)
}

impl SceneCamera {
    pub fn lens(self, size: Vec2) -> Option<SceneLens> {
        if !size.is_finite() || size.min_element() <= 0. {
            return None;
        }
        match self {
            Self::Planar {
                center,
                points_per_unit: scale,
            } => {
                if !center.is_finite() || !scale.is_finite() || scale <= 0. {
                    return None;
                }
                Some(SceneLens::Planar(Lens2d {
                    size,
                    center: y_up(center),
                    scale,
                }))
            }
            Self::Spatial { pose, fov_y } => pose.perspective(size, fov_y).map(SceneLens::Spatial),
        }
    }
}

impl SceneLens {
    pub fn project(self, world: Vec3) -> Option<Vec2> {
        if !world.is_finite() {
            return None;
        }
        let p = match self {
            Self::Planar(l) => l.screen(y_up(world.truncate())),
            Self::Spatial(l) => l.project(world)?.0,
        };
        p.is_finite().then_some(p)
    }
    /// Cursor intersection with a plane through a fixed grab point. Rays
    /// parallel to the plane and points behind the camera have no hit.
    pub fn on_plane(self, cursor: Vec2, anchor: Vec3, normal: Vec3) -> Option<Vec3> {
        if !cursor.is_finite() || !anchor.is_finite() {
            return None;
        }
        let normal = normal.try_normalize()?;
        let (origin, ray) = match self {
            Self::Planar(l) => (y_up(l.world(cursor)).extend(anchor.z), Vec3::NEG_Z),
            Self::Spatial(l) => l.ray(cursor)?,
        };
        let cos = ray.dot(normal);
        if cos.abs() < 1e-6 {
            return None;
        }
        let distance = (anchor - origin).dot(normal) / cos;
        if distance < 0. && matches!(self, Self::Spatial(_)) {
            return None;
        }
        let point = origin + ray * distance;
        point.is_finite().then_some(point)
    }

    /// Pick the visible footprint of the player, including sprite sheets.
    pub fn pick_scene(self, player: &crate::scene::ScenePlayer, cursor: Vec2) -> Option<NodeId> {
        if let Self::Planar(l) = self
            && (player.has_sprites() || player.has_tilemaps())
        {
            if !cursor.is_finite() {
                return None;
            }
            if let Some(id) = self.pick_tiles(player, cursor, true) {
                return Some(id);
            }
            let p = y_up(l.world(cursor));
            return player
                .nodes()
                .iter()
                .enumerate()
                .rev()
                .filter(|(_, n)| n.visible)
                .find_map(|(i, _)| planar_hit(&player.planar_geometry(i, player.sprite_at(i)), p))
                .or_else(|| self.pick_tiles(player, cursor, false));
        }
        if let Self::Spatial(l) = self
            && player.has_models()
        {
            if !cursor.is_finite() {
                return None;
            }
            let (eye, ray) = l.ray(cursor)?;
            let nodes = player
                .nodes()
                .iter()
                .enumerate()
                .filter(|(_, n)| n.visible)
                .map(|(i, _)| player.spatial_geometry(i));
            return spatial_hit(nodes, eye, ray);
        }
        self.pick(player.nodes(), cursor)
    }

    /// In 2D later draws cover earlier draws. In 3D choose the nearest
    /// surface using unnormalized local rays to preserve world distance.
    pub fn pick(self, nodes: &[RenderNode], cursor: Vec2) -> Option<NodeId> {
        if !cursor.is_finite() {
            return None;
        }
        match self {
            Self::Planar(l) => {
                let p = y_up(l.world(cursor));
                nodes
                    .iter()
                    .rev()
                    .filter(|n| n.visible)
                    .find_map(|n| planar_hit(n, p))
            }
            Self::Spatial(l) => {
                let (eye, ray) = l.ray(cursor)?;
                spatial_hit(nodes.iter().filter(|n| n.visible).copied(), eye, ray)
            }
        }
    }

    /// Append soft particle sprites after the planar scene, before HUD and
    /// editor overlays. Projects can also use ScenePlayer::particles directly.
    #[cfg(feature = "2d")]
    pub fn draw_particles(
        self,
        draw: &mut crate::sprites::Draw2D,
        player: &crate::scene::ScenePlayer,
    ) {
        use bevy::color::Color;
        let Self::Planar(l) = self else {
            return;
        };
        for sample in player.particles() {
            let [r, g, b, a] = sample.color;
            let radius = sample.size * (0.5 * l.scale);
            if radius <= 0. || a <= 0. || !radius.is_finite() {
                continue;
            }
            let center = l.screen(y_up(sample.center.truncate()));
            let span = Vec2::splat(radius);
            if (center + span).cmplt(Vec2::ZERO).any() || (center - span).cmpgt(l.size).any() {
                continue;
            }
            draw.radial(
                center,
                span,
                Color::linear_rgba(r, g, b, a),
                Color::linear_rgba(r, g, b, 0.),
            );
        }
    }

    /// Draw the saved primitives and sprite sheets in scene order. The
    /// image registry can be supplied by the project loader or ImageBank.
    #[cfg(feature = "2d")]
    pub fn draw_scene(self, draw: &mut crate::sprites::Draw2D, player: &crate::scene::ScenePlayer) {
        self.draw_scene_preview(draw, player, None);
    }

    /// Draw unit primitives using the same transform and painter order as
    /// picking. Geometry is appended to the existing Draw2D mesh.
    #[cfg(feature = "2d")]
    pub fn draw_planar(self, draw: &mut crate::sprites::Draw2D, nodes: &[RenderNode]) {
        self.draw_nodes(draw, nodes, None)
    }

    #[cfg(feature = "2d")]
    fn draw_nodes(
        self,
        draw: &mut crate::sprites::Draw2D,
        nodes: &[RenderNode],
        player: Option<&crate::scene::ScenePlayer>,
    ) {
        let Self::Planar(l) = self else {
            return;
        };
        for (i, source) in nodes.iter().enumerate().filter(|(_, n)| n.visible) {
            // The image of a HUD control belongs to the screen.
            if player.is_some_and(|p| p.is_control(i)) {
                continue;
            }
            let sprite = player.and_then(|p| p.sprite_at(i));
            let geometry;
            let node = if let (Some(player), Some(sprite)) = (player, sprite) {
                geometry = player.planar_geometry(i, Some(sprite));
                &geometry
            } else {
                source
            };
            let Some(primitive) = node.primitive else {
                continue;
            };
            let [r, g, b] = primitive.color;
            let color = bevy::color::Color::srgb_u8(r, g, b);
            let at = |x: f32, y: f32| {
                l.screen(y_up(node.world.transform_point3(vec3(x, y, 0.)).truncate()))
            };
            let center = at(0., 0.);
            let u = at(0.5, 0.) - center;
            let v = at(0., 0.5) - center;
            let span = u.abs() + v.abs();
            if (center + span).cmplt(Vec2::ZERO).any() || (center - span).cmpgt(l.size).any() {
                continue;
            }
            if let Some(sprite) = sprite {
                let [r, g, b] = sprite.tint;
                let a = sprite.opacity;
                draw.texture_quad(
                    &sprite.image.id,
                    [
                        center - u + v,
                        center + u + v,
                        center + u - v,
                        center - u - v,
                    ],
                    player
                        .and_then(|p| p.sprite_cell(i))
                        .map_or_else(|| sprite.uv_at(0, 60), |cell| sprite.uv_of(cell)),
                    bevy::color::Color::srgba_u8(r, g, b, a),
                );
            } else if matches!(primitive.shape, Shape::Disc | Shape::Sphere) {
                let points: [Vec2; 48] = std::array::from_fn(|i| {
                    let (s, c) = (std::f32::consts::TAU * i as f32 / 48.).sin_cos();
                    center + u * c + v * s
                });
                draw.polygon(&points, color);
            } else {
                draw.polygon(
                    &[
                        center - u - v,
                        center + u - v,
                        center + u + v,
                        center - u + v,
                    ],
                    color,
                );
            }
        }
    }
}

fn spatial_hit(nodes: impl Iterator<Item = RenderNode>, eye: Vec3, ray: Vec3) -> Option<NodeId> {
    nodes
        .filter_map(|n| {
            let shape = n.primitive?.shape;
            if n.world.determinant() == 0. {
                return None;
            }
            let inv = n.world.inverse();
            let o = inv.transform_point3(eye);
            let d = inv.transform_vector3(ray);
            if !o.is_finite() || !d.is_finite() {
                return None;
            }
            Some((hit(o, d, shape)?, n.id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

fn planar_hit(n: &RenderNode, p: Vec2) -> Option<NodeId> {
    let shape = n.primitive?.shape;
    let m = n.world;
    let axes = Mat2::from_cols(
        m.x_axis.truncate().truncate(),
        m.y_axis.truncate().truncate(),
    );
    let local = axes.try_inverse()? * (p - m.w_axis.truncate().truncate());
    in_footprint(local, shape).then_some(n.id)
}

fn in_footprint(point: Vec2, shape: Shape) -> bool {
    point.is_finite()
        && if matches!(shape, Shape::Disc | Shape::Sphere) {
            point.length_squared() <= 0.25
        } else {
            point.abs().max_element() <= 0.5
        }
}

fn hit(o: Vec3, d: Vec3, shape: Shape) -> Option<f32> {
    match shape {
        Shape::Rectangle | Shape::Disc => {
            if d.z == 0. {
                return None;
            }
            let t = -o.z / d.z;
            (t >= 0. && in_footprint((o + d * t).truncate(), shape)).then_some(t)
        }
        Shape::Box => {
            let (mut start, mut end) = (f32::NEG_INFINITY, f32::INFINITY);
            for axis in 0..3 {
                if d[axis] == 0. {
                    if o[axis].abs() > 0.5 {
                        return None;
                    }
                    continue;
                }
                let a = (-0.5 - o[axis]) / d[axis];
                let b = (0.5 - o[axis]) / d[axis];
                start = start.max(a.min(b));
                end = end.min(a.max(b));
            }
            let t = if start >= 0. { start } else { end };
            (start <= end && t >= 0. && t.is_finite()).then_some(t)
        }
        Shape::Cylinder | Shape::Sphere => {
            let axial = shape == Shape::Cylinder;
            let radial = if axial { vec3(1., 0., 1.) } else { Vec3::ONE };
            let a = (radial * d).length_squared();
            let b = (radial * d).dot(o);
            let c = (radial * o).length_squared() - 0.25;
            let discriminant = b * b - a * c;
            let mut best = f32::INFINITY;
            if a > 0. && discriminant >= 0. {
                let delta = discriminant.sqrt();
                for t in [(-b - delta) / a, (-b + delta) / a] {
                    if t >= 0. && (!axial || (o.y + d.y * t).abs() <= 0.5) {
                        best = best.min(t);
                    }
                }
            }
            if axial && d.y != 0. {
                for y in [-0.5, 0.5] {
                    let t = (y - o.y) / d.y;
                    if t >= 0. && ((o + d * t) * radial).length_squared() <= 0.25 {
                        best = best.min(t);
                    }
                }
            }
            best.is_finite().then_some(best)
        }
    }
}
