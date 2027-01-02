//! Corrects limbs after the animation. Each frame starts from the animated
//! pose again, so nothing accumulates and a goal can go away at any time.
use super::{models::ModelRoot, *};
use crate::scene::{Reach, ReachKind};

/// Turns of the upper and lower bone, in world space, that bring the end of
/// a limb to the goal. A goal out of reach is pointed at.
fn bend_limb([a, b, c]: [Vec3; 3], goal: Vec3, towards: Option<Vec3>, ahead: Vec3) -> [Quat; 2] {
    let (upper, lower) = (a.distance(b), b.distance(c));
    let to = goal - a;
    let (Some(along), true) = (to.try_normalize(), upper.min(lower) > 1e-6) else {
        return [Quat::IDENTITY; 2];
    };
    // Never quite straight, or the elbow would snap at the last moment.
    let far = (upper + lower) * 0.9999;
    let near = (upper - lower).abs() * 1.0001 + 1e-6;
    let distance = to.length().clamp(near.min(far), far);
    let side = |v: Vec3| {
        let v = v - along * v.dot(along);
        (v.length_squared() > 1e-8 * upper * upper).then(|| v.normalize())
    };
    // Keep the elbow on the side where the animation has it.
    let animated = || {
        let first = Quat::from_rotation_arc((c - a).try_normalize()?, along);
        side(first * (b - a))
    };
    let out = towards
        .and_then(|v| side(v.normalize_or_zero() * upper))
        .or_else(animated)
        .or_else(|| side(ahead * upper))
        .unwrap_or_else(|| along.any_orthonormal_vector());
    let cos = (upper * upper + distance * distance - lower * lower) / (2. * upper * distance);
    let cos = cos.clamp(-1., 1.);
    let elbow = along * cos * upper + out * (1. - cos * cos).sqrt() * upper;
    let first = Quat::from_rotation_arc((b - a) / upper, elbow.normalize());
    let hand = first * (c - b);
    let wanted = along * distance - elbow;
    let second = Quat::from_rotation_arc(hand.normalize(), wanted.normalize());
    [first, second]
}

/// Turn from ahead to the goal, at most by the limit in radians. Beyond it the
/// turn fades, so that a goal passing behind the back never makes it jump.
fn look(ahead: Vec3, to: Vec3, limit: f32) -> Quat {
    let (Some(from), Some(to)) = (ahead.try_normalize(), to.try_normalize()) else {
        return Quat::IDENTITY;
    };
    let angle = from.angle_between(to);
    let behind = std::f32::consts::PI - limit;
    let turn = if angle <= limit {
        angle
    } else {
        limit * ((std::f32::consts::PI - angle) / behind.max(1e-6)).clamp(0., 1.)
    };
    match from.cross(to).try_normalize() {
        Some(axis) => Quat::from_axis_angle(axis, turn),
        None => Quat::IDENTITY,
    }
}

struct Limb {
    root: Entity,
    name: String,
    /// The bone, its parent, the parent of that, and what carries them all if
    /// it is a bone as well. None if the model does not have the limb.
    bones: Option<([Entity; 3], Option<Entity>)>,
}
/// Where a foot stands compared to the flat floor of its animation.
#[derive(Clone, Copy)]
struct Step {
    time: f64,
    shift: f32,
    normal: Vec3,
}
impl Step {
    /// Stairs come suddenly. Feet follow them within about a tenth of a
    /// second of the game, at every display rate.
    fn follow(before: Option<Self>, mut now: Self) -> Self {
        if let Some(last) = before
            && (0. ..0.25).contains(&(now.time - last.time))
        {
            let share = 1. - (-(now.time - last.time) as f32 / 0.05).exp();
            now.shift = last.shift + (now.shift - last.shift) * share;
            now.normal = last.normal.lerp(now.normal, share).normalize_or(Vec3::Y);
        }
        now
    }
}
#[derive(Resource, Default)]
pub(super) struct Reaches {
    limbs: HashMap<NodeId, Limb>,
    steps: HashMap<NodeId, Step>,
    /// A corrected bone before and after.
    changed: Vec<(Entity, Transform, Transform)>,
}

/// A bone without an animation keeps what was written last. Take it back.
/// The animation may have written only the rotation or only the place.
pub(super) fn release(mut reaches: ResMut<Reaches>, mut bones: Query<&mut Transform>) {
    for (bone, before, after) in reaches.changed.drain(..).rev() {
        if let Ok(mut pose) = bones.get_mut(bone) {
            if after.rotation != before.rotation && pose.rotation == after.rotation {
                pose.rotation = before.rotation;
            }
            if after.translation != before.translation && pose.translation == after.translation {
                pose.translation = before.translation;
            }
        }
    }
}

