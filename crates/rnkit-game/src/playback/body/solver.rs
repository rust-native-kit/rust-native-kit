// Shared Rapier implementation for the planar and spatial modules. Only
// vector, rotation, pose and cuboid conversion depend on the dimension.
use common::Binding;
use std::sync::Mutex;

#[derive(Resource)]
struct Solver {
    physics: r::PhysicsWorld,
    items: Vec<Item>,
    fixed: Vec<Item>,
    revision: u64,
    characters: Option<Box<Controllers>>,
    links: Vec<Link>,
    ground: Option<r::RigidBodyHandle>,
    index: std::collections::HashMap<NodeId, r::ColliderHandle>,
    changes: common::Changes,
}
struct Item {
    binding: Binding,
    handle: r::RigidBodyHandle,
    collider: r::ColliderHandle,
    /// Asleep, published, and nothing else can move it.
    resting: bool,
    nudged: bool,
}

fn shape(g: ColliderGeometry) -> r::SharedShape {
    let half = g.size * 0.5;
    match g.shape {
        BodyShape::Ball => r::SharedShape::ball(half.x),
        BodyShape::Capsule if half.y > half.x => r::SharedShape::capsule_y(half.y - half.x, half.x),
        BodyShape::Capsule => r::SharedShape::ball(half.x),
        BodyShape::Cylinder => cylinder(half),
        // Built from points by `solid`. The box is only a last resort.
        BodyShape::Box | BodyShape::Auto | BodyShape::Hull | BodyShape::Mesh => cuboid(half),
    }
}
/// Any shape of a node, relative to the center of its geometry.
fn solid(w: &World, entity: Entity, g: ColliderGeometry, scale: Vec3) -> r::SharedShape {
    if matches!(g.shape, BodyShape::Hull | BodyShape::Mesh)
        && let Some(SceneCollisionMesh(mesh)) = w.get::<SceneCollisionMesh>(entity)
    {
        let points = mesh
            .points
            .iter()
            .map(|p| vector(*p * scale - g.center))
            .collect();
        // A mirrored scale turns triangles around, and one-sided ones inside out.
        let flip = scale.x * scale.y * scale.z < 0.;
        if let Some(shape) = custom(g.shape, points, &mesh.triangles, flip) {
            return shape;
        }
    }
    if g.shape == BodyShape::Mesh
        && let Some(shape) = w.get::<SceneTerrain>(entity).and_then(|t| ground(&t.ground, g, scale))
    {
        return shape;
    }
    shape(g)
}

// One collider per body, even with several shapes. Contacts, mass, layers and
// sleeping then work exactly as they do for a single shape.
fn assemble(
    w: &World,
    binding: &Binding,
    sample: common::Sample,
) -> (r::SharedShape, bool) {
    let (own, enabled) = bound_shape(w, binding.entity, &binding.settings, sample);
    if binding.placed.is_empty() {
        return (own, enabled);
    }
    let inverse = sample.geometry.center;
    let mut shapes = vec![(pose(Transform::IDENTITY), own)];
    shapes.extend(binding.placed.iter().map(|part| {
        let at = Transform::from_translation(part.center() - inverse).with_rotation(part.rotation);
        (pose(at), solid(w, part.entity, part.geometry, part.scale))
    }));
    (r::SharedShape::compound(shapes), enabled)
}

