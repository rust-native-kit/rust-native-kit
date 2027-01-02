// Shared by the two dimensions in solver.rs. A joint is created from the
// starting world poses, so a pivot never moves the two bodies on play.
use crate::scene::{Joint, JointKind};

struct Link {
    entity: Entity,
    handle: Option<r::ImpulseJointHandle>,
    /// What Rapier currently has, to skip untouched joints.
    applied: (bool, f32, f32),
}

fn free_axis(kind: JointKind) -> Option<r::JointAxis> {
    match kind {
        JointKind::Hinge => Some(r::JointAxis::AngX),
        JointKind::Slider => Some(r::JointAxis::LinX),
        _ => None,
    }
}
/// Degrees for a hinge, meters for a slider.
fn native(kind: JointKind, value: f32) -> f32 {
    if kind == JointKind::Hinge {
        value.to_radians()
    } else {
        value
    }
}

impl Solver {
    fn connect(&mut self, player: &mut ScenePlayer, id: NodeId, joint: Joint) -> SceneResult<()> {
        let find = |id: NodeId| {
            self.items
                .iter()
                .chain(&self.fixed)
                .find(|item| item.binding.id == id)
                .map(|item| (item.handle, item.binding.sampled.global))
        };
        let missing = || SceneError::Component(id, "Joint without a body".into());
        let (body, pose2) = find(id).ok_or_else(missing)?;
        let target = joint.target.map(|t| find(t).ok_or_else(missing)).transpose()?;
        let (other, pose1) = target.unwrap_or_else(|| {
            let ground = *self.ground.get_or_insert_with(|| {
                self.physics.insert_body(r::RigidBodyBuilder::fixed())
            });
            (ground, Transform::IDENTITY)
        });
        // Anchors are local units before scale. Rapier bodies have no scale.
        let point2 = joint.anchor * pose2.scale;
        let anchor = pose2.translation + pose2.rotation * point2;
        let frame = pivot(anchor, pose2.rotation * joint.axis.normalize());
        let mut data = r::GenericJoint::new(match joint.kind {
            JointKind::Hinge => r::JointAxesMask::LOCKED_REVOLUTE_AXES,
            JointKind::Slider => r::JointAxesMask::LOCKED_PRISMATIC_AXES,
            JointKind::Ball => BALL,
            JointKind::Fixed => r::JointAxesMask::LOCKED_FIXED_AXES,
            JointKind::Rope | JointKind::Spring => r::JointAxesMask::empty(),
        });
        data.set_contacts_enabled(joint.collide);
        if joint.kind.spans() {
            let point1 = joint.target_anchor * pose1.scale;
            data.coupled_axes = r::JointAxesMask::LIN_AXES;
            data.set_local_anchor1(vector(point1));
            data.set_local_anchor2(vector(point2));
            let start = pose1.translation + pose1.rotation * point1;
            let mut span = anchor - start;
            if SPACE == BodySpace::Planar {
                span.z = 0.;
            }
            let length = if joint.length > 0. {
                joint.length
            } else {
                span.length()
            };
            let axis = r::JointAxis::LinX;
            if joint.kind == JointKind::Rope {
                data.set_limits(axis, [0., length.max(1e-4)]);
            } else {
                data.set_motor_model(axis, r::MotorModel::ForceBased);
                data.set_motor_position(axis, length, joint.stiffness, joint.damping);
            }
        } else {
            data.set_local_frame1(pose(pose1).inverse() * frame);
            data.set_local_frame2(pose(pose2).inverse() * frame);
        }
        if let Some(axis) = free_axis(joint.kind)
            && joint.limited
        {
            data.set_limits(axis, [joint.min, joint.max].map(|v| native(joint.kind, v)));
        }
        let handle = self.physics.insert_impulse_joint(other, body, data);
        let entity = player.instance.entity(id).ok_or(SceneError::Missing(id))?;
        self.links.push(Link {
            entity,
            handle: Some(handle),
            applied: (false, 0., 0.),
        });
        Ok(())
    }

    /// Pass motor commands on before the step.
    fn drive(&mut self, w: &World) {
        for link in &mut self.links {
            let (Some(handle), Some(state)) = (link.handle, w.get::<SceneJoint>(link.entity))
            else {
                continue;
            };
            if state.broken {
                self.physics.remove_impulse_joint(handle);
                link.handle = None;
                continue;
            }
            let s = &state.settings;
            let wanted = (s.motor, s.speed, s.strength);
            if wanted == link.applied {
                continue;
            }
            link.applied = wanted;
            if let Some(axis) = free_axis(s.kind)
                && let Some(joint) = self.physics.impulse_joints.get_mut(handle, true)
            {
                if s.motor {
                    joint
                        .data
                        .set_motor_velocity(axis, native(s.kind, s.speed), MOTOR_GAIN);
                    joint.data.set_motor_max_force(axis, s.strength);
                } else {
                    joint.data.motor_axes = r::JointAxesMask::empty();
                }
            }
        }
    }

    /// Read forces after the step and take torn joints apart.
    fn read_links(&mut self, w: &mut World) {
        let params = &self.physics.integration_parameters;
        // Rapier keeps the impulse of the last solver substep.
        let rate = params.num_solver_iterations as f32 / params.dt;
        for link in &mut self.links {
            let Some(handle) = link.handle else { continue };
            let Some(joint) = self.physics.impulse_joints.get(handle) else {
                continue;
            };
            let data = &joint.data;
            let axis = r::JointAxis::LinX as usize;
            let linear = tension(&joint.impulses);
            // Coupled and free directions report through the limit and motor.
            let along = data.limits[axis].impulse + data.motors[axis].impulse;
            let force = (linear + along * along).sqrt() * rate;
            let bodies = &self.physics.bodies;
            let frame = |body: r::RigidBodyHandle, local: &r::Pose| bodies[body].position() * local;
            let relative = frame(joint.body1(), &data.local_frame1).inverse()
                * frame(joint.body2(), &data.local_frame2);
            let Some(mut state) = w.get_mut::<SceneJoint>(link.entity) else {
                self.physics.remove_impulse_joint(handle);
                link.handle = None;
                continue;
            };
            let position = match state.settings.kind {
                JointKind::Hinge => turn(&relative).to_degrees(),
                JointKind::Slider => relative.translation.x,
                _ => relative.translation.length(),
            };
            let limit = state.settings.break_force;
            let torn = limit > 0. && force > limit;
            if state.force != force || state.position != position || torn {
                state.force = force;
                state.position = position;
                state.broken |= torn;
            }
            if torn {
                self.physics.remove_impulse_joint(handle);
                link.handle = None;
            }
        }
    }
}
