use rnkit_game::scene::{NodeId, RenderNode, Shape};
use rnkit_game::{prelude::*, render::CameraPose};
use std::f32::consts::PI;
const FOV_Y: f32 = 48f32.to_radians();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Planar,
    Spatial,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rig {
    pub mode: ViewMode,
    pub center: Vec3,
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub scale: f32,
    pub size: Vec2,
    pub screen: crate::ScreenPreview,
}
impl Rig {
    pub fn new(mode: ViewMode) -> Self {
        Self {
            mode,
            center: Vec3::ZERO,
            distance: 8.,
            yaw: 0.67,
            pitch: 0.49,
            scale: 72.,
            size: vec2(800., 600.),
            screen: Default::default(),
        }
    }
    pub fn direction(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        vec3(sy * cp, sp, cy * cp)
    }
    fn reference_camera(&self) -> SceneCamera {
        match self.mode {
            ViewMode::Planar => SceneCamera::Planar {
                center: self.center.truncate(),
                points_per_unit: self.scale,
            },
            ViewMode::Spatial => SceneCamera::Spatial {
                pose: CameraPose {
                    eye: self.center + self.direction() * self.distance,
                    target: self.center,
                },
                fov_y: FOV_Y,
            },
        }
    }
    pub fn frame(&self) -> Option<SceneFrame> {
        self.screen.frame(self.reference_camera(), self.size)
    }
    pub fn camera(&self) -> SceneCamera {
        self.frame()
            .map_or_else(|| self.reference_camera(), SceneFrame::camera)
    }
    pub fn contains(&self, point: Vec2) -> bool {
        self.screen.contains(self.size, point)
    }
    pub fn lens(&self) -> Option<SceneLens> {
        if self.screen.reference().is_some() {
            self.frame().map(SceneFrame::lens)
        } else {
            self.reference_camera().lens(self.size)
        }
    }
    pub fn front(&self) -> Vec3 {
        if self.mode == ViewMode::Planar {
            Vec3::Z
        } else {
            self.direction()
        }
    }
    pub fn zoom(&mut self, factor: f32, at: Vec2) {
        if !factor.is_finite() || factor <= 0. || !self.contains(at) {
            return;
        }
        let anchor = self.center;
        let normal = self.front();
        let before = self.lens().and_then(|l| l.on_plane(at, anchor, normal));
        match self.mode {
            ViewMode::Planar => self.scale = (self.scale * factor).clamp(4., 1600.),
            ViewMode::Spatial => self.distance = (self.distance / factor).clamp(0.25, 2000.),
        }
        if let (Some(a), Some(b)) = (
            before,
            self.lens().and_then(|l| l.on_plane(at, anchor, normal)),
        ) {
            self.center += a - b;
        }
    }
    pub fn orbit(&mut self, delta: Vec2) {
        if self.mode == ViewMode::Spatial {
            self.yaw = (self.yaw - delta.x * 0.009).rem_euclid(2. * PI);
            self.pitch = (self.pitch + delta.y * 0.009).clamp(-1.48, 1.48);
        }
    }
    pub fn pan(&mut self, from: Vec2, to: Vec2) {
        let Some(lens) = self.lens() else {
            return;
        };
        let project = |cursor| lens.on_plane(cursor, self.center, self.front());
        if let (Some(a), Some(b)) = (project(from), project(to)) {
            self.center += a - b;
        }
    }
}