pub(super) fn install(player: &mut ScenePlayer, indices: &[usize]) -> SceneResult<()> {
    let mut solver = None;
    // Rapier looks for a known pair among all contacts of the collider that
    // was added first. Floors touch the most, so they come last. Otherwise a
    // thousand crates on one floor take a million steps to register.
    let kind = |i: usize| {
        let body = player.world().get::<SceneBody>(player.poses[i].entity);
        body.map(|b| b.settings.kind)
    };
    let (still, moving): (Vec<usize>, Vec<usize>) =
        indices.iter().partition(|&&i| kind(i) == Some(BodyKind::Fixed));
    for i in moving.into_iter().chain(still) {
        let entity = player.poses[i].entity;
        if player
            .world()
            .get::<SceneBody>(entity)
            .expect("registered body")
            .settings
            .space
            != SPACE
        {
            continue;
        }
        let binding = Binding::new(player, i)?;
        let s = binding.settings;
        let velocity = binding.initial_velocity(player.world())?;
        let solver = solver.get_or_insert_with(|| {
            let mut physics = r::PhysicsWorld::new();
            physics.integration_parameters.dt = player.tick_rate().delta();
            Solver {
                physics,
                items: Vec::new(),
                fixed: Vec::new(),
                revision: 0,
                characters: None,
                links: Vec::new(),
                ground: None,
                index: Default::default(),
                changes: Default::default(),
            }
        });
        let mut builder = match s.kind {
            BodyKind::Fixed => r::RigidBodyBuilder::fixed(),
            BodyKind::Dynamic => r::RigidBodyBuilder::dynamic(),
            BodyKind::Kinematic => r::RigidBodyBuilder::kinematic_position_based(),
        };
        if s.lock_rotation {
            builder = builder.lock_rotations();
        }
        let id = u128::from(binding.id.0);
        let body = builder
            .user_data(id)
            .pose(pose(binding.sampled.global))
            .gravity_scale(s.gravity_scale)
            .linear_damping(s.linear_damping)
            .angular_damping(s.angular_damping)
            .ccd_enabled(s.continuous)
            .linvel(vector(velocity.linear))
            .angvel(angular(velocity.angular));
        let g = binding.sampled.geometry;
        let bits = |mask: u16| r::Group::from_bits_retain(u32::from(mask));
        let (geometry, enabled) = assemble(player.world(), &binding, binding.sampled);
        let mut collider = r::ColliderBuilder::new(geometry)
            .enabled(enabled)
            .user_data(id)
            .translation(vector(g.center))
            .sensor(s.sensor)
            .density(s.density)
            .friction(s.friction)
            .restitution(s.bounce)
            .collision_groups(r::InteractionGroups::new(
                bits(s.layers),
                bits(s.mask),
                r::InteractionTestMode::And,
            ))
            .active_events(r::ActiveEvents::COLLISION_EVENTS);
        // A sensor can be a stationary trigger or a scripted mover.
        if s.sensor {
            collider = collider.active_collision_types(r::ActiveCollisionTypes::all());
        }
        let (handle, collider) = solver.physics.insert(body, collider);
        solver.index.insert(binding.id, collider);
        binding.publish(player.sim.world_mut(), velocity, false);
        let item = Item {
            binding,
            handle,
            collider,
            resting: false,
            nudged: false,
        };
        if s.kind == BodyKind::Fixed && player.animated.is_some() && !player.poses[i].moving {
            let mut parent = Some(i);
            while let Some(index) = parent {
                let p = &mut player.poses[index];
                if p.fixed_branch {
                    break;
                }
                p.fixed_branch = true;
                parent = p.parent;
            }
            solver.fixed.push(item);
            for part in parts::find(player, i) {
                let mut index = player.index[&part.id];
                while !player.poses[index].fixed_branch {
                    player.poses[index].fixed_branch = true;
                    match player.poses[index].parent {
                        Some(parent) => index = parent,
                        None => break,
                    }
                }
            }
        } else {
            if let Some(control) = player.world().get::<SceneCharacter>(entity) {
                let data = solver.characters.get_or_insert_with(Default::default);
                data.actors.push(Actor {
                    index: solver.items.len(),
                    settings: *control.settings(),
                    motor: None,
                climber: Default::default(),
                });
            }
            solver.items.push(item);
        }
    }
    if let Some(mut solver) = solver {
        for &i in indices {
            let pose = &player.poses[i];
            let id = player.frame[i].id;
            if player.world().get::<SceneBody>(pose.entity).unwrap().settings.space == SPACE
                && let Some(joint) = player.world().get::<SceneJoint>(pose.entity)
            {
                let settings = joint.settings;
                solver.connect(player, id, settings)?;
            }
        }
        player.sim.configure(|w, s| {
            let mut events = w.resource_mut::<SceneCollisions>();
            match SPACE {
                BodySpace::Planar => events.stats.planar = solver.items.len() + solver.fixed.len(),
                BodySpace::Spatial => {
                    events.stats.spatial = solver.items.len() + solver.fixed.len()
                }
            }
            if let Some(controls) = &solver.characters {
                events.stats.characters += controls.actors.len();
                w.init_resource::<CameraTracks>();
                let local = controls
                    .actors
                    .iter()
                    .find(|a| a.settings.control == crate::scene::CharacterControl::Local)
                    .map(|a| solver.items[a.index].binding.id);
                w.resource_mut::<CameraTracks>().local[usize::from(SPACE == BodySpace::Spatial)] =
                    local;
            }
            w.insert_resource(solver);
            s.add_systems(step.in_set(STAGE));
        });
    }
    Ok(())
}

