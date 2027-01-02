use bevy::math::Vec2;

/// A logical action has a stable slot for replay and gamepad remapping.
/// Reserve 0–7 for the defaults. Applications can define the other 56.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Action(u8);
impl Action {
    pub const JUMP: Self = Self(0);
    pub const ATTACK: Self = Self(1);
    pub const DODGE: Self = Self(2);
    pub const INTERACT: Self = Self(3);
    pub const GUARD: Self = Self(4);
    pub const AIM: Self = Self(5);
    pub const MENU: Self = Self(6);
    pub const INVENTORY: Self = Self(7);
    pub const fn new(slot: u8) -> Self {
        assert!(slot < 64);
        Self(slot)
    }
    pub const fn slot(self) -> u8 {
        self.0
    }
    pub const fn bit(self) -> u64 {
        1 << self.0
    }
}

/// Digital action edges survive display frames shorter than a simulation step.
/// A press and release between two ticks may both be true.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Actions {
    pub down: u64,
    pub presses: u64,
    pub releases: u64,
    /// Accumulated relative mouse motion since the previous simulation tick.
    pub mouse: Vec2,
    /// Steps of the mouse wheel, Y positive away from the user. A trackpad
    /// adds fractions of a step, one for every [`Self::SCROLL_POINTS`].
    pub scroll: Vec2,
    /// Continuous right stick, Y positive down.
    pub look: Vec2,
}
impl Actions {
    /// Distance that content moves for one step of the wheel.
    pub const SCROLL_POINTS: f32 = 40.;
    pub fn held(self, a: Action) -> bool {
        self.down & a.bit() != 0
    }
    pub fn pressed(self, a: Action) -> bool {
        self.presses & a.bit() != 0
    }
    pub fn released(self, a: Action) -> bool {
        self.releases & a.bit() != 0
    }
    pub fn press(&mut self, a: Action) {
        self.down |= a.bit();
        self.presses |= a.bit();
    }
    pub fn release(&mut self, a: Action) {
        self.down &= !a.bit();
        self.releases |= a.bit();
    }
    pub fn buffer(&mut self, new: Self) {
        self.presses |= new.presses | (new.down & !self.down);
        self.releases |= new.releases | (self.down & !new.down);
        self.down = new.down;
        if new.mouse.is_finite() {
            self.mouse += new.mouse;
        }
        if new.scroll.is_finite() {
            self.scroll += new.scroll;
        }
        self.look = if new.look.is_finite() {
            new.look.clamp_length_max(1.)
        } else {
            Vec2::ZERO
        };
    }
    pub fn finish_tick(&mut self) {
        self.presses = 0;
        self.releases = 0;
        self.mouse = Vec2::ZERO;
        self.scroll = Vec2::ZERO;
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Contact {
    Down,
    Move,
    Up,
    Cancel,
}
#[derive(Clone, Copy, Debug)]
pub struct PointerEvent {
    pub id: u64,
    pub phase: Contact,
    pub position: Vec2,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_taps_are_never_replayed_or_lost() {
        let a = Action::new(63);
        let mut input = Actions::default();
        input.buffer(Actions {
            down: a.bit(),
            mouse: Vec2::X,
            ..Default::default()
        });
        input.buffer(Actions {
            mouse: Vec2::Y,
            ..Default::default()
        });
        assert!(!input.held(a) && input.pressed(a) && input.released(a));
        assert_eq!(input.mouse, Vec2::ONE);
        input.finish_tick();
        assert_eq!(input, Actions::default());
    }
}
