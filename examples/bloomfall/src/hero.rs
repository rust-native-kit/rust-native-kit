use rnkit_game::{
    DT,
    animation::Frame,
    combat::{HitWindow, Vitality},
    physics2d::{Motor2d, Movement2d, Platform, Platformer},
    prelude::*,
};
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Move {
    Idle,
    Run,
    Rise,
    Land,
    Evade,
    Attack,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Foot,
    Blade,
}
pub struct Hero {
    pub body: Motor2d,
    pub previous: Vec2,
    pub hp: Vitality,
    pub anim: Animator<Move>,
    pub swing: HitWindow<usize>,
    pub combo: u8,
    pub flash: u16,
    pub sword_age: u8,
    pub blade_dir: f32,
    pub tune: Platformer,
    tracks: [Sequence<Cue>; 6],
    combo_left: u8,
    attack_buffer: u8,
    land: u8,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Control {
    pub axis: f32,
    pub jump: bool,
    pub release: bool,
    pub attack: bool,
    pub dash: bool,
    pub drop: bool,
}
impl Hero {
    pub fn new(p: Vec2) -> Self {
        use Cue::*;
        let f = Frame::new;
        let pose = |i| Sequence::new([f(i, 1)]).unwrap().repeat();
        Self {
            body: Motor2d::new(p, vec2(48., 107.)),
            previous: p,
            anim: Animator::new(Move::Idle),
            hp: Vitality::new(6),
            swing: HitWindow::default(),
            combo: 0,
            combo_left: 0,
            flash: 0,
            land: 0,
            sword_age: 255,
            attack_buffer: 0,
            blade_dir: 1.,
            tune: Platformer {
                speed: 385.,
                air_jumps: 1,
                jump_height: 159.,
                time_to_apex: 0.37,
                dash_speed: 980.,
                dash_time: 0.145,
                dash_cooldown: 0.6,
                ..Default::default()
            },
            tracks: [
                pose(4),
                Sequence::new([f(0, 5).signal(Foot), f(1, 4), f(2, 5).signal(Foot), f(3, 4)])
                    .unwrap()
                    .repeat(),
                pose(5),
                pose(7),
                pose(7),
                Sequence::new([f(7, 3), f(6, 8).signal(Blade), f(7, 3), f(4, 4)]).unwrap(),
            ],
        }
    }
    pub fn teleport(&mut self, p: Vec2) {
        self.body = Motor2d::new(p, self.body.size);
        self.previous = p;
        self.anim.restart(Move::Idle, 0);
        self.swing.start(0);
        self.sword_age = 255;
        self.flash = 0;
        self.attack_buffer = 0;
        self.land = 0;
        self.combo_left = 0;
    }
    pub fn swing_rect(&self) -> Rect {
        Rect::from_center_size(
            self.body.feet + vec2(self.blade_dir * 88., -82.),
            vec2(206., 168.),
        )
    }
    pub fn update(&mut self, c: Control, surfaces: &[Platform]) -> (Option<Cue>, bool, bool) {
        self.previous = self.body.feet;
        self.hp.advance();
        self.swing.advance();
        self.flash = self.flash.saturating_sub(1);
        self.sword_age = self.sword_age.saturating_add(1);
        self.land = self.land.saturating_sub(1);
        self.combo_left = self.combo_left.saturating_sub(1);
        self.attack_buffer = self.attack_buffer.saturating_sub(1);
        if c.attack {
            self.attack_buffer = 9;
        }
        let hitstun = self.flash > 12;
        let m = self.body.step(
            Movement2d {
                horizontal: if hitstun { 0. } else { c.axis },
                jump: c.jump && !hitstun,
                released: c.release,
                dash: c.dash && !hitstun,
                drop: c.drop,
            },
            &self.tune,
            surfaces,
            DT,
        );
        if m.landed && m.impact_speed > 200. {
            self.land = 3;
        }
        if m.dashed {
            self.hp.protect(11);
        }
        let attacking = self.anim.state() == Move::Attack && !self.anim.finished();
        if self.attack_buffer > 0 && !attacking && !self.body.dashing() && !hitstun {
            self.combo = if self.combo_left > 0 {
                self.combo % 3 + 1
            } else {
                1
            };
            self.combo_left = 40;
            self.blade_dir = self.body.facing;
            self.attack_buffer = 0;
            self.anim.restart(Move::Attack, 0);
        } else if self.body.dashing() || hitstun {
            self.anim.play(Move::Evade, 0);
            self.swing.start(0);
        } else if !attacking {
            self.anim.play(
                if !self.body.grounded() {
                    Move::Rise
                } else if self.land > 0 {
                    Move::Land
                } else if self.body.velocity.x.abs() > 30. {
                    Move::Run
                } else {
                    Move::Idle
                },
                0,
            );
        }
        let sample = self.anim.advance(&self.tracks[self.anim.state() as usize]);
        if sample.signal == Some(&Cue::Blade) {
            self.swing.start(7);
            self.sword_age = 0;
        }
        (sample.signal.copied(), m.jumped || m.landed, m.dashed)
    }
}