impl Item {
    fn prepare(
        &mut self,
        w: &mut World,
        sim: &mut r::PhysicsWorld,
        changes: &common::Changes,
    ) -> bool {
        if self.resting && !changes.has(self.binding.entity) {
            return false;
        }
        self.resting = false;
        let binding = &mut self.binding;
        let body = &mut sim.bodies[self.handle];
        let next = binding.sample(w).and_then(|next| {
            let moved = binding.refresh_parts(w, next.global.scale)?;
            Ok((next, moved))
        });
        let (next, parts_moved) = match next {
            Ok(value) => value,
            Err(reason) => {
                if body.is_enabled() {
                    body.set_enabled(false);
                }
                binding.invalidate(w, reason);
                return false;
            }
        };
        let returning = !body.is_enabled();
        if returning {
            body.set_enabled(true);
        }
        let prev = binding.sampled;
        let reshape = parts_moved
            || next.geometry != prev.geometry
            || next.terrain != prev.terrain
            || (next.terrain.is_some() && next.global.scale != prev.global.scale);
        if reshape {
            let collider = &mut sim.colliders[self.collider];
            let (geometry, enabled) = assemble(w, binding, next);
            collider.set_enabled(enabled);
            collider.set_shape(geometry);
            // Bodies that rest keep their contact points until they move by more
            // than a millimeter, even if the shape is another one by now. The
            // center therefore alternates between two places that far apart.
            self.nudged = !self.nudged;
            let nudge = Vec3::splat(if self.nudged { 1.2e-3 } else { 0. });
            collider.set_translation_wrt_parent(vector(next.geometry.center + nudge));
            body.wake_up(true);
        }
        if binding.settings.kind == BodyKind::Kinematic && !returning {
            body.set_next_kinematic_position(pose(next.global));
        } else if returning
            || next.global.translation != prev.global.translation
            || next.global.rotation != prev.global.rotation
        {
            body.set_position(pose(next.global), true);
        }
        if binding.settings.kind == BodyKind::Dynamic {
            let (requested, impulse) = binding.commands(w);
            if let Some(v) = requested {
                body.set_linvel(vector(v.linear), true);
                if !binding.settings.lock_rotation {
                    body.set_angvel(angular(v.angular), true);
                }
            }
            if impulse != Vec3::ZERO {
                body.apply_impulse(vector(impulse), true);
            }
        }
        binding.sampled = next;
        returning
            || reshape
            || next.global.translation != prev.global.translation
            || next.global.rotation != prev.global.rotation
    }