fn rotation(world: &Mat4) -> Quat {
    world.to_scale_rotation_translation().1
}
fn place(world: &Mat4) -> Vec3 {
    world.w_axis.truncate()
}

/// The parts of the drawn world that make up models.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Skeletons<'w, 's> {
    roots: Query<'w, 's, (Entity, &'static ModelRoot)>,
    children: Query<'w, 's, &'static Children>,
    parents: Query<'w, 's, &'static ChildOf>,
    names: Query<'w, 's, &'static Name>,
    bones: Query<'w, 's, &'static mut Transform>,
}
impl Skeletons<'_, '_> {
    fn world(&self, mut id: Entity) -> Mat4 {
        let mut result = Mat4::IDENTITY;
        loop {
            if let Ok(pose) = self.bones.get(id) {
                result = pose.to_matrix() * result;
            }
            match self.parents.get(id) {
                Ok(parent) => id = parent.parent(),
                Err(_) => return result,
            }
        }
    }
    fn above(&self, id: Entity, root: Entity) -> Option<Entity> {
        let id = self.parents.get(id).ok()?.parent();
        (id != root && self.bones.contains(id)).then_some(id)
    }
    /// None while the model still loads.
    fn find(&self, id: NodeId, root: Entity, reach: &Reach) -> Option<Limb> {
        let mut loaded = false;
        let bone = self.children.iter_descendants(root).find(|id| {
            loaded = true;
            self.names.get(*id).is_ok_and(|n| n.as_str() == reach.bone)
        });
        if !loaded {
            return None;
        }
        let bones = bone.and_then(|bone| {
            if reach.kind == ReachKind::Look {
                return Some(([bone; 3], None));
            }
            let middle = self.above(bone, root)?;
            let top = self.above(middle, root)?;
            Some(([bone, middle, top], self.above(top, root)))
        });
        if bones.is_none() {
            warn!(
                "Goal {id} needs a bone called {:?} in its model{}.",
                reach.bone,
                if bone.is_some() {
                    " with two more bones above it"
                } else {
                    ""
                }
            );
        }
        Some(Limb {
            root,
            name: reach.bone.clone(),
            bones,
        })
    }
    /// Give a bone a rotation in the world, below a parent with `above`.
    fn turn(
        &mut self,
        changed: &mut Vec<(Entity, Transform, Transform)>,
        bone: Entity,
        above: Quat,
        wanted: Quat,
        weight: f32,
    ) {
        let wanted = above.inverse() * wanted;
        if let Ok(mut pose) = self.bones.get_mut(bone)
            && wanted.is_finite()
        {
            let before = *pose;
            let rotation = before.rotation.slerp(wanted.normalize(), weight);
            if rotation != before.rotation {
                pose.rotation = rotation;
                changed.push((bone, before, *pose));
            }
        }
    }
    /// Rotation in the world of what a bone hangs on.
    fn base(&self, bone: Entity) -> Quat {
        let own = self.bones.get(bone).map_or(Quat::IDENTITY, |p| p.rotation);
        rotation(&self.world(bone)) * own.inverse()
    }
    /// Bend a limb. `hold` is the rotation in the world for its end.
    fn bend(
        &mut self,
        changed: &mut Vec<(Entity, Transform, Transform)>,
        [end, middle, top]: [Entity; 3],
        root: Entity,
        reach: &Reach,
        goal: Vec3,
        hold: Option<Quat>,
    ) {
        let facing = rotation(&self.world(root));
        let [high, low, pose] = [top, middle, end].map(|id| self.world(id));
        let towards = (reach.bend != Vec3::ZERO).then(|| facing * reach.bend);
        let joints = [high, low, pose].map(|m| place(&m));
        let [first, second] = bend_limb(joints, goal, towards, facing * Vec3::Z);
        let upper = first * rotation(&high);
        let lower = second * first * rotation(&low);
        let above = self.base(top);
        self.turn(changed, top, above, upper, reach.weight);
        self.turn(changed, middle, upper, lower, reach.weight);
        if let Some(hold) = hold {
            self.turn(changed, end, lower, hold, reach.weight);
        }
    }
    /// Move a bone in the world.
    fn lower(&mut self, changed: &mut Vec<(Entity, Transform, Transform)>, bone: Entity, by: Vec3) {
        let Ok(parent) = self.parents.get(bone).map(ChildOf::parent) else {
            return;
        };
        let by = self.world(parent).inverse().transform_vector3(by);
        if let Ok(mut pose) = self.bones.get_mut(bone)
            && by.is_finite()
            && by != Vec3::ZERO
        {
            let before = *pose;
            pose.translation += by;
            changed.push((bone, before, *pose));
        }
    }
}

