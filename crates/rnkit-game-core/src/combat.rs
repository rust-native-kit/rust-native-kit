//! Fixed-tick combat primitives. A health change is resolved once in the
//! simulation. Replays and headless servers need no presentation systems.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Impact {
    Blocked,
    Hurt(u32),
    Defeated(u32),
}
#[derive(Clone, Copy, Debug)]
pub struct Vitality {
    current: u32,
    maximum: u32,
    guard: u16,
}
impl Vitality {
    pub fn new(maximum: u32) -> Self {
        Self {
            current: maximum,
            maximum,
            guard: 0,
        }
    }
    pub fn remaining(&self) -> u32 {
        self.current
    }
    pub fn maximum(&self) -> u32 {
        self.maximum
    }
    pub fn fraction(&self) -> f32 {
        self.current as f32 / self.maximum.max(1) as f32
    }
    pub fn alive(&self) -> bool {
        self.current > 0
    }
    pub fn protected(&self) -> bool {
        self.guard != 0
    }
    pub fn protect(&mut self, ticks: u16) {
        self.guard = self.guard.max(ticks);
    }
    pub fn advance(&mut self) {
        self.guard = self.guard.saturating_sub(1);
    }
    pub fn damage(&mut self, amount: u32, guard: u16) -> Impact {
        if self.protected() || amount == 0 || !self.alive() {
            return Impact::Blocked;
        }
        let lost = amount.min(self.current);
        self.current -= lost;
        self.guard = guard;
        if self.alive() {
            Impact::Hurt(lost)
        } else {
            Impact::Defeated(lost)
        }
    }
    pub fn heal(&mut self, amount: u32) -> u32 {
        if !self.alive() {
            return 0;
        }
        let before = self.current;
        self.current = self.maximum.min(before.saturating_add(amount));
        self.current - before
    }
    pub fn restore(&mut self) {
        self.current = self.maximum;
        self.guard = 0;
    }
}

/// One active attack window. Piercing attacks hit several targets, at most
/// once each. Reuse across swings without reallocating after warm-up.
#[derive(Clone, Debug)]
pub struct HitWindow<Id> {
    left: u16,
    targets: Vec<Id>,
}
impl<Id> Default for HitWindow<Id> {
    fn default() -> Self {
        Self {
            left: 0,
            targets: vec![],
        }
    }
}
impl<Id: PartialEq> HitWindow<Id> {
    pub fn start(&mut self, ticks: u16) {
        self.left = ticks;
        self.targets.clear();
    }
    pub fn active(&self) -> bool {
        self.left > 0
    }
    pub fn advance(&mut self) {
        self.left = self.left.saturating_sub(1);
    }
    pub fn register(&mut self, id: Id) -> bool {
        if !self.active() || self.targets.contains(&id) {
            return false;
        }
        self.targets.push(id);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multi_target_window_and_damage_immunity_are_independent() {
        let mut hp = Vitality::new(10);
        let mut swing = HitWindow::default();
        swing.start(2);
        assert!(swing.register(1));
        assert_eq!(hp.damage(2, 2), Impact::Hurt(2));
        swing.advance();
        hp.advance();
        assert!(swing.register(2));
        assert!(!swing.register(1));
        assert_eq!(hp.damage(9, 1), Impact::Blocked);
        swing.advance();
        hp.advance();
        assert!(!swing.register(3));
        assert_eq!(hp.damage(20, 0), Impact::Defeated(8));
        assert_eq!(hp.heal(4), 0);
        hp.restore();
        assert_eq!(hp.remaining(), 10);
    }
}
