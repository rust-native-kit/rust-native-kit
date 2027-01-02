//! Fixed-step animation state is independent from render frequency. Trigger
//! gameplay events on the simulation tick, then sample poses for presentation.
use bevy::math::{Quat, Vec3};

#[derive(Debug, Clone, PartialEq)]
pub struct Frame<E = ()> {
    pub index: usize,
    pub ticks: u32,
    pub signal: Option<E>,
    pub travel: Vec3,
}
impl<E> Frame<E> {
    pub const fn new(index: usize, ticks: u32) -> Self {
        Self {
            index,
            ticks,
            signal: None,
            travel: Vec3::ZERO,
        }
    }
    pub fn signal(mut self, event: E) -> Self {
        self.signal = Some(event);
        self
    }
    /// Total root movement during the span. Sent as equal per-tick deltas.
    pub fn travel(mut self, delta: Vec3) -> Self {
        self.travel = delta;
        self
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipError {
    Empty,
    ZeroDuration(usize),
    InvalidMovement(usize),
    TooLong,
}
#[derive(Debug, Clone)]
pub struct Sequence<E = ()> {
    keys: Vec<(u32, Frame<E>)>,
    duration: u32,
    repeating: bool,
}
impl<E> Sequence<E> {
    pub fn new(frames: impl IntoIterator<Item = Frame<E>>) -> Result<Self, ClipError> {
        let mut duration = 0_u32;
        let mut keys = Vec::new();
        for (i, key) in frames.into_iter().enumerate() {
            if key.ticks == 0 {
                return Err(ClipError::ZeroDuration(i));
            }
            if !key.travel.is_finite() {
                return Err(ClipError::InvalidMovement(i));
            }
            let start = duration;
            duration = duration.checked_add(key.ticks).ok_or(ClipError::TooLong)?;
            keys.push((start, key));
        }
        if keys.is_empty() {
            return Err(ClipError::Empty);
        }
        Ok(Self {
            keys,
            duration,
            repeating: false,
        })
    }
    pub fn repeat(mut self) -> Self {
        self.repeating = true;
        self
    }
    pub fn ticks(&self) -> u32 {
        self.duration
    }
    pub fn frame_at(&self, elapsed: u64) -> &Frame<E> {
        let t = self.local(elapsed);
        &self.key(t).1
    }
    fn local(&self, t: u64) -> u32 {
        if self.repeating {
            (t % self.duration as u64) as u32
        } else {
            t.min(self.duration as u64 - 1) as u32
        }
    }
    fn key(&self, t: u32) -> &(u32, Frame<E>) {
        &self.keys[self.keys.partition_point(|(start, _)| *start <= t) - 1]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Blend<S> {
    pub previous: S,
    pub previous_frame: usize,
    /// Weight of the new pose in [0, 1].
    pub weight: f32,
}
#[derive(Debug)]
pub struct Sample<'a, S, E> {
    pub frame: usize,
    pub blend: Option<Blend<S>>,
    pub signal: Option<&'a E>,
    pub travel: Vec3,
    pub finished: bool,
    pub looped: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Animator<S> {
    state: S,
    previous: Option<(S, usize, u32)>,
    frame: usize,
    tick: u64,
    finished: bool,
}
impl<S: Copy + PartialEq> Animator<S> {
    pub fn new(state: S) -> Self {
        Self {
            state,
            previous: None,
            frame: 0,
            tick: 0,
            finished: false,
        }
    }
    pub fn state(&self) -> S {
        self.state
    }
    pub fn elapsed(&self) -> u64 {
        self.tick
    }
    pub fn frame(&self) -> usize {
        self.frame
    }
    pub fn finished(&self) -> bool {
        self.finished
    }
    /// Repeated requests for the current state leave its playhead untouched.
    pub fn play(&mut self, state: S, fade: u32) {
        if self.state != state {
            self.restart(state, fade);
        }
    }
    pub fn restart(&mut self, state: S, fade: u32) {
        self.previous = (self.tick > 0 && fade != 0).then_some((self.state, self.frame, fade));
        self.state = state;
        self.tick = 0;
        self.finished = false;
    }
    pub fn advance<'a, E>(&mut self, clip: &'a Sequence<E>) -> Sample<'a, S, E> {
        let local = clip.local(self.tick);
        let (start, key) = clip.key(local);
        let active = clip.repeating || self.tick < clip.duration as u64;
        let signal = if active && *start == local {
            key.signal.as_ref()
        } else {
            None
        };
        let travel = if active {
            key.travel / key.ticks as f32
        } else {
            Vec3::ZERO
        };
        self.frame = key.index;
        self.tick = self.tick.saturating_add(1);
        let edge = active && local == clip.duration - 1;
        let finished = edge && !clip.repeating;
        self.finished |= finished;
        let blend = self.previous.map(|(previous, previous_frame, fade)| Blend {
            previous,
            previous_frame,
            weight: (self.tick as f32 / fade as f32).min(1.),
        });
        if blend.as_ref().is_some_and(|b| b.weight >= 1.) {
            self.previous = None;
        }
        Sample {
            frame: self.frame,
            blend,
            signal,
            travel,
            finished,
            looped: edge && clip.repeating,
        }
    }
}

/// A local bone transform. Interpolating local transforms before composing
/// them through the parent hierarchy preserves segment lengths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
}
impl Pose {
    pub fn mix(self, to: Self, amount: f32) -> Self {
        let t = amount.clamp(0., 1.);
        Self {
            translation: self.translation.lerp(to.translation, t),
            rotation: self.rotation.slerp(to.rotation, t),
            scale: self.scale.lerp(to.scale, t),
        }
    }
}
/// A sparse translation, rotation and scale channel. Times are in seconds.
#[derive(Debug, Clone)]
pub struct PoseTrack(Vec<(f32, Pose)>);
impl PoseTrack {
    pub fn new(mut keys: Vec<(f32, Pose)>) -> Option<Self> {
        if keys.is_empty() || !keys.windows(2).all(|w| w[0].0 < w[1].0) {
            return None;
        }
        for (t, p) in &mut keys {
            if !t.is_finite()
                || *t < 0.
                || !p.translation.is_finite()
                || !p.scale.is_finite()
                || !p.rotation.is_finite()
                || p.rotation.length_squared() < 1e-10
            {
                return None;
            }
            p.rotation = p.rotation.normalize();
        }
        Some(Self(keys))
    }
    pub fn sample(&self, t: f32) -> Pose {
        let i = self.0.partition_point(|(at, _)| *at <= t);
        if i == 0 {
            return self.0[0].1;
        }
        let (a, p) = self.0[i - 1];
        let Some(&(b, q)) = self.0.get(i) else {
            return p;
        };
        p.mix(q, (t - a) / (b - a))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edges_and_root_motion_stop_on_last_frame() {
        let clip = Sequence::new([
            Frame::new(0, 2),
            Frame::new(4, 3).travel(Vec3::X * 6.).signal("hit"),
        ])
        .unwrap();
        let mut player = Animator::new(0);
        let mut total = Vec3::ZERO;
        for t in 0..12 {
            player.play(0, 2);
            let sample = player.advance(&clip);
            total += sample.travel;
            assert_eq!(sample.signal.copied(), (t == 2).then_some("hit"));
            assert_eq!(sample.finished, t == 4);
        }
        assert!(player.finished());
        assert_eq!(total, Vec3::X * 6.);
        player.play(1, 2);
        let blend = player.advance(&clip).blend.unwrap();
        assert_eq!(blend.previous_frame, 4);
        assert_eq!(blend.weight, 0.5);
    }
    #[test]
    fn loops_clip_boundaries_and_track_validation() {
        let clip = Sequence::new([Frame::new(3, 2).signal(6)])
            .unwrap()
            .repeat();
        let mut player = Animator::new(false);
        for t in 0..10 {
            let s = player.advance(&clip);
            assert_eq!(s.looped, t % 2 == 1);
            assert_eq!(s.signal.is_some(), !s.looped);
        }
        let start = Pose::default();
        let end = Pose {
            translation: Vec3::Y * 2.,
            rotation: Quat::from_rotation_y(1.),
            ..start
        };
        assert!(PoseTrack::new(vec![(0., start), (0., end)]).is_none());
        let track = PoseTrack::new(vec![(0., start), (2., end)]).unwrap();
        assert_eq!(track.sample(1.).translation, Vec3::Y);
        assert!((track.sample(1.).rotation.to_scaled_axis().y - 0.5).abs() < 1e-6);
    }
}

/// Closed-form critically damped vector spring for secondary motion.
/// Settles without overshooting a fixed target from rest, even after a long
/// render frame. Keep one instance per bone or camera channel.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub value: Vec3,
    pub velocity: Vec3,
}
impl Spring {
    pub fn snap(&mut self, to: Vec3) {
        self.value = to;
        self.velocity = Vec3::ZERO;
    }
    pub fn follow(&mut self, target: Vec3, frequency: f32, dt: f32) -> Vec3 {
        if dt <= 0.
            || !dt.is_finite()
            || !target.is_finite()
            || !frequency.is_finite()
            || frequency <= 0.
        {
            return self.value;
        }
        let w = std::f32::consts::TAU * frequency;
        if w * dt > 48. {
            self.snap(target);
            return target;
        }
        let decay = (-w * dt).exp();
        let diff = self.value - target;
        let j = self.velocity + diff * w;
        self.value = target + (diff + j * dt) * decay;
        self.velocity = (self.velocity - j * (w * dt)) * decay;
        self.value
    }
}
#[test]
fn spring_state_does_not_depend_on_display_rate() {
    let mut a = Spring::default();
    let mut b = a;
    for _ in 0..4 {
        a.follow(Vec3::X, 3., 1. / 30.);
    }
    for _ in 0..16 {
        b.follow(Vec3::X, 3., 1. / 120.);
    }
    assert!(a.value.distance(b.value) < 1e-5 && a.velocity.distance(b.velocity) < 1e-4);
}