pub(super) fn solve<S: SceneSource>(
    session: Res<Session<SceneRunner<S>>>,
    mut reaches: ResMut<Reaches>,
    mut models: Skeletons,
) {
    let player = session.game.scene.scene_player();
    let Some(player) = player.filter(|p| p.has_reaches()) else {
        if !reaches.limbs.is_empty() {
            reaches.limbs.clear();
            reaches.steps.clear();
        }
        return;
    };
    let Reaches {
        limbs,
        steps,
        changed,
    } = &mut *reaches;
    let roots: HashMap<NodeId, Entity> = models.roots.iter().map(|(e, root)| (root.0, e)).collect();
    let mut goals = Vec::new();
    for (id, model, goal, reach) in player.reaches() {
        let Some(&root) = roots.get(&model) else {
            continue;
        };
        if reach.weight == 0. || reach.bone.is_empty() {
            steps.remove(&id);
            continue;
        }
        let known = limbs
            .get(&id)
            .is_some_and(|l| l.root == root && l.name == reach.bone);
        if !known {
            let Some(limb) = models.find(id, root, reach) else {
                continue;
            };
            limbs.insert(id, limb);
        }
        if let Some((bones, hips)) = limbs[&id].bones {
            goals.push((id, model, root, goal, reach, bones, hips));
        }
    }

    // Feet first, since they can lower the whole body.
    let mut feet = Vec::new();
    let mut lowest = HashMap::<Entity, f32>::new();
    let time = player.picture_time();
    for &(id, model, root, goal, reach, bones, hips) in &goals {
        if reach.kind != ReachKind::Foot {
            continue;
        }
        let foot = models.world(bones[0]);
        let floor = place(&goal).y;
        let from = place(&foot).with_y(floor + reach.step);
        // Without ground in reach the foot stays as it is animated.
        let ground = player.surface_below(from, reach.step * 2., Some(model));
        let step = Step::follow(
            steps.get(&id).copied(),
            Step {
                time,
                shift: ground.map_or(0., |g| g.point.y - floor),
                normal: ground.map_or(Vec3::Y, |g| g.normal),
            },
        );
        steps.insert(id, step);
        if let Some(hips) = hips {
            let low = lowest.entry(hips).or_default();
            *low = low.min(step.shift * reach.weight);
        }
        feet.push((bones, root, reach, foot, step));
    }
    for (hips, by) in lowest {
        models.lower(changed, hips, Vec3::Y * by);
    }
    for (bones, root, reach, foot, step) in feet {
        // A steep wall next to the foot must not twist the ankle.
        let tilt = look(Vec3::Y, step.normal, 40_f32.to_radians());
        let tilt = if reach.turn { tilt } else { Quat::IDENTITY };
        let goal = place(&foot) + Vec3::Y * step.shift;
        let hold = tilt * rotation(&foot);
        models.bend(changed, bones, root, reach, goal, Some(hold));
    }
    // A look may turn the chest. Hands come last, so they still arrive.
    for &(_, _, root, goal, reach, [bone, ..], _) in &goals {
        if reach.kind == ReachKind::Look {
            let now = models.world(bone);
            let ahead = rotation(&models.world(root)) * Vec3::Z;
            let to = place(&goal) - place(&now);
            let turn = look(ahead, to, reach.limit.to_radians());
            let above = models.base(bone);
            models.turn(changed, bone, above, turn * rotation(&now), reach.weight);
        }
    }
    for &(_, _, root, goal, reach, bones, _) in &goals {
        if reach.kind == ReachKind::Reach {
            let hold = reach.turn.then(|| rotation(&goal));
            models.bend(changed, bones, root, reach, place(&goal), hold);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(n: usize) -> impl Iterator<Item = Vec3> {
        let mut seed = 5_u32;
        std::iter::repeat_with(move || {
            Vec3::from_array(std::array::from_fn(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (seed >> 8) as f32 / (1 << 24) as f32 * 4. - 2.
            }))
        })
        .take(n)
    }
    fn end([a, b, c]: [Vec3; 3], [first, second]: [Quat; 2]) -> [Vec3; 2] {
        let elbow = a + first * (b - a);
        [elbow, elbow + second * first * (c - b)]
    }

    #[test]
    fn a_limb_reaches_every_goal_it_can_and_points_at_the_others() {
        let all: Vec<_> = points(4000).collect();
        for p in all.chunks_exact(4) {
            let limb = [p[0], p[1], p[2]];
            let (upper, lower) = (p[0].distance(p[1]), p[1].distance(p[2]));
            if upper < 0.05 || lower < 0.05 {
                continue;
            }
            let [elbow, hand] = end(limb, bend_limb(limb, p[3], None, Vec3::Z));
            // Bones keep their length.
            assert!((elbow.distance(p[0]) - upper).abs() < 1e-3);
            assert!((hand.distance(elbow) - lower).abs() < 1e-3);
            let far = p[0].distance(p[3]);
            let possible = far.clamp((upper - lower).abs(), upper + lower);
            assert!((hand.distance(p[0]) - possible).abs() < 2e-3 * (1. + far));
            let (a, b) = ((hand - p[0]).normalize_or_zero(), (p[3] - p[0]).normalize());
            assert!(possible < 0.02 || a.dot(b) > 0.9999, "{limb:?} {:?}", p[3]);
        }
    }

    #[test]
    fn the_elbow_stays_on_its_side_or_goes_where_asked() {
        let limb = [Vec3::ZERO, vec3(0.1, -1., 0.), vec3(0., -2., 0.)];
        let goal = vec3(0., -1.4, 0.3);
        let [elbow, _] = end(limb, bend_limb(limb, goal, None, Vec3::Z));
        assert!(elbow.x > 0.5, "{elbow}");
        let [elbow, hand] = end(limb, bend_limb(limb, goal, Some(Vec3::NEG_X), Vec3::Z));
        assert!(elbow.x < -0.5 && hand.distance(goal) < 1e-3, "{elbow}");
        // A straight leg bends its knee ahead.
        let straight = [Vec3::ZERO, Vec3::NEG_Y, Vec3::NEG_Y * 2.];
        let [knee, _] = end(straight, bend_limb(straight, Vec3::NEG_Y, None, Vec3::Z));
        assert!(knee.z > 0.8, "{knee}");
        assert_eq!(bend_limb(limb, limb[0], None, Vec3::Z), [Quat::IDENTITY; 2]);
        // A goal that moves in small steps never makes the elbow jump.
        let mut last = None::<Vec3>;
        for i in 0..2000 {
            let goal = vec3(0.3, -0.2 - i as f32 * 0.0015, 0.2);
            let [elbow, _] = end(limb, bend_limb(limb, goal, None, Vec3::Z));
            assert!(last.is_none_or(|l| l.distance(elbow) < 0.03), "{i}");
            last = Some(elbow);
        }
    }

    #[test]
    fn eyes_follow_within_the_limit_without_a_jump_behind_the_back() {
        let limit = 60_f32.to_radians();
        let turned = |degrees: f32| {
            let to = Quat::from_rotation_y(degrees.to_radians()) * Vec3::Z;
            let ahead = look(Vec3::Z, to * 3., limit) * Vec3::Z;
            ahead.x.atan2(ahead.z).to_degrees()
        };
        for degrees in [-59., -20., 0., 35., 60.] {
            assert!((turned(degrees) - degrees).abs() < 0.01);
        }
        assert!((turned(90.) - 45.).abs() < 0.01 && (turned(120.) - 30.).abs() < 0.01);
        assert!(turned(179.9).abs() < 0.1 && turned(-179.9).abs() < 0.1);
        let all = (0..3600).map(|i| turned(i as f32 * 0.1 - 180.));
        let all: Vec<_> = all.collect();
        assert!(all.windows(2).all(|w| (w[0] - w[1]).abs() < 0.2));
    }

    #[test]
    fn stairs_are_followed_in_game_time() {
        let at = |time: f64, shift: f32| Step {
            time,
            shift,
            normal: Vec3::Y,
        };
        let height = |rate: u32| {
            let mut now = at(0., 0.);
            for i in 1..=rate / 10 {
                now = Step::follow(Some(now), at(f64::from(i) / f64::from(rate), 0.2));
            }
            now.shift
        };
        // The same after a tenth of a second at 60 and 240 pictures per second.
        assert!((height(60) - height(240)).abs() < 1e-3 && height(60) > 0.17);
        let still = Step::follow(Some(at(2., 0.1)), at(2., 0.3));
        assert_eq!(still.shift, 0.1, "nothing moves in a pause");
        let restart = Step::follow(Some(at(2., 0.1)), at(0., 0.3));
        assert_eq!(restart.shift, 0.3);
    }
}
