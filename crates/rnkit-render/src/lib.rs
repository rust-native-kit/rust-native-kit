//! Rendering policy and coordinate transforms that work in tools and servers.
use bevy::math::{Rect, Vec2, Vec3, vec3};
mod quality;
pub use quality::*;

fn weight(dt: f32, half_life: f32) -> f32 {
    if dt <= 0. || !dt.is_finite() {
        0.
    } else if half_life <= 0. {
        1.
    } else {
        1. - (-dt / half_life).exp2()
    }
}
/// Orthographic composition in layout points. The screen origin is at the
/// top left. Use the same projection for gestures and drawing.
#[derive(Clone, Copy, Debug)]
pub struct Lens2d {
    pub size: Vec2,
    pub center: Vec2,
    pub scale: f32,
}
impl Lens2d {
    pub fn new(size: Vec2, center: Vec2, scale: f32) -> Option<Self> {
        if !size.is_finite()
            || !center.is_finite()
            || size.min_element() <= 0.
            || !scale.is_finite()
            || scale <= 0.
        {
            return None;
        }
        Some(Self {
            size,
            center,
            scale,
        })
    }
    pub fn screen(&self, p: Vec2) -> Vec2 {
        self.size * 0.5 + (p - self.center) * self.scale
    }
    pub fn world(&self, p: Vec2) -> Vec2 {
        self.center + (p - self.size * 0.5) / self.scale
    }
    pub fn visible(&self) -> Rect {
        Rect::from_center_size(self.center, self.size / self.scale)
    }
    pub fn overlaps(&self, rect: Rect) -> bool {
        let v = self.visible();
        v.min.cmplt(rect.max).all() && rect.min.cmplt(v.max).all()
    }
    /// Camera motion is multiplied per axis around a stable world anchor.
    pub fn parallax(mut self, anchor: Vec2, factor: Vec2) -> Self {
        self.center = anchor + (self.center - anchor) * factor;
        self
    }
    pub fn bounded(mut self, bounds: Rect) -> Self {
        let span = ((bounds.size() - self.size / self.scale) * 0.5).max(Vec2::ZERO);
        self.center = self
            .center
            .clamp(bounds.center() - span, bounds.center() + span);
        self
    }
    /// Zoom while preserving the world point under the pointer.
    pub fn zoom_at(&mut self, p: Vec2, factor: f32) {
        let scale = self.scale * factor;
        if scale > 0. && scale.is_finite() && p.is_finite() {
            let target = self.world(p);
            self.scale = scale;
            self.center += target - self.world(p);
        }
    }
}
/// Smooth follow with a dead zone, velocity prediction and impact shake.
/// A half-life of zero snaps to the target. Give one rig to each player.
#[derive(Clone, Debug)]
pub struct Follow2d {
    pub center: Vec2,
    pub dead_zone: Vec2,
    pub offset: Vec2,
    pub lead: Vec2,
    pub half_life: f32,
    pub limits: Option<Rect>,
    shake: Vec2,
    clock: f32,
}
impl Follow2d {
    pub fn new(center: Vec2) -> Self {
        Self {
            center,
            dead_zone: Vec2::ZERO,
            offset: Vec2::ZERO,
            lead: Vec2::ZERO,
            half_life: 0.10,
            limits: None,
            shake: Vec2::ZERO,
            clock: 0.,
        }
    }
    pub fn kick(&mut self, amount: Vec2) {
        if amount.is_finite() {
            self.shake = self.shake.max(amount.abs());
            self.clock = 0.;
        }
    }
    pub fn follow(&mut self, target: Vec2, velocity: Vec2, dt: f32) {
        if !target.is_finite() || !velocity.is_finite() || !dt.is_finite() || dt <= 0. {
            return;
        }
        let delta = target + self.offset + self.lead * velocity - self.center;
        let half = self.dead_zone.abs() * 0.5;
        self.center += (delta - delta.clamp(-half, half)) * weight(dt, self.half_life);
        self.shake *= (-dt / 0.068).exp2();
        self.clock = (self.clock + dt).min(5.);
    }
    pub fn lens(&self, size: Vec2, scale: f32) -> Option<Lens2d> {
        let shift = self.shake * Vec2::new((self.clock * 131.).cos(), (self.clock * 97.).sin());
        let l = Lens2d::new(size, self.center + shift, scale)?;
        Some(self.limits.map_or(l, |bounds| l.bounded(bounds)))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CameraPose {
    pub eye: Vec3,
    pub target: Vec3,
}
impl CameraPose {
    /// Interpolate the actual camera, including any collision correction.
    pub fn between(self, next: Self, alpha: f32) -> Self {
        let t = alpha.clamp(0., 1.);
        Self {
            eye: self.eye.lerp(next.eye, t),
            target: self.target.lerp(next.target, t),
        }
    }
    /// Compose a vertical perspective lens, in radians, in the same logical
    /// point space as the HUD. A vertical camera needs an explicit up axis.
    pub fn perspective(self, size: Vec2, fov_y: f32) -> Option<Lens3d> {
        self.perspective_up(size, fov_y, Vec3::Y)
    }
    pub fn perspective_up(self, size: Vec2, fov_y: f32, up_hint: Vec3) -> Option<Lens3d> {
        if !size.is_finite()
            || size.min_element() <= 0.
            || !(0. < fov_y && fov_y < std::f32::consts::PI)
        {
            return None;
        }
        let forward = (self.target - self.eye).try_normalize()?;
        let right = forward.cross(up_hint).try_normalize()?;
        let up = right.cross(forward);
        let focal = 0.5 * size.y / (0.5 * fov_y).tan();
        (focal.is_finite() && focal > 0.).then_some(Lens3d {
            eye: self.eye,
            forward,
            right,
            up,
            focal,
            center: size * 0.5,
        })
    }
}
/// Project markers and unproject pointers on a perspective view. A positive
/// depth is measured along the camera axis. Points beyond the edges retain
/// their projected coordinates so UI can clamp them to an inset rectangle.
#[derive(Clone, Copy, Debug)]
pub struct Lens3d {
    eye: Vec3,
    forward: Vec3,
    right: Vec3,
    up: Vec3,
    focal: f32,
    center: Vec2,
}
impl Lens3d {
    pub fn project(&self, world: Vec3) -> Option<(Vec2, f32)> {
        let d = world - self.eye;
        let depth = d.dot(self.forward);
        if depth <= 0. || !depth.is_finite() {
            return None;
        }
        let screen =
            self.center + Vec2::new(d.dot(self.right), -d.dot(self.up)) * (self.focal / depth);
        screen.is_finite().then_some((screen, depth))
    }
    /// Returns the origin and a unit direction. Multiply by a maximum distance
    /// to pass a displacement to physics queries.
    pub fn ray(&self, point: Vec2) -> Option<(Vec3, Vec3)> {
        let p = (point - self.center) / self.focal;
        Some((
            self.eye,
            (self.forward + self.right * p.x - self.up * p.y).try_normalize()?,
        ))
    }
}
/// Right-handed Y-up orbit camera. A sphere sweep prevents clipping the
/// near plane. Retract immediately, ease back out when space becomes clear.
#[derive(Clone, Debug)]
pub struct OrbitCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub radius: f32,
    pub half_life: f32,
    pub offset: Vec3,
    focus: Option<Vec3>,
    boom: f32,
}
impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            yaw: 0.,
            pitch: 0.32,
            distance: 5.,
            radius: 0.2,
            half_life: 0.065,
            offset: Vec3::Y * 1.4,
            focus: None,
            boom: 0.,
        }
    }
}
impl OrbitCamera {
    pub fn turn(&mut self, radians: Vec2) {
        if radians.is_finite() {
            self.yaw = (self.yaw + radians.x).rem_euclid(std::f32::consts::TAU);
            self.pitch = (self.pitch + radians.y).clamp(-1.45, 1.45);
        }
    }
    /// Convert screen input (+Y down) to a ground plane movement vector.
    pub fn movement(&self, input: Vec2) -> Vec3 {
        let (sin, cos) = self.yaw.sin_cos();
        vec3(
            input.x * cos + input.y * sin,
            0.,
            input.y * cos - input.x * sin,
        )
        .clamp_length_max(1.)
    }
    pub fn reset(&mut self) {
        self.focus = None;
        self.boom = 0.;
    }
    /// The callback receives the sweep origin, full displacement and radius.
    /// Return the first blocking fraction (0..1), or None for a clear view.
    pub fn follow(
        &mut self,
        position: Vec3,
        dt: f32,
        sweep: impl FnOnce(Vec3, Vec3, f32) -> Option<f32>,
    ) -> CameraPose {
        let target = position + self.offset;
        let w = weight(dt, self.half_life);
        let focus = self.focus.map_or(target, |last| last.lerp(target, w));
        let (sin, cos) = self.pitch.clamp(-1.55, 1.55).sin_cos();
        let back = vec3(self.yaw.sin() * cos, sin, self.yaw.cos() * cos);
        let d = self.distance.max(0.01);
        let limit = sweep(focus, back * d, self.radius.max(0.))
            .unwrap_or(1.)
            .clamp(0., 1.)
            * d;
        self.boom = if self.focus.is_none() || self.boom > limit {
            limit
        } else {
            self.boom + (limit - self.boom) * w
        };
        self.focus = Some(focus);
        CameraPose {
            eye: focus + back * self.boom,
            target: if self.boom > 0.001 {
                focus
            } else {
                focus - back
            },
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn world_markers_and_picking_round_trip() {
        let pose = CameraPose {
            eye: vec3(2., 4., 11.),
            target: Vec3::ZERO,
        };
        for size in [Vec2::new(320., 810.), Vec2::new(1280., 720.)] {
            let lens = pose.perspective(size, 1.1).unwrap();
            assert!((lens.project(Vec3::ZERO).unwrap().0 - size * 0.5).length() < 0.001);
            assert!(lens.project(pose.eye * 2.).is_none());
            for point in [Vec2::ZERO, size * 0.5, size * 0.84, size] {
                let (origin, dir) = lens.ray(point).unwrap();
                assert!((lens.project(origin + dir * 10.).unwrap().0 - point).length() < 0.001);
            }
        }
        assert!(pose.perspective(Vec2::ONE, f32::NAN).is_none());
    }
    #[test]
    fn projection_zoom_and_clamp() {
        let mut l = Lens2d::new(Vec2::splat(240.), Vec2::splat(-180.), 2.).unwrap();
        let p = Vec2::new(15., 80.);
        let at = l.world(p);
        l.zoom_at(p, 3.);
        assert!(l.screen(at).distance(p) < 0.0001);
        let l = l.bounded(Rect::from_center_size(Vec2::ZERO, Vec2::new(100., 20.)));
        assert_eq!(l.center, Vec2::new(-30., 0.));
    }
    #[test]
    fn damping_is_time_based_and_cameras_retract_in_one_frame() {
        let mut f = Follow2d::new(Vec2::ZERO);
        f.follow(Vec2::X, Vec2::ZERO, 0.1);
        assert!((f.center.x - 0.5).abs() < 1e-5);
        let mut cam = OrbitCamera::default();
        cam.follow(Vec3::ZERO, 0.016, |_, _, _| None);
        let v = cam.follow(Vec3::ZERO, 0.016, |_, _, _| Some(0.2));
        assert!((v.eye.distance(v.target) - 1.).abs() < 1e-5);
        let v = cam.follow(Vec3::ZERO, 0.016, |_, _, _| None);
        assert!((1.0..2.0).contains(&v.eye.distance(v.target)));
    }
}
