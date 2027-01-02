//! Characters on ladders. The same rules for both dimensions: the motor only
//! says where the player wants to go.
use super::*;
use crate::{
    playback::floor::Passage,
    scene::{Character, CharacterControl, LinkKind},
};

/// Ladders of the scene at the start of this tick.
#[derive(Resource, Default)]
pub(in crate::playback) struct Ladders(pub Vec<Passage>);

/// What a motor knows about this tick.
pub(super) struct Wish {
    pub feet: Vec3,
    /// Direction of the input in the world, at most one long.
    pub way: Vec3,
    pub jump: bool,
    pub grounded: bool,
    /// How close a ladder has to be.
    pub reach: f32,
    pub dt: f32,
}
struct Climb {
    link: Passage,
    share: f32,
    /// What is left of the way from where the character was to the ladder.
    slip: Vec3,
    /// The horizontal direction that leads up a ladder in 3D.
    ahead: Vec3,
}
#[derive(Default)]
pub(super) struct Climber {
    now: Option<Climb>,
    /// Seconds until a ladder can be grabbed again after letting go.
    pause: f32,
}
pub(super) struct Hold {
    pub displacement: Vec3,
    pub node: NodeId,
    /// Velocity after letting go.
    pub release: Option<Vec3>,
}

/// How much the input leads from the first to the second end, from -1 to 1.
fn along(space: BodySpace, ends: [Vec3; 2], way: Vec3, ahead: Vec3) -> f32 {
    let d = ends[1] - ends[0];
    match space {
        // Up and down decide, except on a rope across a gap.
        BodySpace::Planar if d.y.abs() > 0.3 * d.length() => way.y * d.y.signum(),
        BodySpace::Planar => way.x * d.x.signum(),
        BodySpace::Spatial => way.dot(ahead),
    }
}
fn ahead(ends: [Vec3; 2], otherwise: Vec3) -> Vec3 {
    let d = ends[1] - ends[0];
    let flat = d.with_y(0.);
    if flat.length() > 0.1 * d.length() {
        flat.normalize()
    } else {
        // Straight up. Pressing on is up, whatever the side.
        otherwise.with_y(0.).normalize_or(Vec3::NEG_Z)
    }
}

impl Climber {
    /// Where the character goes on a ladder this tick, or None to walk.
    pub fn step(&mut self, ladders: &[Passage], config: &Character, wish: &Wish) -> Option<Hold> {
        self.pause = (self.pause - wish.dt).max(0.);
        let space = config.space();
        if self.now.is_none() {
            if self.pause > 0. || wish.jump {
                return None;
            }
            self.now = ladders.iter().find_map(|link| grab(link, space, wish));
        }
        let climb = self.now.as_mut()?;
        // A ladder on something that moves takes the climber along.
        if let Some(link) = ladders.iter().find(|l| l.node == climb.link.node) {
            climb.link.ends = link.ends;
        }
        let node = climb.link.node;
        if wish.jump {
            let release = match space {
                BodySpace::Spatial => climb.ahead * -config.speed * 0.5,
                BodySpace::Planar => wish.way.with_y(0.) * config.speed,
            };
            self.now = None;
            self.pause = 0.35;
            return Some(Hold {
                displacement: Vec3::ZERO,
                node,
                release: Some(release),
            });
        }
        let [a, b] = climb.link.ends;
        let length = a.distance(b).max(1e-3);
        let speed = match climb.link.settings.speed {
            0. => config.speed * 0.5,
            own => own,
        };
        let mut push = along(space, [a, b], wish.way, climb.ahead).clamp(-1., 1.);
        if !climb.link.settings.both_ways {
            push = push.max(0.);
        }
        let to = climb.share + push * speed * wish.dt / length;
        climb.share = to.clamp(0., 1.);
        // Reach for the ladder no faster than the character walks.
        let left = climb.slip.length() - config.speed * wish.dt;
        climb.slip = climb.slip.normalize_or_zero() * left.max(0.);
        let end = left <= 0. && (to <= 0. && push < 0. || to >= 1. && push > 0.);
        let place = a.lerp(b, climb.share) + climb.slip;
        if end {
            self.now = None;
            self.pause = 0.1;
        }
        Some(Hold {
            displacement: place - wish.feet,
            node,
            release: end.then_some(Vec3::ZERO),
        })
    }
    pub fn clear(&mut self) {
        self.now = None;
    }
}

fn grab(link: &Passage, space: BodySpace, wish: &Wish) -> Option<Climb> {
    if link.settings.kind != LinkKind::Climb {
        return None;
    }
    let ends = link.ends;
    let d = ends[1] - ends[0];
    let near = |p: Vec3| {
        let away = wish.feet - p;
        away.with_y(0.).length() <= wish.reach && away.y.abs() <= wish.reach
    };
    let share = ((wish.feet - ends[0]).dot(d) / d.length_squared().max(1e-6)).clamp(0., 1.);
    let place = ends[0] + d * share;
    // Beside an end, the direction to the ladder counts as well.
    let ahead = ahead(ends, if wish.way == Vec3::ZERO { d } else { wish.way });
    let push = along(space, ends, wish.way, ahead);
    let back = link.settings.both_ways;
    let from_end = near(ends[0]) && push > 0.5 || back && near(ends[1]) && push < -0.5;
    // Out of a jump, any part of the ladder will do.
    let in_air = back
        && !wish.grounded
        && push.abs() > 0.5
        && (0.02..0.98).contains(&share)
        && wish.feet.distance(place) <= wish.reach;
    (from_end || in_air).then_some(Climb {
        link: *link,
        share,
        slip: wish.feet - place,
        ahead,
    })
}

/// The offset of a patrol that is on a ladder or in a jump. A character that
/// follows its own patrol does the same without any game code.
pub(super) fn carried(w: &World, entity: Entity, config: &Character) -> Option<(Vec3, NodeId)> {
    if config.control != CharacterControl::Script {
        return None;
    }
    let patrol = w.get::<crate::playback::patrol::ScenePatrol>(entity)?;
    if patrol.settings().drive != crate::scene::PatrolDrive::Intent || !patrol.enabled {
        return None;
    }
    let intent = patrol.intent();
    Some((intent.offset, intent.link?))
}
