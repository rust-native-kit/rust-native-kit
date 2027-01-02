//! Keyboard-driven transforms. A session owns the unmodified local transform.
//! Every mouse or numeric change is evaluated from that pose, never from the
//! last rounded preview. Confirmation records a single document operation.
use super::*;
use rnkit_game::bevy::math::Mat4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}
impl Axis {
    pub fn unit(self) -> Vec3 {
        match self {
            Self::X => Vec3::X,
            Self::Y => Vec3::Y,
            Self::Z => Vec3::Z,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum TransformInput {
    Axis(Axis, bool),
    Character(char),
    Backspace,
    Cursor(Vec2),
    Modifiers { precise: bool, invert_snap: bool },
    Confirm,
    Cancel,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TransformStatus {
    pub tool: Tool,
    pub axis: Option<Axis>,
    pub plane: bool,
    pub local: bool,
    pub precise: bool,
    pub snapping: bool,
    pub value: String,
    pub pointer: Vec2,
    pub pivot: Vec2,
}
impl TransformStatus {
    pub fn description(&self) -> String {
        let op = match self.tool {
            Tool::Move => "Move",
            Tool::Rotate => "Rotate",
            Tool::Scale => "Scale",
            _ => "",
        };
        let basis = if self.local { "local" } else { "global" };
        let axis = self
            .axis
            .map(|a| {
                format!(
                    "  •  {basis} {a:?}{}",
                    if self.plane { " excluded" } else { "" }
                )
            })
            .unwrap_or_default();
        let snap = if self.snapping { "  •  Snap" } else { "" };
        let fine = if self.precise { "  •  Fine" } else { "" };
        format!("{op}{axis}    {}{snap}{fine}", self.value)
    }
}
pub(super) struct Session {
    id: NodeId,
    origin: LocalTransform,
    preview: LocalTransform,
    inverse: Mat4,
    world: Vec3,
    parent_rotation: Quat,
    camera: Rig,
    start: Vec2,
    text: String,
    status: TransformStatus,
}
impl Session {
    fn valid_value(&self) -> Result<Option<f32>> {
        if self.text.is_empty() {
            return Ok(None);
        }
        let scalar: f32 = self
            .text
            .parse()
            .context("Finish entering a number or press Esc")?;
        ensure!(scalar.is_finite(), "Enter a finite value");
        if self.status.tool == Tool::Scale {
            ensure!(scalar.abs() >= 1e-6, "Scale must be nonzero");
        }
        Ok(Some(scalar))
    }
    fn basis(&self) -> Quat {
        if self.status.local {
            self.parent_rotation * self.origin.rotation
        } else {
            Quat::IDENTITY
        }
    }
    fn compute(&self) -> Result<(LocalTransform, String)> {
        let mut local = self.origin;
        let status = &self.status;
        let explicit = self.valid_value()?;
        let fraction = if status.precise { 0.1 } else { 1. };
        let lens = self.camera.lens().context("No viewport")?;
        let axis = status.axis.map(Axis::unit);
        let constraint = axis.map(|a| self.basis() * a);
        let delta = (status.pointer - self.start) * fraction;
        let project = |v| lens.project(self.world + v).map(|p| p - status.pivot);
        let quantize = |v: f32, step: f32| {
            if status.snapping && explicit.is_none() {
                let step = step * fraction;
                (v / step).round() * step
            } else {
                v
            }
        };
        let value = match status.tool {
            Tool::Move => {
                let mut shift = if let Some(direction) = constraint.filter(|_| !status.plane) {
                    let length = if let Some(v) = explicit {
                        v
                    } else {
                        let u = project(direction * 0.1).unwrap_or_default() * 10.;
                        if u.length_squared() < 0.01 {
                            -delta.y * 0.01
                        } else {
                            delta.dot(u) / u.length_squared()
                        }
                    };
                    direction * quantize(length, 0.25)
                } else {
                    let normal = constraint.unwrap_or(self.camera.front());
                    let intersect = |p| lens.on_plane(p, self.world, normal);
                    let mut motion = match (intersect(self.start), intersect(self.start + delta)) {
                        (Some(a), Some(b)) => b - a,
                        _ => Vec3::ZERO,
                    };
                    let basis = self.basis();
                    let mut v = basis.inverse() * motion;
                    if let Some(ax) = axis {
                        v *= Vec3::ONE - ax;
                    }
                    v = v.map(|n| quantize(n, 0.25));
                    motion = basis * v;
                    if let Some(length) = explicit {
                        let fallback = if axis == Some(Vec3::X) {
                            Vec3::Y
                        } else {
                            Vec3::X
                        };
                        motion = motion.try_normalize().unwrap_or(basis * fallback) * length;
                    }
                    motion
                };
                ensure!(shift.is_finite(), "The move is outside the view");
                if shift.length_squared() < 1e-14 {
                    shift = Vec3::ZERO;
                }
                local.translation += self.inverse.transform_vector3(shift);
                format!("Δ  {:.3}   {:.3}   {:.3}", shift.x, shift.y, shift.z)
            }
            Tool::Rotate => {
                let a = self.start - status.pivot;
                let b = status.pointer - status.pivot;
                let normal = constraint.unwrap_or(self.camera.front());
                let facing = if normal.dot(self.camera.front()) < 0. {
                    -1.
                } else {
                    1.
                };
                let angle = if a.length_squared() > 16. && b.length_squared() > 1. {
                    -a.perp_dot(b).atan2(a.dot(b)) * fraction * facing
                } else {
                    (delta.x - delta.y) * 0.012
                };
                let degrees = quantize(explicit.unwrap_or(angle.to_degrees()), 15.);
                let axis = self.parent_rotation.inverse() * normal;
                if degrees != 0. {
                    local.rotation =
                        (Quat::from_axis_angle(axis.normalize(), degrees.to_radians())
                            * local.rotation)
                            .normalize();
                }
                format!("{degrees:.2}°")
            }
            Tool::Scale => {
                let a = (self.start - status.pivot).length();
                let b = (status.pointer - status.pivot).length();
                let ratio = if a > 4. {
                    1. + (b / a - 1.) * fraction
                } else {
                    1. + (delta.x - delta.y) * 0.009
                };
                let k = explicit.unwrap_or_else(|| quantize(ratio, 0.1).max(0.001));
                let mut mask = axis.unwrap_or(Vec3::ONE);
                if status.plane {
                    mask = Vec3::ONE - mask;
                }
                local.scale *= Vec3::ONE + mask * (k - 1.);
                format!("× {k:.3}")
            }
            _ => bail!("Choose a transform tool"),
        };
        Ok((
            local,
            if self.text.is_empty() {
                value
            } else {
                self.text.clone()
            },
        ))
    }
}
impl Editor {
    pub fn transform_status(&self) -> Option<&TransformStatus> {
        self.transform.as_ref().map(|s| &s.status)
    }
    pub fn begin_transform(&mut self, tool: Tool, pointer: Vec2) -> Result<()> {
        self.require_edit()?;
        ensure!(
            matches!(tool, Tool::Move | Tool::Rotate | Tool::Scale),
            "Invalid transform tool"
        );
        ensure!(pointer.is_finite(), "Invalid pointer");
        self.cancel_drag();
        let id = self.id()?;
        let node = self.history.scene().node(id)?;
        let world = self
            .editing
            .node(id)
            .filter(|n| n.visible)
            .context("Select a visible object")?
            .world
            .w_axis
            .truncate();
        let matrix = node
            .parent()
            .and_then(|p| self.editing.node(p))
            .map_or(Mat4::IDENTITY, |n| n.world);
        let inverse = matrix.inverse();
        ensure!(inverse.is_finite(), "Singular parent transform");
        let pivot = self
            .rig
            .lens()
            .and_then(|l| l.project(world))
            .context("Frame the selection first")?;
        let mut parent_rotation = Quat::IDENTITY;
        let mut parent = node.parent();
        while let Some(id) = parent {
            let p = self.history.scene().node(id)?;
            parent_rotation = p.local.rotation * parent_rotation;
            parent = p.parent();
        }
        let status = TransformStatus {
            tool,
            axis: None,
            plane: false,
            local: false,
            precise: false,
            snapping: self.snap,
            value: "".into(),
            pointer,
            pivot,
        };
        self.transform = Some(Session {
            id,
            origin: node.local,
            preview: node.local,
            inverse,
            world,
            parent_rotation: parent_rotation.normalize(),
            camera: self.rig,
            start: pointer,
            text: String::new(),
            status,
        });
        // The modal transform owns the very next pointer motion. Do not
        // leave the brush or its keyboard hints active for one more frame.
        self.finish_painting();
        Ok(())
    }
    pub fn duplicate_and_move(&mut self, pointer: Vec2) -> Result<()> {
        ensure!(pointer.is_finite(), "Invalid pointer");
        let source = self.id()?;
        ensure!(
            self.editing.node(source).is_some_and(|n| n.visible),
            "Select a visible object"
        );
        self.edit("Duplicate", |e| {
            let id = crate::character::duplicate(e, source)?;
            e.node(id)?.name.push_str(" copy");
            e.select(Some(id));
            Ok(())
        })?;
        self.begin_transform(Tool::Move, pointer)
    }
    pub(super) fn cancel_transform(&mut self) {
        if let Some(s) = self.transform.take() {
            let _ = self.editing.set_local(s.id, s.origin);
        }
    }
    pub fn transform_input(&mut self, event: TransformInput) -> Result<()> {
        use TransformInput::*;
        let Some(s) = self.transform.as_mut() else {
            return Ok(());
        };
        match event {
            Cancel => {
                self.cancel_transform();
                return Ok(());
            }
            Confirm => {
                let (next, _) = s.compute()?;
                let (id, origin) = (s.id, s.origin);
                self.cancel_transform();
                if next != origin {
                    self.transform(id, next)?;
                }
                return Ok(());
            }
            Axis(axis, plane) => {
                let plane = plane && s.status.tool != Tool::Rotate;
                if s.status.axis == Some(axis) && s.status.plane == plane {
                    if s.status.local {
                        s.status.axis = None;
                        s.status.local = false;
                        s.status.plane = false;
                    } else {
                        s.status.local = true;
                    }
                } else {
                    s.status.axis = Some(axis);
                    s.status.plane = plane;
                    s.status.local = false;
                }
            }
            Character(c) => {
                if c == '-' {
                    if s.text.starts_with('-') {
                        s.text.remove(0);
                    } else {
                        s.text.insert(0, '-');
                    }
                } else if s.text.len() < 16
                    && (c.is_ascii_digit() || (c == '.' && !s.text.contains('.')))
                {
                    s.text.push(c);
                }
            }
            Backspace => {
                s.text.pop();
            }
            Cursor(p) if p.is_finite() => s.status.pointer = p,
            Cursor(_) => return Ok(()),
            Modifiers {
                precise,
                invert_snap,
            } => {
                s.status.precise = precise;
                s.status.snapping = self.snap ^ invert_snap;
            }
        }
        if s.valid_value().is_err() {
            s.status.value = format!("{} …", s.text);
            return Ok(());
        }
        let (next, value) = s.compute()?;
        if next != s.preview {
            self.editing.set_local(s.id, next)?;
            s.preview = next;
        }
        s.status.value = value;
        Ok(())
    }
}
