use rnkit_game::{DT, combat::Vitality, prelude::*};
pub struct Foe {
    pub at: Vec2,
    pub previous: Vec2,
    pub home: Vec2,
    pub boss: bool,
    pub hp: Vitality,
    pub ai: Agent,
    pub facing: f32,
    pub flash: u8,
    pub charge: f32,
}
impl Foe {
    pub fn new(at: Vec2, boss: bool) -> Self {
        Self {
            at,
            previous: at,
            home: at,
            boss,
            hp: Vitality::new(if boss { 13 } else { 2 }),
            ai: Agent::new(at.extend(0.)),
            facing: -1.,
            flash: 0,
            charge: 0.,
        }
    }
    pub fn hurtbox(&self) -> Rect {
        if self.boss {
            Rect::from_center_size(self.at - vec2(0., 107.), vec2(174., 218.))
        } else {
            Rect::from_center_size(self.at, vec2(80., 80.))
        }
    }
    pub fn update(&mut self, p: Vec2, t: f32) -> Option<Rect> {
        self.previous = self.at;
        self.hp.advance();
        self.flash = self.flash.saturating_sub(1);
        let phase = self.hp.fraction() < 0.46;
        let tune = if self.boss {
            Tactics {
                notice: 740.,
                leash: 810.,
                reach: 206.,
                windup: if phase { 18 } else { 32 },
                strike: 11,
                recover: if phase { 28 } else { 48 },
                memory: 40,
            }
        } else {
            Tactics {
                notice: 320.,
                leash: 470.,
                reach: 99.,
                windup: 19,
                strike: 7,
                recover: 36,
                memory: 24,
            }
        };
        let target = if self.boss {
            vec2(p.x, self.at.y)
        } else {
            p - vec2(0., 72.)
        };
        let intent = self
            .ai
            .step(self.at.extend(0.), Some(target.extend(0.)), &tune);
        if intent.facing.x.abs() > 0.001 {
            self.facing = intent.facing.x.signum();
        }
        self.charge = if intent.state == Behavior::Windup {
            1. - intent.remaining as f32 / tune.windup as f32
        } else {
            0.
        };
        if let Some(d) = intent.destination {
            let speed = if self.boss {
                if phase { 215. } else { 134. }
            } else {
                147.
            };
            self.at += (d.truncate() - self.at).clamp_length_max(speed * DT);
        } else if intent.state == Behavior::Idle {
            self.facing = if self.at.x > p.x { -1. } else { 1. };
        }
        if !self.boss && intent.state == Behavior::Idle {
            self.at.y = self.home.y + (t * 2.5 + self.at.x * 0.016).sin() * 18.;
        }
        if self.boss {
            self.at.x = self.at.x.clamp(3490., 4700.);
            self.at.y = self.home.y;
        }
        intent.attack.then(|| {
            if self.boss {
                Rect::from_center_size(self.at + vec2(self.facing * 134., -109.), vec2(266., 176.))
            } else {
                Rect::from_center_size(self.at + Vec2::X * self.facing * 45., Vec2::splat(124.))
            }
        })
    }
}