/// Furthest point along a direction after transforming the unit primitive.
/// The transposed linear transform also accounts for shear in nested groups.
fn support(n: &RenderNode, shape: Shape, d: Vec3, planar: bool) -> f32 {
    let m = n.world;
    let v = vec3(
        m.x_axis.truncate().dot(d),
        m.y_axis.truncate().dot(d),
        m.z_axis.truncate().dot(d),
    );
    let diameter = match shape {
        Shape::Disc => v.truncate().length(),
        Shape::Sphere if planar => v.truncate().length(),
        Shape::Rectangle => v.x.abs() + v.y.abs(),
        _ if planar => v.x.abs() + v.y.abs(),
        Shape::Box => v.abs().element_sum(),
        Shape::Sphere => v.length(),
        Shape::Cylinder => v.x.hypot(v.z) + v.y.abs(),
    };
    m.w_axis.truncate().dot(d) + 0.5 * diameter
}
impl Rig {
    /// Fit each of the four screen edges against the actual silhouettes.
    /// For perspective the limiting planes slope inwards towards the eye.
    pub(crate) fn fit(&mut self, items: &[(RenderNode, Shape)], fraction: f32) {
        if items.is_empty() || !self.size.is_finite() || self.size.min_element() < 1. {
            return;
        }
        let flat = self.mode == ViewMode::Planar;
        let reference = self.screen.reference().unwrap_or(self.size);
        let front = self.front();
        let right = Vec3::Y.cross(front).normalize_or_zero();
        let up = front.cross(right);
        let max = |axis: Vec3| {
            items
                .iter()
                .map(|(n, shape)| support(n, *shape, axis, flat))
                .fold(f32::NEG_INFINITY, f32::max)
        };
        let mid = |axis| 0.5 * max(axis) - 0.5 * max(-axis);
        if flat {
            let span = vec2(max(right) + max(-right), max(up) + max(-up)).max(Vec2::splat(0.001));
            let center = vec3(mid(right), mid(up), self.center.z);
            let scale = (reference / span).min_element() * fraction;
            if center.is_finite() && scale.is_finite() {
                self.center = center;
                self.scale = scale.clamp(4., 1600.);
            }
        } else {
            let y_tan = (FOV_Y * 0.5).tan() * fraction;
            let x_tan = y_tan * reference.x / reference.y;
            let pair = |axis: Vec3, tan: f32| {
                let a = max(front + axis / tan);
                let b = max(front - axis / tan);
                ((a - b) * tan * 0.5, a * 0.5 + b * 0.5)
            };
            let (x, horizontal) = pair(right, x_tan);
            let (y, vertical) = pair(up, y_tan);
            let z = mid(front);
            let center = right * x + up * y + front * z;
            let distance = horizontal.max(vertical).max(max(front) + 0.1) - z;
            if center.is_finite() && distance.is_finite() {
                self.center = center;
                self.distance = distance.clamp(0.25, 2000.);
            }
        }
    }
}
impl crate::Editor {
    /// Frame visible geometry in the selection, including group contents.
    pub fn focus(&mut self) {
        let Some(id) = self.selected() else {
            self.frame_all();
            return;
        };
        self.frame_nodes(Some(id));
    }
    /// Frame the entire visible document without changing tool or selection.
    pub fn frame_all(&mut self) {
        self.frame_nodes(None);
    }
    fn frame_nodes(&mut self, root: Option<NodeId>) {
        self.cancel_drag();
        let mut rig = self.rig;
        let mut included = std::collections::BTreeSet::new();
        let mut items = Vec::new();
        // ScenePlayer visits parents before children.
        for node in self.player().nodes() {
            if let Some(id) = root {
                if node.id != id
                    && !self
                        .history()
                        .scene()
                        .node(node.id)
                        .ok()
                        .and_then(|n| n.parent())
                        .is_some_and(|p| included.contains(&p))
                {
                    continue;
                }
                included.insert(node.id);
            }
            if !node.visible {
                continue;
            }
            let geometry = if rig.mode == ViewMode::Planar
                && (self.player().has_sprites() || self.player().has_tilemaps())
            {
                self.player().planar_node(node.id).unwrap_or(*node)
            } else if rig.mode == ViewMode::Spatial && self.player().has_models() {
                self.player().spatial_node(node.id).unwrap_or(*node)
            } else {
                *node
            };
            if let Some(primitive) = geometry.primitive {
                items.push((geometry, primitive.shape));
            }
        }
        if items.is_empty() {
            if let Some(n) = root.and_then(|id| self.player().node(id)) {
                rig.center = n.world.w_axis.truncate();
            }
        } else {
            rig.fit(&items, if root.is_some() { 0.68 } else { 0.82 });
        }
        self.rig = rig;
    }
}
