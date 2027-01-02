//! Screen-space geometry belongs to the input model. Drawing and picking
//! consume these same points across display scales and camera distances.
use super::*;

#[derive(Clone, Copy, Debug)]
pub struct PlaneHandle {
    pub normal: Vec3,
    pub corners: [Vec2; 4],
}
impl PlaneHandle {
    pub fn contains(self, p: Vec2) -> bool {
        let [o, a, _, b] = self.corners;
        let (u, v) = (a - o, b - o);
        let det = u.perp_dot(v);
        if det.abs() < 1e-4 {
            return false;
        }
        let x = (p - o).perp_dot(v) / det;
        let y = u.perp_dot(p - o) / det;
        (0.0..=1.).contains(&x) && (0.0..=1.).contains(&y)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RotationRing {
    pub axis: Vec3,
    pub center: Vec2,
    u: Vec2,
    v: Vec2,
    du: f32,
    dv: f32,
}
impl RotationRing {
    pub const STEPS: usize = 96;
    pub fn position(&self, angle: f32) -> (Vec2, f32) {
        let (s, c) = angle.sin_cos();
        (
            self.center + self.u * c + self.v * s,
            self.du * c + self.dv * s,
        )
    }
    pub fn points(&self) -> impl Iterator<Item = (Vec2, f32)> + '_ {
        (0..=Self::STEPS)
            .map(|i| self.position(std::f32::consts::TAU * i as f32 / Self::STEPS as f32))
    }
    pub fn distance(&self, point: Vec2) -> f32 {
        self.points()
            .map(|(p, _)| p.distance_squared(point))
            .fold(f32::INFINITY, f32::min)
            .sqrt()
    }
    pub fn radians(&self, start: Vec2, cursor: Vec2) -> f32 {
        let det = self.u.perp_dot(self.v);
        if det.abs() > 200. {
            let local = |p: Vec2| {
                vec2(
                    (p - self.center).perp_dot(self.v),
                    self.u.perp_dot(p - self.center),
                ) / det
            };
            let a = local(start);
            let b = local(cursor);
            if a.length_squared() > 1e-6 && b.length_squared() > 1e-6 {
                return a.perp_dot(b).atan2(a.dot(b));
            }
        }
        // An edge-on ring appears as a segment. Use the tangent of its
        // forward arc, which stays well-defined when its inverse is singular.
        let tangent = self.u * self.dv - self.v * self.du;
        (cursor - start).dot(tangent.normalize_or_zero()) / 70.
    }
}

impl Rig {
    pub(crate) fn edit_bounds(&self) -> Rect {
        self.screen.bounds(self.size)
    }
    /// Shorten a shaft along its existing projected direction, leaving room
    /// for the arrow or scale box. Never reverse an axis near an edge.
    pub(crate) fn axis_tip(
        area: Rect,
        center: Vec2,
        direction: Vec2,
        combined: bool,
    ) -> Option<Vec2> {
        if !center.cmpge(area.min).all() || !center.cmplt(area.max).all() {
            return None;
        }
        let mut length = 83.0_f32;
        for axis in 0..2 {
            let component = direction[axis];
            if component.abs() < 1e-6 {
                continue;
            }
            let edge = if component > 0. {
                area.max[axis] - 8.
            } else {
                area.min[axis] + 8.
            };
            length = length.min((edge - center[axis]) / component);
        }
        // The transform tool also has a scale grip at 56% of the shaft.
        let minimum = if combined { 46. } else { 24. };
        (length >= minimum).then_some(center + direction * length)
    }
    pub fn axes(self) -> (Vec3, Vec3, Vec3) {
        let z = self.front();
        let x = Vec3::Y.cross(z).try_normalize().unwrap_or(Vec3::X);
        (x, z.cross(x), z)
    }
    pub fn align(&mut self, direction: Vec3) {
        let Some(dir) = direction.try_normalize() else {
            return;
        };
        self.mode = ViewMode::Spatial;
        self.yaw = if dir.y.abs() > 0.9999 {
            0.
        } else {
            dir.x.atan2(dir.z)
        };
        let max = std::f32::consts::FRAC_PI_2 - 0.001;
        self.pitch = dir.y.asin().clamp(-max, max);
    }
    pub fn orientation_center(self) -> Vec2 {
        let area = self.frame().map_or(
            Rect {
                min: Vec2::ZERO,
                max: self.size,
            },
            |f| f.safe_area(),
        );
        vec2(area.max.x - 59., area.min.y + 59.)
    }
    pub fn shows_orientation(self) -> bool {
        self.mode == ViewMode::Spatial
            && self
                .frame()
                .is_none_or(|f| f.safe_area().size().min_element() >= 196.)
    }
    /// Back to front, so the last marker drawn wins on overlapping endpoints.
    pub fn orientation(self) -> [(Vec3, Vec2, f32); 6] {
        let (right, up, front) = self.axes();
        let mut markers = [
            Vec3::NEG_X,
            Vec3::NEG_Y,
            Vec3::NEG_Z,
            Vec3::X,
            Vec3::Y,
            Vec3::Z,
        ]
        .map(|axis| {
            let at = self.orientation_center() + vec2(axis.dot(right), -axis.dot(up)) * 36.;
            (axis, at, axis.dot(front))
        });
        markers.sort_by(|a, b| a.2.total_cmp(&b.2));
        markers
    }
    pub fn orientation_hit(self, p: Vec2) -> Option<Vec3> {
        if !self.shows_orientation() {
            return None;
        }
        self.orientation()
            .into_iter()
            .rev()
            .find_map(|(axis, at, _)| (at.distance_squared(p) < 12. * 12.).then_some(axis))
    }
}
impl Editor {
    pub fn planes(&self) -> impl Iterator<Item = PlaneHandle> + '_ {
        let area = self.rig.edit_bounds();
        let mut axes = [None; 3];
        if matches!(self.tool, Tool::Move | Tool::Transform) && self.rig.mode == ViewMode::Spatial {
            for (axis, a, b) in self.gizmo() {
                let i = if axis == Vec3::X {
                    0
                } else if axis == Vec3::Y {
                    1
                } else {
                    2
                };
                axes[i] = Some((a, (b - a).normalize_or_zero()));
            }
        }
        [Vec3::X, Vec3::Y, Vec3::Z]
            .into_iter()
            .enumerate()
            .filter_map(move |(i, normal)| {
                let (o, u) = axes[(i + 1) % 3]?;
                let (_, v) = axes[(i + 2) % 3]?;
                if u.perp_dot(v).abs() < 0.35 {
                    return None;
                }
                let corner = o + (u + v) * 17.;
                let plane = PlaneHandle {
                    normal,
                    corners: [
                        corner,
                        corner + u * 13.,
                        corner + (u + v) * 13.,
                        corner + v * 13.,
                    ],
                };
                plane
                    .corners
                    .iter()
                    .all(|p| p.cmpge(area.min).all() && p.cmplt(area.max).all())
                    .then_some(plane)
            })
    }
    pub fn rings(&self) -> impl Iterator<Item = RotationRing> + '_ {
        let node = self
            .selected()
            .and_then(|id| self.player().node(id))
            .filter(|n| n.visible);
        let (right, up, front) = self.rig.axes();
        let lens = self.rig.lens();
        [Vec3::X, Vec3::Y, Vec3::Z]
            .into_iter()
            .enumerate()
            .filter_map(move |(index, axis)| {
                if self.state != Playback::Editing
                    || !matches!(self.tool, Tool::Rotate | Tool::Transform)
                {
                    return None;
                }
                let planar = self.rig.mode == ViewMode::Planar;
                if planar && axis != Vec3::Z {
                    return None;
                }
                let n = node?;
                let center = lens?.project(n.world.w_axis.truncate())?;
                let basis = |i: usize| {
                    let v = [Vec3::X, Vec3::Y, Vec3::Z][i % 3];
                    if planar {
                        Some(v)
                    } else {
                        n.world.transform_vector3(v).try_normalize()
                    }
                };
                let u = basis(index + 1)?;
                let v = basis(index + 2)?;
                let v = (v - u * u.dot(v)).try_normalize()?;
                let radius = if self.tool == Tool::Transform {
                    101.
                } else {
                    72.
                };
                let project = |axis: Vec3| vec2(axis.dot(right), -axis.dot(up)) * radius;
                Some(RotationRing {
                    axis,
                    center,
                    u: project(u),
                    v: project(v),
                    du: u.dot(front),
                    dv: v.dot(front),
                })
            })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RectHandle {
    /// Coordinates in the unit XY face. Zero holds the corresponding length.
    pub corner: Vec2,
    pub point: Vec2,
    pub rotation: bool,
}
impl Editor {
    /// Perimeter in winding order, with mid-edge handles and a rotation stem.
    pub fn rect_handles(&self) -> Option<[RectHandle; 9]> {
        if self.state != Playback::Editing || self.tool != Tool::Rect {
            return None;
        }
        let n = self.player().node(self.selected()?).filter(|n| n.visible)?;
        let lens = self.rig.lens()?;
        let center = lens.project(n.world.w_axis.truncate())?;
        let mut out = [RectHandle {
            point: Vec2::ZERO,
            corner: Vec2::ZERO,
            rotation: false,
        }; 9];
        for (i, (x, y)) in [
            (-1., 1.),
            (0., 1.),
            (1., 1.),
            (1., 0.),
            (1., -1.),
            (0., -1.),
            (-1., -1.),
            (-1., 0.),
        ]
        .into_iter()
        .enumerate()
        {
            let corner = vec2(x, y);
            let point = lens.project(n.world.transform_point3((corner * 0.5).extend(0.)))?;
            out[i] = RectHandle {
                corner,
                point,
                rotation: false,
            };
        }
        let top = out[1].point;
        out[8] = RectHandle {
            point: top + (top - center).try_normalize()? * 25.,
            corner: Vec2::ZERO,
            rotation: true,
        };
        Some(out)
    }
}
