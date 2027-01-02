//! A perception-driven state machine usable on a 2D plane or in 3D.
//! It produces intentions. Collision, damage and rendering are separate.
pub mod crowd;
pub mod tree;
use bevy::math::Vec3;
pub use tree::{
    ActionTick, BehaviorContext, BehaviorRunner, BehaviorTree, Status, TreeError, TreeNode,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Behavior {
    Idle,
    Pursue,
    Return,
    Windup,
    Strike,
    Recover,
    Stagger,
    Defeated,
}
#[derive(Clone, Copy, Debug)]
pub struct Tactics {
    pub notice: f32,
    pub leash: f32,
    pub reach: f32,
    pub windup: u16,
    pub strike: u16,
    pub recover: u16,
    pub memory: u16,
}
impl Default for Tactics {
    fn default() -> Self {
        Self {
            notice: 12.,
            leash: 20.,
            reach: 1.8,
            windup: 21,
            strike: 6,
            recover: 42,
            memory: 60,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Intent {
    pub state: Behavior,
    pub destination: Option<Vec3>,
    pub facing: Vec3,
    /// One tick at the start of the attack. After this edge the game may
    /// use the rest of the Strike state as its active hit window.
    pub attack: bool,
    pub remaining: u16,
}
#[derive(Clone, Debug)]
pub struct Agent {
    pub home: Vec3,
    state: Behavior,
    aim: Vec3,
    last_seen: Vec3,
    memory: u16,
    timer: u16,
}
impl Agent {
    pub fn new(home: Vec3) -> Self {
        Self {
            home,
            state: Behavior::Idle,
            aim: Vec3::NEG_Z,
            last_seen: home,
            memory: 0,
            timer: 0,
        }
    }
    pub fn state(&self) -> Behavior {
        self.state
    }
    /// Where the target was seen last, or home before that.
    pub fn last_seen(&self) -> Vec3 {
        self.last_seen
    }
    pub fn defeat(&mut self) {
        self.state = Behavior::Defeated;
        self.timer = 0;
    }
    pub fn interrupt(&mut self, ticks: u16) {
        if self.state != Behavior::Defeated && ticks > 0 {
            self.state = Behavior::Stagger;
            self.timer = ticks;
        }
    }
    /// Give the visible target, or None when line of sight is blocked.
    /// The windup commits to a direction, so a player can dodge.
    pub fn step(&mut self, at: Vec3, target: Option<Vec3>, config: &Tactics) -> Intent {
        use Behavior::*;
        let mut attack = false;
        let mut destination = None;
        let within = at.distance_squared(self.home) <= config.leash.powi(2);
        let seen = target.filter(|p| {
            p.is_finite()
                && within
                && p.distance_squared(self.home) <= config.leash.powi(2)
                && at.distance_squared(*p) <= config.notice.powi(2)
        });
        if let Some(p) = seen {
            self.last_seen = p;
            self.memory = config.memory;
        } else {
            self.memory = self.memory.saturating_sub(1);
        }
        if self.timer == 0 {
            match self.state {
                Windup => {
                    self.state = Strike;
                    self.timer = config.strike.max(1);
                    attack = true;
                }
                Strike => {
                    self.state = Recover;
                    self.timer = config.recover.max(1);
                }
                Defeated => {}
                _ => {
                    if seen.is_some() || (within && self.memory > 0) {
                        let delta = self.last_seen - at;
                        if let Some(dir) = delta.try_normalize() {
                            self.aim = dir;
                        }
                        if seen.is_some() && delta.length_squared() <= config.reach.powi(2) {
                            self.state = Windup;
                            self.timer = config.windup.max(1);
                        } else {
                            self.state = Pursue;
                            destination = Some(self.last_seen);
                        }
                    } else if at.distance_squared(self.home) > 0.0001 {
                        self.state = Return;
                        self.aim = (self.home - at).normalize_or_zero();
                        destination = Some(self.home);
                    } else {
                        self.state = Idle;
                    }
                }
            }
        }
        let result = Intent {
            state: self.state,
            destination,
            facing: self.aim,
            attack,
            remaining: self.timer,
        };
        self.timer = self.timer.saturating_sub(1);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pursuit_has_memory_and_attack_has_one_edge() {
        use Behavior::*;
        let mut a = Agent::new(Vec3::ZERO);
        let c = Tactics {
            windup: 3,
            strike: 3,
            memory: 2,
            ..Default::default()
        };
        assert_eq!(a.step(Vec3::ZERO, Some(Vec3::X * 5.), &c).state, Pursue);
        assert_eq!(a.step(Vec3::X, None, &c).destination, Some(Vec3::X * 5.));
        assert_eq!(a.step(Vec3::X, None, &c).state, Return);
        for _ in 0..3 {
            assert_eq!(a.step(Vec3::ZERO, Some(Vec3::X), &c).state, Windup);
        }
        for i in 0..3 {
            let out = a.step(Vec3::ZERO, Some(-Vec3::X), &c);
            assert_eq!(out.facing, Vec3::X);
            assert_eq!(out.attack, i == 0);
            assert_eq!(out.state, Strike);
        }
        assert_eq!(a.step(Vec3::ZERO, None, &c).state, Recover);
        a.defeat();
        a.interrupt(10);
        assert_eq!(a.step(Vec3::ZERO, Some(Vec3::Y), &c).state, Defeated);
    }
}
