// Shared by the two dimensions in solver.rs. Only worlds with characters
// allocate a controller list. Bodies and their colliders stay in Rapier.
use crate::scene::Character;

#[derive(Default)]
struct Controllers {
    actors: Vec<Actor>,
    scratch: Scratch,
    started: bool,
    travel: f32,
}
struct Actor {
    index: usize,
    settings: Character,
    motor: Option<Motor>,
    climber: climb::Climber,
}
struct Movement<'a> {
    world: &'a r::PhysicsWorld,
    item: &'a Item,
    config: Character,
    dt: f32,
    input: Input,
    /// Points of the mouse. Only in 3D.
    #[allow(dead_code)]
    look: Vec2,
    #[allow(dead_code)]
    travel: f32,
    /// Height of the water around the feet. Only in 3D.
    #[allow(dead_code)]
    water: Option<f32>,
}
impl Movement<'_> {
    fn center(&self) -> Vec3 {
        let s = self.item.binding.sampled;
        s.global.translation + s.global.rotation * s.geometry.center
    }
    fn size(&self) -> Vec3 {
        self.item.binding.sampled.geometry.size
    }
    fn filter<'a>(&self) -> r::QueryFilter<'a> {
        r::QueryFilter::default()
            .exclude_sensors()
            .exclude_rigid_body(self.item.handle)
            .groups(self.world.colliders[self.item.collider].collision_groups())
    }
}

impl Controllers {
    fn prepare(
        &mut self,
        w: &mut World,
        sim: &mut r::PhysicsWorld,
        items: &mut [Item],
        fixed: &mut [Item],
        dirty: usize,
        changes: &common::Changes,
    ) {
        self.travel = 0.;
        let end = if self.started { dirty } else { fixed.len() };
        for item in items.iter_mut().chain(&mut fixed[..end]) {
            // The first query must see the floor even before step #1. Make
            // explicit edits visible to this tick as well. Updating a leaf
            // here preserves Rapier's change tracking for contact events.
            let changed = item.prepare(w, sim, changes);
            if self.started && !changed {
                continue;
            }
            let body = &sim.bodies[item.handle];
            if !body.is_enabled() {
                continue;
            }
            if SPACE == BodySpace::Planar && body.is_kinematic() {
                self.travel = self
                    .travel
                    .max((body.next_position().translation - body.translation()).length());
            }
            let collider = &mut sim.colliders[item.collider];
            if !collider.is_enabled() {
                continue;
            }
            let position =
                body.position() * collider.position_wrt_parent().expect("bound collider");
            if collider.position() != &position {
                collider.set_position(position);
            }
            let params = &sim.integration_parameters;
            let bounds = collider.compute_broad_phase_aabb(params, &sim.bodies);
            sim.broad_phase.set_aabb(params, item.collider, bounds);
        }
        self.started = true;
    }
    fn advance(&mut self, w: &mut World, sim: &mut r::PhysicsWorld, items: &mut [Item]) {
        let mut local = w.resource::<SceneInput>().0;
        let tree = w.resource::<crate::ui::WidgetTree>();
        if let Some(direction) = tree.movement().filter(|v| v.length_squared() > 0.) {
            local.direction = direction;
        }
        let ui = tree.actions();
        local.action |= ui.pressed(crate::input::Action::JUMP);
        local.secondary |= ui.pressed(crate::input::Action::DODGE);
        let held = w.contains_resource::<super::super::talker::Held>()
            || w.contains_resource::<super::super::cutscene::Directed>();
        if held {
            local = Input::default();
        }
        let look = w.get_resource::<super::super::character::Look>();
        let look = look.filter(|_| !held).map_or(Vec2::ZERO, |look| look.0);
        let tick = w.resource::<TickTime>().index.saturating_add(1);
        let dt = sim.integration_parameters.dt;
        for actor in &mut self.actors {
            let item = &mut items[actor.index];
            let entity = item.binding.entity;
            let c = actor.settings;
            let body = &sim.bodies[item.handle];
            let input = w
                .get_mut::<SceneCharacter>(entity)
                .map(|mut state| state.take(local));
            let failure = if input.is_none() {
                Some("Missing Character. Reload this scene after removing a controller.".into())
            } else {
                c.check_rotation(item.binding.sampled.global.rotation).err()
            };
            if !body.is_enabled() || failure.is_some() {
                if let Some(message) = failure {
                    item.binding.invalidate(w, message);
                    sim.bodies[item.handle].set_enabled(false);
                }
                actor.motor = None;
                actor.climber.clear();
                if c.follow {
                    w.resource_mut::<CameraTracks>().clear(SPACE);
                }
                if let Some(mut state) = w.get_mut::<SceneCharacter>(entity) {
                    state.publish(CharacterState::default(), tick);
                }
                continue;
            }
            let movement = Movement {
                world: sim,
                item,
                config: c,
                dt,
                input: input.unwrap_or_default(),
                look: if c.control == crate::scene::CharacterControl::Local {
                    look
                } else {
                    Vec2::ZERO
                },
                travel: self.travel,
                water: None,
            };
            let low = movement.center() - Vec3::Y * (movement.size().y * 0.5);
            let water = (SPACE == BodySpace::Spatial)
                .then(|| w.get_resource::<super::water::Waters>()?.around(low))
                .flatten();
            let movement = Movement { water, ..movement };
            let motor = actor.motor.get_or_insert_with(|| Motor::new(&movement));
            let hold = climb::carried(w, entity, &c)
                .map(|(displacement, node)| {
                    actor.climber.clear();
                    climb::Hold {
                        displacement,
                        node,
                        release: Some(Vec3::ZERO),
                    }
                })
                .or_else(|| {
                    let ladders = &w.get_resource::<climb::Ladders>()?.0;
                    if ladders.is_empty() || c.mode == crate::scene::CharacterMode::TopDown {
                        return None;
                    }
                    actor.climber.step(ladders, &c, &motor.wish(&movement))
                });
            let (displacement, mut status) = match hold {
                Some(hold) => {
                    motor.hold(&movement, &hold);
                    let status = CharacterState {
                        climbing: Some(hold.node),
                        ..CharacterState::default()
                    };
                    (hold.displacement, status)
                }
                None => motor.advance(&movement, &mut self.scratch),
            };
            let mut target = item.binding.sampled.global;
            target.translation += displacement;
            if let Err(reason) = item.binding.write_pose(w, target) {
                item.binding.invalidate(w, reason);
                sim.bodies[item.handle].set_enabled(false);
                actor.motor = None;
                actor.climber.clear();
                if c.follow {
                    w.resource_mut::<CameraTracks>().clear(SPACE);
                }
                w.get_mut::<SceneCharacter>(entity)
                    .expect("checked controller")
                    .publish(CharacterState::default(), tick);
                continue;
            }
            status.velocity = displacement / dt;
            if c.follow {
                motor.publish(&mut w.resource_mut::<CameraTracks>(), item.binding.id);
            }
            w.get_mut::<SceneCharacter>(entity)
                .expect("checked controller")
                .publish(status, tick);
        }
        // Read the same initial obstacle positions for every controller.
        for actor in &self.actors {
            if actor.motor.is_some() {
                let item = &items[actor.index];
                sim.bodies[item.handle]
                    .set_next_kinematic_position(pose(item.binding.sampled.global));
            }
        }
    }
}
