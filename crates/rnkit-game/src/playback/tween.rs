//! Authored movement on the fixed clock. The pose is a function of the elapsed
//! ticks, so it neither drifts nor depends on the display rate.
use super::*;
use crate::scene::{SceneError, Tween, TweenRepeat};

#[derive(Component, Clone, Copy, Debug)]
pub struct SceneTween {
    settings: Tween,
    start: Transform,
    ticks: u64,
    playing: bool,
    backwards: bool,
    progress: f32,
}
impl SceneTween {
    pub fn settings(&self) -> &Tween {
        &self.settings
    }
    /// 0 at the start and 1 at the end, after easing.
    pub fn progress(&self) -> f32 {
        self.progress
    }
    /// False while paused and after arriving at the end or the start.
    pub fn playing(&self) -> bool {
        self.playing
    }
    /// Go on towards the end.
    pub fn play(&mut self) {
        self.playing = true;
        self.backwards = false;
    }
    /// Return to the start on the same way and stop there. Together with
    /// [`Self::play`] it opens and closes a door, also halfway through.
    pub fn play_back(&mut self) {
        self.playing = true;
        self.backwards = true;
    }
    pub fn pause(&mut self) {
        self.playing = false;
    }
    /// Start again from the beginning, including the delay.
    pub fn restart(&mut self) {
        self.ticks = 0;
        self.play();
    }
}

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Tween, _, _>(Tween::KEY, Tween::validate, |tween, e, _| {
            e.insert(SceneTween {
                settings: *tween,
                start: Transform::IDENTITY,
                ticks: 0,
                playing: tween.playing,
                backwards: false,
                progress: 0.,
            });
        })
        .expect("reserved tween component");
}

/// The authored pose is only known once the scene was spawned.
pub(super) fn bind(world: &mut World, entity: Entity) -> bool {
    let Some(start) = world.get::<Transform>(entity).copied() else {
        return false;
    };
    world
        .get_mut::<SceneTween>(entity)
        .map(|mut tween| tween.start = start)
        .is_some()
}

pub(super) fn advance(time: Res<TickTime>, mut tweens: Query<(&mut SceneTween, &mut Transform)>) {
    // Dividing whole ticks keeps a loop in step after hours of play.
    let hz = f64::from(time.rate.hz());
    for (mut tween, mut transform) in &mut tweens {
        if !tween.playing {
            continue;
        }
        let s = tween.settings;
        if tween.backwards {
            // Skip the part of a finished movement in which nothing changed.
            let end = ((f64::from(s.delay) + f64::from(s.seconds)) * hz).ceil() as u64;
            if s.repeat == TweenRepeat::Once {
                tween.ticks = tween.ticks.min(end);
            }
            tween.ticks = tween.ticks.saturating_sub(1);
            tween.playing = tween.ticks != 0;
        } else {
            tween.ticks = tween.ticks.saturating_add(1);
        }
        let progress = s.progress(tween.ticks as f64 / hz);
        if s.repeat == TweenRepeat::Once && !tween.backwards && progress >= 1. {
            tween.playing = false;
        }
        tween.progress = progress;
        let pose = s.pose(motion::local(tween.start), progress);
        transform.set_if_neq(Transform {
            translation: pose.translation,
            rotation: pose.rotation,
            scale: pose.scale,
        });
    }
}

impl ScenePlayer {
    pub fn tween(&self, id: NodeId) -> Option<&SceneTween> {
        self.world().get(self.instance.entity(id)?)
    }
    /// Control a tween, for example `player.tween_mut(door)?.play()`.
    pub fn tween_mut(&mut self, id: NodeId) -> SceneResult<Mut<'_, SceneTween>> {
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        self.sim
            .world_mut()
            .get_mut::<SceneTween>(entity)
            .ok_or_else(|| SceneError::Component(id, "Attach a tween first.".into()))
    }
}