    fn finish(&mut self, w: &mut World, sim: &mut r::PhysicsWorld) {
        let body = &sim.bodies[self.handle];
        if !body.is_enabled() || self.resting && body.is_sleeping() {
            return;
        }
        self.resting = false;
        let b = &mut self.binding;
        let mut global = b.sampled.global;
        let v = read(body, &mut global);
        if b.settings.kind == BodyKind::Dynamic
            && let Err(message) = b.write_pose(w, global)
        {
            b.invalidate(w, message);
            sim.bodies[self.handle].set_enabled(false);
            return;
        }
        let sleeping = body.is_sleeping();
        b.publish(w, v, sleeping);
        self.resting = sleeping && b.settings.kind == BodyKind::Dynamic && b.alone();
    }
}

fn step(w: &mut World) {
    w.resource_scope(|w, mut solver: Mut<Solver>| {
        solver.drive(w);
        solver.changes.collect(w);
        let Solver {
            physics,
            items,
            fixed,
            revision,
            characters,
            changes,
            ..
        } = &mut *solver;
        let current = w.resource::<SceneCollisions>().static_revision;
        // The colliders stay in Rapier. Skip ECS synchronization for static
        // geometry until a transform or a sprite cell size can have changed.
        let count = if current == Some(*revision) {
            0
        } else {
            fixed.len()
        };
        if let Some(controls) = characters {
            controls.prepare(w, physics, items, fixed, count, changes);
            controls.advance(w, physics, items);
        } else {
            for item in items.iter_mut().chain(&mut fixed[..count]) {
                item.prepare(w, physics, changes);
            }
        }
        float(w, physics, items);
        if w.contains_resource::<super::HasCars>() {
            drive_cars(w, physics, items);
        }
        {
            let tick = w.resource::<TickTime>().index.saturating_add(1);
            let mut events = w.resource_mut::<SceneCollisions>();
            let first = events.events.len();
            #[cfg(not(target_family = "wasm"))]
            let turn = crate::playback::body::workers::turn();
            #[cfg(not(target_family = "wasm"))]
            physics.set_thread_pool(turn.as_ref().map(|t| t.threads.clone()));
            physics.step_with_events(&(), &Report(Mutex::new(&mut events)));
            events.finish(first, tick);
        }
        let mut sleeping = 0;
        let mut invalid = 0;
        for item in items.iter_mut().chain(&mut fixed[..count]) {
            item.finish(w, physics);
            let body = &physics.bodies[item.handle];
            sleeping += usize::from(body.is_dynamic() && body.is_sleeping() && body.is_enabled());
            invalid += usize::from(!body.is_enabled());
        }
        solver.read_links(w);
        if invalid == 0
            && let Some(current) = current
        {
            solver.revision = current;
        }
        let mut report = w.resource_mut::<SceneCollisions>();
        report.stats.sleeping += sleeping;
        report.stats.invalid += invalid;
    });
}

include!("controls.rs");
include!("joints.rs");
include!("contacts.rs");
struct Report<'a>(Mutex<&'a mut SceneCollisions>);
impl r::EventHandler for Report<'_> {
    fn handle_collision_event(
        &self,
        _: &r::RigidBodySet,
        colliders: &r::ColliderSet,
        e: r::CollisionEvent,
        _: Option<&r::ContactPair>,
    ) {
        let mut report = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        report.stats.transitions = report.stats.transitions.saturating_add(1);
        if report.events.len() >= SceneCollisions::LIMIT {
            report.stats.dropped = report.stats.dropped.saturating_add(1);
            report.dropped += 1;
            return;
        }
        let a = NodeId(colliders[e.collider1()].user_data as u64);
        let b = NodeId(colliders[e.collider2()].user_data as u64);
        report.events.push(Collision {
            a: a.min(b),
            b: a.max(b),
            started: e.started(),
            sensor: e.sensor(),
        });
    }
    fn handle_contact_force_event(
        &self,
        _: r::Real,
        _: &r::RigidBodySet,
        _: &r::ColliderSet,
        _: &r::ContactPair,
        _: r::Real,
    ) {
    }
    fn handle_soft_body_tear_event(&self, _: &r::SoftBodySet, _: &r::SoftBodyTearEvent) {}
}
