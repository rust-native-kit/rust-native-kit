use super::*;
use rnkit_game::{
    bevy::math::Mat4,
    input::{Contact, PointerEvent},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Move,
    Rotate,
    Scale,
    Rect,
    Transform,
    Orbit,
    Pan,
}
#[derive(Clone, Copy)]
struct Grab {
    id: NodeId,
    local: LocalTransform,
    position: Vec3,
    parent_inverse: Mat4,
    axis: Option<Vec3>,
    plane: Option<Vec3>,
    ring: Option<RotationRing>,
    rect: Option<RectHandle>,
    operation: Tool,
}
#[derive(Clone, Copy)]
pub(super) struct Drag {
    pointer: u64,
    tool: Tool,
    start: Vec2,
    camera: Rig,
    grab: Option<Grab>,
}

impl Editor {
    pub fn manipulating(&self) -> bool {
        self.painting_stroke()
            || self.shaping_stroke()
            || self.drag.is_some()
            || self.hud_drag.is_some()
            || self.transform_status().is_some()
    }

    pub fn cancel_drag(&mut self) {
        self.cancel_stroke();
        self.cancel_shaping();
        self.cancel_transform();
        self.cancel_hud_drag();
        if let Some(d) = self.drag.take() {
            if let Some(grab) = d.grab {
                let _ = self.editing.set_local(grab.id, grab.local);
            } else {
                self.rig = d.camera;
            }
        }
    }
    /// Shared screen-space handles for the view and its pointer tests.
    pub fn gizmo(&self) -> impl Iterator<Item = (Vec3, Vec2, Vec2)> + '_ {
        let origin = self
            .selected()
            .and_then(|id| self.player().node(id))
            .filter(|n| n.visible)
            .map(|n| n.world.w_axis.truncate());
        let lens = self.rig.lens();
        let area = self.rig.edit_bounds();
        [Vec3::X, Vec3::Y, Vec3::Z]
            .into_iter()
            .filter_map(move |axis| {
                if self.state != Playback::Editing
                    || !matches!(self.tool, Tool::Move | Tool::Scale | Tool::Transform)
                {
                    return None;
                }
                if self.rig.mode == ViewMode::Planar && axis == Vec3::Z {
                    return None;
                }
                let origin = origin?;
                let l = lens?;
                let center = l.project(origin)?;
                let basis = if self.tool == Tool::Scale {
                    self.player()
                        .node(self.selected()?)?
                        .world
                        .transform_vector3(axis)
                        .try_normalize()?
                } else {
                    axis
                };
                if self.rig.front().dot(basis).abs() > 0.9999 {
                    return None;
                }
                let direction = (l.project(origin + basis * 0.1)? - center).try_normalize()?;
                let tip = Rig::axis_tip(area, center, direction, self.tool == Tool::Transform)?;
                Some((axis, center, tip))
            })
    }
    fn grab(&mut self, point: Vec2) -> Result<Option<Grab>> {
        if self.selected_hud_rect().is_some() {
            return Ok(None);
        }
        let Some(lens) = self.rig.lens() else {
            return Ok(None);
        };
        let rect = self.rect_handles().and_then(|r| {
            r.into_iter()
                .filter(|r| r.point.distance(point) < 9.)
                .min_by(|a, b| {
                    a.point
                        .distance_squared(point)
                        .total_cmp(&b.point.distance_squared(point))
                })
        });
        let ring = self
            .rings()
            .map(|r| (r, r.distance(point)))
            .filter(|(_, d)| *d < 8.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|v| v.0);
        let plane = self.planes().find(|p| p.contains(point)).map(|p| p.normal);
        let shaft = self.gizmo().find_map(|(axis, a, b)| {
            let delta = b - a;
            let u = (point - a).dot(delta) / delta.length_squared();
            ((0.18..=1.12).contains(&u)
                && point.distance_squared(a) > 100.
                && (point - a - u * delta).length_squared() < 64.)
                .then_some(axis)
        });
        let scale = if self.tool == Tool::Transform {
            self.gizmo().find_map(|(axis, a, b)| {
                (point.distance_squared(a.lerp(b, 0.56)) < 64.).then_some(axis)
            })
        } else {
            None
        };
        let ring = ring.filter(|_| scale.is_none() && shaft.is_none() && plane.is_none());
        let axis = scale.or_else(|| ring.map(|r| r.axis)).or(shaft);
        let operation = match self.tool {
            Tool::Transform if scale.is_some() => Tool::Scale,
            Tool::Transform if ring.is_some() => Tool::Rotate,
            Tool::Transform => Tool::Move,
            Tool::Rect if rect.is_none() => Tool::Move,
            t => t,
        };
        let center = self
            .selected()
            .and_then(|id| self.editing.node(id))
            .filter(|n| n.visible)
            .and_then(|n| lens.project(n.world.w_axis.truncate()))
            .is_some_and(|p| p.distance_squared(point) <= 81.);
        let selected = if axis.is_some() || plane.is_some() || rect.is_some() || center {
            self.selected()
        } else {
            self.pick_waypoint(lens, point)
                .or_else(|| self.pick_light(lens, point))
                .or_else(|| lens.pick_scene(&self.editing, point))
        };
        if selected.is_none()
            && let Some(ground) = self.pick_terrain(lens, point)
        {
            // A click selects the ground, but dragging it turns the view. A
            // slip of the hand must not move the whole level.
            self.select(Some(ground))?;
            return Ok(None);
        }
        self.select(selected)?;
        let Some(id) = selected else {
            return Ok(None);
        };
        let n = self.history.scene().node(id)?;
        // Ground routes should stay on the ground during a free drag.
        // Individual axis and plane handles always keep explicit control.
        let plane = plane.or_else(|| {
            (self.rig.mode == ViewMode::Spatial
                && operation == Tool::Move
                && n.components.contains_key(Waypoint::KEY)
                && self.rig.front().y.abs() > 0.05)
                .then_some(Vec3::Y)
        });
        let position = self
            .editing
            .node(id)
            .context("Missing play node")?
            .world
            .w_axis
            .truncate();
        let parent_inverse = n
            .parent()
            .and_then(|p| self.editing.node(p))
            .map_or(Mat4::IDENTITY, |p| p.world.inverse());
        ensure!(
            parent_inverse.is_finite(),
            "Cannot move a child of a singular parent"
        );
        Ok(Some(Grab {
            id,
            local: n.local,
            position,
            parent_inverse,
            axis,
            plane,
            ring,
            rect,
            operation,
        }))
    }
    fn pose(&self, drag: Drag, grab: Grab, cursor: Vec2) -> Option<LocalTransform> {
        let mut local = grab.local;
        let l = drag.camera.lens()?;
        let delta = cursor - drag.start;
        if !delta.is_finite() {
            return None;
        }
        match drag.tool {
            Tool::Rect => {
                let handle = grab.rect?;
                if handle.rotation {
                    let center = l.project(grab.position)?;
                    let from = drag.start - center;
                    let to = cursor - center;
                    let mut angle = -from.perp_dot(to).atan2(from.dot(to));
                    if self.snap {
                        angle = (angle.to_degrees() / 15.).round().to_radians() * 15.;
                    }
                    if angle != 0. {
                        local.rotation =
                            (local.rotation * Quat::from_rotation_z(angle)).normalize();
                    }
                } else {
                    let inv = local.matrix().inverse() * grab.parent_inverse;
                    let normal = inv.transpose().transform_vector3(Vec3::Z).try_normalize()?;
                    let in_plane = |point| l.on_plane(point, grab.position, normal);
                    let shift = inv.transform_vector3(in_plane(cursor)? - in_plane(drag.start)?);
                    let corner = handle.corner.extend(0.);
                    let mut size = local.scale * shift * corner;
                    if self.snap {
                        size = (size * 4.).round() * 0.25;
                    }
                    // Clamp before shifting the center so the opposite corner
                    // cannot jump across the pivot at zero or mirrored scales.
                    let next = (local.scale + size) * local.scale.signum();
                    let next = next.max(Vec3::splat(0.001)) * local.scale.signum();
                    local.translation += local.rotation * ((next - local.scale) * corner * 0.5);
                    local.scale = next;
                }
            }
            Tool::Move => {
                let motion = if let Some(axis) = grab.axis {
                    let center = l.project(grab.position)?;
                    let u = l.project(grab.position + axis)? - center;
                    if u.length_squared() < 1e-7 {
                        return None;
                    }
                    axis * (delta.dot(u) / u.length_squared())
                } else {
                    let f = |p| {
                        l.on_plane(
                            p,
                            grab.position,
                            grab.plane.unwrap_or_else(|| drag.camera.front()),
                        )
                    };
                    f(cursor)? - f(drag.start)?
                };
                let motion = if self.snap {
                    (motion * 4.).round() * 0.25
                } else {
                    motion
                };
                local.translation += grab.parent_inverse.transform_vector3(motion);
            }
            Tool::Scale => {
                let mut change = if let Some(axis) = grab.axis {
                    let basis = if self.tool == Tool::Transform {
                        axis
                    } else {
                        grab.parent_inverse
                            .inverse()
                            .transform_vector3(grab.local.rotation * axis)
                            .try_normalize()?
                    };
                    let u = l.project(grab.position + basis * 0.1)? - l.project(grab.position)?;
                    delta.dot(u.try_normalize()?) / 83.
                } else {
                    (delta.x - delta.y) * 0.009
                };
                if self.snap {
                    change = (change * 10.).round() * 0.1;
                }
                let factor = (1. + change).clamp(0.025, 100.);
                local.scale *= Vec3::ONE + grab.axis.unwrap_or(Vec3::ONE) * (factor - 1.);
            }
            Tool::Rotate => {
                let mut angle = grab.ring.map_or((delta.x - delta.y) * 0.012, |r| {
                    r.radians(drag.start, cursor)
                });
                if self.snap {
                    angle = (angle.to_degrees() / 15.).round().to_radians() * 15.;
                }
                let axis = grab
                    .axis
                    .unwrap_or(if drag.camera.mode == ViewMode::Spatial {
                        Vec3::Y
                    } else {
                        Vec3::Z
                    });
                local.rotation = (local.rotation * Quat::from_axis_angle(axis, angle)).normalize();
            }
            _ => return None,
        }
        Some(local)
    }
    /// The preview world follows motion immediately. A release commits a
    /// single document transaction. Cancellation leaves no history record.
    pub fn pointer(&mut self, event: PointerEvent) -> Result<()> {
        if self.transform.is_some() {
            return Ok(());
        }
        if self.tile_pointer(event)? || self.terrain_pointer(event)? {
            return Ok(());
        }
        if !self.player().ui().is_empty() && self.hud_pointer(event)? {
            return Ok(());
        }
        if self.state == Playback::Playing && self.play_character().is_some() {
            return Ok(());
        }
        let point = event.position;
        if event.phase == Contact::Down {
            if self.drag.is_some() || !self.rig.contains(point) {
                return Ok(());
            }
            if self.state == Playback::Editing
                && let Some(axis) = self.rig.orientation_hit(point)
            {
                self.rig.align(axis);
                return Ok(());
            }
            let mut tool = self.tool;
            let grab = if matches!(
                tool,
                Tool::Move | Tool::Rotate | Tool::Scale | Tool::Rect | Tool::Transform
            ) && self.state == Playback::Editing
            {
                self.grab(point)?
            } else {
                None
            };
            if let Some(target) = grab {
                tool = target.operation;
            }
            if grab.is_none() && tool != Tool::Pan {
                tool = if self.rig.mode == ViewMode::Spatial {
                    Tool::Orbit
                } else {
                    Tool::Pan
                };
            }
            self.drag = Some(Drag {
                pointer: event.id,
                tool,
                start: point,
                camera: self.rig,
                grab,
            });
            return Ok(());
        }
        let Some(drag) = self.drag.filter(|d| d.pointer == event.id) else {
            return Ok(());
        };
        if event.phase == Contact::Cancel || !point.is_finite() {
            self.cancel_drag();
            return Ok(());
        }
        let commit = event.phase == Contact::Up;
        if let Some(grab) = drag.grab {
            let Some(next) = self.pose(drag, grab, point) else {
                self.cancel_drag();
                return Ok(());
            };
            if commit {
                self.cancel_drag();
                if next != grab.local {
                    self.transform(grab.id, next)?;
                }
            } else if let Err(e) = self.editing.set_local(grab.id, next) {
                self.cancel_drag();
                return Err(e.into());
            }
        } else {
            self.rig = drag.camera;
            if drag.tool == Tool::Orbit {
                self.rig.orbit(point - drag.start);
            } else {
                self.rig.pan(drag.start, point);
            }
            if commit {
                self.drag = None;
            }
        }
        Ok(())
    }
}
