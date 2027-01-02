use crate::sounds::{Cue as Sfx, Cues};
use crate::{
    stage,
    world::{Court, ENTRY, GATE, GUARDS},
};
use rnkit_game::{
    DT,
    bevy::{self, math::UVec2},
    combat::{HitWindow, Impact, Vitality},
    physics3d::{Motor3d, Walker},
    prelude::*,
    render::CameraPose,
    ui::Circle,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Goal {
    Seals,
    Warden,
    Gate,
    Complete,
    Fallen,
}

pub struct Fighter {
    pub motor: Motor3d,
    pub previous: Vec3,
    pub hp: Vitality,
    pub yaw: f32,
    pub old_yaw: f32,
    pub phase: f32,
    pub speed: f32,
    pub attack: u16,
    pub flash: u16,
    pub dodge: u16,
    pub charge: f32,
    pub level: u8,
    pub down: u16,
}
impl Fighter {
    fn new(p: Vec3, health: u32, yaw: f32) -> Self {
        Self {
            motor: Motor3d::new(p),
            previous: p,
            hp: Vitality::new(health),
            yaw,
            old_yaw: yaw,
            phase: 0.,
            speed: 0.,
            attack: u16::MAX,
            flash: 0,
            dodge: 0,
            charge: 0.,
            level: 1,
            down: 0,
        }
    }
    pub fn position(&self) -> Vec3 {
        self.motor.feet
    }
    pub fn forward(&self) -> Vec3 {
        vec3(-self.yaw.sin(), 0., -self.yaw.cos())
    }
    pub fn look(&mut self, toward: Vec3) {
        if toward.with_y(0.).length_squared() > 0.005 {
            let yaw = (-toward.x).atan2(-toward.z);
            let change = yaw - self.yaw;
            self.yaw += change.sin().atan2(change.cos());
            if self.yaw.abs() > std::f32::consts::TAU {
                let diff = self.yaw.signum() * std::f32::consts::TAU;
                self.yaw -= diff;
                self.old_yaw -= diff;
            }
        }
    }
    fn prepare(&mut self) {
        self.previous = self.position();
        self.old_yaw = self.yaw;
        self.hp.advance();
        self.attack = self.attack.saturating_add(1);
        self.flash = self.flash.saturating_sub(1);
        self.dodge = self.dodge.saturating_sub(1);
        if !self.hp.alive() {
            self.down = self.down.saturating_add(1);
        }
    }
    fn moved(&mut self) {
        let distance = (self.position() - self.previous).with_y(0.).length();
        self.phase += distance * 2.7;
        self.speed += (distance / DT - self.speed) * 0.26;
    }
    pub fn reset(&mut self, p: Vec3) {
        self.motor = Motor3d::new(p);
        self.previous = p;
    }
}

pub struct Sentinel {
    pub unit: Fighter,
    pub agent: Agent,
    pub boss: bool,
}
impl Sentinel {
    fn new(i: usize, p: Vec3) -> Self {
        let boss = i == GUARDS.len() - 1;
        Self {
            unit: Fighter::new(p, if boss { 18 } else { 5 }, std::f32::consts::PI),
            agent: Agent::new(p),
            boss,
        }
    }
}
#[derive(Default, Clone, Copy)]
struct Intent {
    move_to: Vec3,
    look: Vec2,
    jump: bool,
    slash: bool,
    dash: bool,
    power: bool,
    heal: bool,
    zoom: f32,
}

pub struct Quest {
    pub(crate) sounds: Cues,
    pub court: Court,
    pub hero: Fighter,
    pub enemies: Vec<Sentinel>,
    pub camera: OrbitCamera,
    pub pose: CameraPose,
    pub previous_pose: CameraPose,
    pub fx: Particles,
    pub goal: Goal,
    pub ticks: u64,
    pub seals: u32,
    pub energy: u32,
    pub flasks: u32,
    pub reward: u16,
    pub heal_time: u16,
    pub pause: bool,
    pub touch: bool,
    pub pad: TouchPad,
    pub tier: GraphicsTier,
    pub scale: Option<f32>,
    pub(crate) replay: bool,
    next: usize,
    level_target: Option<UVec2>,
    field: Option<FlowField>,
    swing: HitWindow<usize>,
    pub(crate) combo: u8,
    buffer: u8,
    pub(crate) power: bool,
    stun: u8,
    buffered_power: bool,
    pending: Intent,
    pub(crate) recovery: u8,
    last_safe: Vec3,
}

impl Default for Quest {
    fn default() -> Self {
        Self::new()
    }
}

impl Quest {
    pub fn new() -> Self {
        let court = Court::new();
        let mut camera = OrbitCamera::default();
        camera.pitch = 0.20;
        camera.distance = 4.8;
        camera.offset = vec3(0., 1.47, 0.);
        let pose = camera.follow(ENTRY, DT, |p, d, r| court.space.sweep(p, d, r));
        let game = Self {
            sounds: Cues::default(),
            court,
            hero: Fighter::new(ENTRY, 12, 0.),
            enemies: GUARDS
                .iter()
                .enumerate()
                .map(|(i, &p)| Sentinel::new(i, p))
                .collect(),
            camera,
            pose,
            previous_pose: pose,
            fx: Particles::new(320, 411),
            goal: Goal::Seals,
            ticks: 0,
            seals: 0,
            energy: 0,
            flasks: 2,
            reward: 0,
            heal_time: 0,
            pause: false,
            touch: cfg!(any(target_os = "ios", target_os = "android")),
            tier: if cfg!(any(target_os = "ios", target_os = "android")) {
                GraphicsTier::Balanced
            } else {
                GraphicsTier::High
            },
            scale: None,
            replay: false,
            next: 0,
            level_target: None,
            field: None,
            swing: HitWindow::default(),
            combo: 0,
            buffer: 0,
            power: false,
            stun: 0,
            recovery: 0,
            last_safe: ENTRY,
            buffered_power: false,
            pending: Intent::default(),
            pad: TouchPad::default(),
        };
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        let mut game = game;
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        for arg in std::env::args() {
            match arg.as_str() {
                "--replay" => game.replay = true,
                "--touch" => game.touch = true,
                "--economy" => game.tier = GraphicsTier::Economy,
                "--balanced" => game.tier = GraphicsTier::Balanced,
                "--ultra" => game.tier = GraphicsTier::Ultra,
                "--high" => game.tier = GraphicsTier::High,
                _ if arg.starts_with("--scale=") => {
                    game.scale = arg[8..]
                        .parse::<f32>()
                        .ok()
                        .filter(|v| (0.25..=1.).contains(v));
                }
                _ => {}
            }
        }
        game
    }
    #[cfg(test)]
    pub(crate) fn set_replay(&mut self, value: bool) {
        self.replay = value;
    }
    pub(crate) fn reset_on_ground(&mut self, p: Vec3) {
        self.hero.reset(p);
        self.last_safe = p;
        self.next = if p.z < -18. {
            4
        } else if p.z <= -4. {
            2
        } else if p.z < 5. {
            1
        } else {
            0
        };
        self.camera.reset();
        self.pose = self
            .camera
            .follow(p, DT, |at, d, r| self.court.space.sweep(at, d, r));
        self.previous_pose = self.pose;
    }
    pub fn actor(&self, id: usize) -> &Fighter {
        if id == 0 {
            &self.hero
        } else {
            &self.enemies[id - 1].unit
        }
    }
    pub fn hud(size: Vec2, insets: Insets) -> Option<Hud> {
        let scale = (size.y / 720.).min(size.x / 900.).min(2.25);
        Hud::new(size, insets, scale)
    }
    pub fn pause_button(h: Hud) -> Circle {
        Circle::new(h.top_right(vec2(61., 59.)), 32. * h.scale)
    }
    pub fn pad_layout(h: Hud) -> (Circle, [PadButton; 5]) {
        let s = h.scale;
        (
            Circle::new(h.bottom_left(vec2(132., 128.)), 100. * s),
            [
                PadButton::new(Action::ATTACK, h.bottom_right(vec2(117., 122.)), 67. * s),
                PadButton::new(Action::DODGE, h.bottom_right(vec2(248., 89.)), 52. * s),
                PadButton::new(Action::JUMP, h.bottom_right(vec2(85., 249.)), 49. * s),
                PadButton::new(Action::INTERACT, h.bottom_right(vec2(217., 224.)), 52. * s),
                PadButton::new(Action::INVENTORY, h.bottom_left(vec2(335., 84.)), 48. * s),
            ],
        )
    }
    fn input(&mut self, ctx: &GameContext<'_, Self>) -> Intent {
        if ctx.resumed {
            self.pad.reset();
        }
        self.touch |= ctx.pointers.iter().any(|p| p.id != u64::MAX);
        if self.touch
            && let Some(h) = Self::hud(ctx.size, ctx.insets)
        {
            let (stick, buttons) = Self::pad_layout(h);
            self.pad.update(ctx.pointers, stick, &buttons, Some(h.safe));
        }
        let pressed = |a| ctx.actions.pressed(a) || self.pad.actions.pressed(a);
        let direction = if self.pad.direction != Vec2::ZERO {
            self.pad.direction
        } else {
            ctx.input.direction
        };
        let motion = if ctx.actions.held(Action::AIM) {
            ctx.actions.mouse
        } else {
            self.pad.drag
        };
        Intent {
            move_to: self.camera.movement(direction),
            look: (motion * 0.005 + ctx.actions.look * DT * 2.6) * vec2(-1., 1.),
            jump: pressed(Action::JUMP),
            slash: pressed(Action::ATTACK)
                || ctx.actions.held(Action::ATTACK)
                || self.pad.actions.held(Action::ATTACK),
            dash: pressed(Action::DODGE),
            power: pressed(Action::INTERACT),
            heal: pressed(Action::INVENTORY),
            zoom: ctx.actions.scroll.y,
        }
    }

    fn route(&mut self) -> Intent {
        let p = self.hero.position();
        let mut i = Intent {
            heal: self.hero.hp.remaining() < 5,
            ..Default::default()
        };
        let closest = self
            .enemies
            .iter()
            .filter(|e| e.unit.hp.alive())
            .min_by(|a, b| {
                a.unit
                    .position()
                    .distance_squared(p)
                    .total_cmp(&b.unit.position().distance_squared(p))
            });
        if let Some(e) = closest
            && e.unit.position().distance(p) < 4.8
        {
            let v = (e.unit.position() - p).with_y(0.);
            i.slash = v.length() < 2.8;
            i.power = i.slash && self.energy >= 100;
            i.move_to = if v.length() > 1.8 {
                v.normalize_or_zero()
            } else {
                Vec3::ZERO
            };
            i.jump = e.unit.charge > 0.63 && self.hero.motor.grounded;
            let angle = (-v.x).atan2(-v.z) - self.camera.yaw;
            i.look.x = angle.sin().atan2(angle.cos()).clamp(-0.07, 0.07);
        } else {
            let points = [
                vec3(0., 0., 4.),
                vec3(0., 0., -3.5),
                vec3(0., 0., -13.),
                vec3(0., 0., -19.),
                GATE,
            ];
            let mut dest = points[self.next];
            if self.next + 1 < points.len() && p.z <= dest.z + 0.65 {
                self.next += 1;
                dest = points[self.next];
            }
            i.move_to = (dest - p).with_y(0.).normalize_or_zero();
            let a = self.camera.yaw;
            i.look.x = (-a.sin()).atan2(a.cos()).clamp(-0.065, 0.065);
        }
        i
    }

    fn fight(&mut self, i: Intent) -> u32 {
        let hero = &mut self.hero;
        let at = hero.position();
        let mut reward = 0;
        self.recovery = self.recovery.saturating_sub(1);
        self.swing.advance();
        self.buffer = self.buffer.saturating_sub(1);
        if i.heal && self.flasks > 0 && hero.hp.heal(6) > 0 {
            self.flasks -= 1;
            self.heal_time = 45;
            self.sounds.play(Sfx::Magic);
            sparks(&mut self.fx, at + Vec3::Y * 0.6, 1, 25);
        }
        if i.dash && self.recovery == 0 && hero.flash == 0 {
            if i.move_to.length() > 0.1 {
                hero.look(i.move_to);
            }
            self.sounds.play(Sfx::Dash);
            self.recovery = 44;
            hero.dodge = 13;
            hero.hp.protect(17);
            self.swing.start(0);
            hero.attack = u16::MAX;
            sparks(&mut self.fx, at + Vec3::Y, 0, 14);
        }
        if self.buffer == 0 {
            self.buffered_power = false;
        }
        if i.slash || i.power {
            self.buffer = 8;
            self.buffered_power |= i.power;
        }
        if self.buffer > 0 && hero.attack >= 23 && hero.dodge == 0 && hero.flash < 5 {
            self.buffer = 0;
            self.power = self.buffered_power && self.energy >= 100;
            if self.power {
                self.energy = 0;
            }
            self.combo = if hero.attack > 51 {
                1
            } else {
                self.combo % 3 + 1
            };
            hero.attack = 0;
            let closest = self
                .enemies
                .iter()
                .filter(|e| e.unit.hp.alive())
                .min_by(|a, b| {
                    a.unit
                        .position()
                        .distance_squared(at)
                        .total_cmp(&b.unit.position().distance_squared(at))
                });
            if let Some(e) = closest
                && e.unit.position().distance(at) < 3.7
            {
                hero.look(e.unit.position() - at);
            }
        }
        if hero.attack == 6 && !self.swing.active() {
            self.sounds
                .at(Sfx::Swing, 0., 0.94 + self.combo as f32 * 0.05);
            if self.power {
                self.sounds.play(Sfx::Magic);
            }
            self.swing.start(7);
            sparks(&mut self.fx, at + Vec3::Y + hero.forward(), 0, 9);
        }
        for (id, e) in self.enemies.iter_mut().enumerate() {
            if !e.unit.hp.alive() || !self.swing.active() || e.boss && self.seals < 3 {
                continue;
            }
            let v = e.unit.position() - at;
            let reach = if self.power {
                4.95
            } else if e.boss {
                3.35
            } else {
                2.82
            };
            if v.length() > reach
                || v.y.abs() > 2.0
                || (!self.power && hero.forward().dot(v.with_y(0.).normalize_or_zero()) < 0.04)
            {
                continue;
            }
            if self.court.space.ray(at + Vec3::Y, v).is_some() || !self.swing.register(id) {
                continue;
            }
            let damage = if self.power {
                6
            } else if self.combo == 3 {
                3
            } else {
                1
            } + u32::from(hero.level - 1);
            let impact = e.unit.hp.damage(damage, 0);
            if impact == Impact::Blocked {
                continue;
            }
            let right = (self.pose.target - self.pose.eye)
                .cross(Vec3::Y)
                .normalize_or_zero();
            self.sounds.at(
                Sfx::Hit,
                v.dot(right) / 5.,
                if self.power || self.combo == 3 {
                    0.65
                } else {
                    0.95
                },
            );
            e.unit.flash = 8;
            self.stun = if self.power { 5 } else { 2 };
            if !self.power {
                self.energy = (self.energy + 18).min(100);
            }
            sparks(
                &mut self.fx,
                e.unit.position() + Vec3::Y,
                0,
                if self.power { 55 } else { 17 },
            );
            if !e.unit.hp.alive() {
                e.agent.defeat();
                sparks(&mut self.fx, e.unit.position() + Vec3::Y, 2, 46);
                if !e.boss {
                    self.seals += 1;
                    reward += 1;
                    if self.seals == 2 {
                        hero.level = 2;
                        hero.hp.heal(4);
                    }
                }
                self.sounds.play(Sfx::Pickup);
                self.reward = 115;
            } else if !e.boss || self.power || self.combo == 3 {
                e.agent.interrupt(10);
            }
        }
        reward
    }
    fn enemies_act(&mut self) {
        let player = self.hero.position();
        let cell = self.court.cell(player);
        if self.level_target != cell {
            self.level_target = cell;
            self.field = cell.and_then(|c| FlowField::build(&self.court.grid, c));
        }
        let mut push = [Vec3::ZERO; GUARDS.len()];
        for (a, unit) in self.enemies.iter().enumerate() {
            if !unit.unit.hp.alive() {
                continue;
            }
            for (b, other) in self.enemies.iter().enumerate().skip(a + 1) {
                if other.unit.hp.alive() {
                    let delta = (unit.unit.position() - other.unit.position()).with_y(0.);
                    if delta.length() < 1.5 {
                        let apart = delta.normalize_or_zero() * (1.5 - delta.length());
                        push[a] += apart;
                        push[b] -= apart;
                    }
                }
            }
        }
        for (index, enemy) in self.enemies.iter_mut().enumerate() {
            let boss = enemy.boss;
            let actor = &mut enemy.unit;
            if !actor.hp.alive() {
                continue;
            }
            let at = actor.position();
            let enraged = actor.hp.fraction() <= 0.5;
            let tune = if boss {
                Tactics {
                    notice: 10.,
                    leash: 12.,
                    reach: 2.64,
                    windup: if enraged { 21 } else { 35 },
                    strike: 11,
                    recover: if enraged { 26 } else { 36 },
                    memory: 90,
                }
            } else {
                Tactics {
                    notice: 6.7,
                    leash: 9.,
                    reach: 1.88,
                    windup: 24,
                    strike: 9,
                    recover: 39,
                    memory: 72,
                }
            };
            let delta = player - at;
            let sight =
                delta.length() < tune.notice && self.court.space.ray(at + Vec3::Y, delta).is_none();
            let winding = enemy.agent.state() == Behavior::Windup;
            let intent = enemy.agent.step(at, sight.then_some(player), &tune);
            if intent.state == Behavior::Windup && !winding {
                let right = (self.pose.target - self.pose.eye)
                    .cross(Vec3::Y)
                    .normalize_or_zero();
                self.sounds.at(
                    Sfx::Warning,
                    -delta.dot(right) / 4.,
                    36. / tune.windup as f32,
                );
            }
            actor.charge = if intent.state == Behavior::Windup {
                1. - intent.remaining as f32 / tune.windup as f32
            } else {
                0.
            };
            if intent.state != Behavior::Idle {
                actor.look(intent.facing);
            }
            if intent.state == Behavior::Windup && intent.remaining == 6 {
                actor.attack = 0;
            }
            let mut movement = Vec3::ZERO;
            if let Some(goal) = intent.destination {
                let mut target = goal;
                if intent.state == Behavior::Pursue
                    && delta.length() > 2.4
                    && let Some(c) = self.court.cell(at)
                    && let Some(next) = self
                        .field
                        .as_ref()
                        .and_then(|f| f.next(&self.court.grid, c))
                {
                    target = Court::point(next);
                }
                movement = (target - at).with_y(0.).normalize_or_zero();
                actor.look(movement);
            }
            if delta.length() < 1.12 {
                movement -= delta.with_y(0.).normalize_or_zero();
            }
            let walk = Walker {
                speed: if boss { 2.8 } else { 2.55 },
                ..Default::default()
            };
            actor.motor.step(
                &self.court.space,
                &walk,
                (movement + push[index]).clamp_length_max(1.),
                false,
                DT,
            );
            actor.moved();
            if actor.position().y < -3. {
                actor.reset(GUARDS[index]);
            }
            if intent.attack {
                sparks(&mut self.fx, at + Vec3::Y + actor.forward() * 1.4, 3, 13);
                if delta.length() <= tune.reach + 0.5
                    && delta.y < 0.94
                    && sight
                    && actor.forward().dot(delta.with_y(0.).normalize_or_zero()) > 0.26
                {
                    let hit = self.hero.hp.damage(if boss { 3 } else { 1 }, 33);
                    if hit != Impact::Blocked {
                        self.sounds.at(Sfx::Hurt, 0., 0.68);
                        self.hero.flash = 10;
                        self.hero.motor.impulse(actor.forward() * 5. + Vec3::Y * 2.);
                        self.stun = 4;
                        sparks(&mut self.fx, player + Vec3::Y, 3, 22);
                    }
                }
            }
        }
    }

    fn simulate(&mut self, mut i: Intent) -> u32 {
        self.previous_pose = self.pose;
        self.hero.old_yaw = self.hero.yaw;
        self.hero.previous = self.hero.position();
        for e in &mut self.enemies {
            e.unit.old_yaw = e.unit.yaw;
            e.unit.previous = e.unit.position();
        }
        i.jump |= self.pending.jump;
        i.heal |= self.pending.heal;
        i.dash |= self.pending.dash;
        i.slash |= self.pending.slash;
        i.power |= self.pending.power;
        i.look += self.pending.look;
        i.zoom += self.pending.zoom;
        if self.stun > 0 {
            self.stun -= 1;
            self.pending = i;
            return 0;
        }
        self.pending = Intent::default();
        self.ticks += 1;
        self.hero.prepare();
        for enemy in &mut self.enemies {
            enemy.unit.prepare();
        }
        self.reward = self.reward.saturating_sub(1);
        self.heal_time = self.heal_time.saturating_sub(1);
        self.fx.advance(DT);
        self.camera.turn(i.look);
        self.camera.pitch = self.camera.pitch.clamp(-0.05, 1.12);
        self.camera.distance =
            (self.camera.distance - i.zoom.clamp(-2., 2.) * 0.28).clamp(2.65, 7.5);
        let reward = self.fight(i);
        let mut walk = Walker::default();
        let hero = &mut self.hero;
        let mut movement = i.move_to;
        if hero.dodge > 0 {
            walk.speed = 11.5;
            walk.acceleration = 108.;
            movement = hero.forward();
        } else if hero.attack < 16 {
            walk.speed = 1.9;
            if hero.attack < 6 {
                movement = hero.forward();
            }
        } else if movement.length_squared() > 0.01 {
            hero.look(movement);
        }
        if hero.flash > 6 {
            movement = Vec3::ZERO;
        }
        hero.motor.step(
            &self.court.space,
            &walk,
            movement,
            i.jump && hero.dodge == 0,
            DT,
        );
        hero.moved();
        if hero.motor.grounded && hero.position().y >= -0.12 && hero.position().x.abs() < 2.4 {
            self.last_safe = hero.position();
        }
        let warped = hero.position().y < -3.;
        if warped {
            hero.hp.damage(2, 0);
            hero.reset(self.last_safe);
            self.camera.reset();
        }
        self.enemies_act();
        self.goal = if !self.hero.hp.alive() {
            Goal::Fallen
        } else if self.seals < 3 {
            Goal::Seals
        } else if self.enemies.last().unwrap().unit.hp.alive() {
            Goal::Warden
        } else if self.hero.position().distance(GATE) < 1.6 {
            Goal::Complete
        } else {
            Goal::Gate
        };
        self.pose = self.camera.follow(self.hero.position(), DT, |p, d, r| {
            self.court.space.sweep(p, d, r)
        });
        if warped {
            self.previous_pose = self.pose;
        }
        reward
    }
}

fn sparks(fx: &mut Particles, at: Vec3, kind: u16, count: usize) {
    fx.burst(count, |r| {
        let mut p = Particle::new(kind, at, r.range(0.24, 0.79));
        p.size = r.range(0.012, 0.046);
        p.velocity = r.direction3() * r.range(0.7, 4.8) + Vec3::Y * 1.8;
        p.drag = 1.88;
        p.acceleration = Vec3::NEG_Y * if kind == 1 { 0.4 } else { 6.8 };
        p
    });
}

#[derive(Clone, Copy, Debug)]
pub enum Progress {
    Shard(u32),
    Finished,
    Lost,
}
impl GameScene for Quest {
    type Command = ();
    type Event = Progress;
    const OVERLAY: bool = true;
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        let end = matches!(self.goal, Goal::Complete | Goal::Fallen);
        if ctx.input.reset
            || ctx.commands.next().is_some()
            || (end && (!ctx.taps.is_empty() || ctx.actions.pressed(Action::JUMP)))
        {
            *self = Self::new();
            return;
        }
        let pause_touch = self.touch
            && Self::hud(ctx.size, ctx.insets).is_some_and(|h| {
                ctx.pointers
                    .iter()
                    .any(|p| p.phase == Contact::Down && Self::pause_button(h).contains(p.position))
            });
        if !end && (ctx.actions.pressed(Action::MENU) || pause_touch) {
            self.pause = !self.pause;
            self.pad.reset();
            self.pending = Intent::default();
            self.previous_pose = self.pose;
            return;
        }
        if self.pause || end {
            return;
        }
        let intent = if self.replay {
            self.route()
        } else {
            self.input(ctx)
        };
        if self.simulate(intent) > 0 {
            ctx.emit(Progress::Shard(self.seals));
        }
        if self.goal == Goal::Complete {
            self.sounds.play(Sfx::Finish);
            ctx.emit(Progress::Finished);
        }
        if self.goal == Goal::Fallen {
            ctx.emit(Progress::Lost);
        }
    }
    fn install(app: &mut bevy::app::App) {
        stage::install(app);
    }
    fn present(&self, draw: &mut Draw2D, frame: FrameTime) {
        stage::interface(self, draw, frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pillars_block_hits_and_rolling_keeps_the_player_safe() {
        let mut q = Quest::new();
        let x = 2.55 * 1.15;
        q.hero.reset(vec3(x, 0., 12.));
        q.enemies[0].unit.reset(vec3(x, 0., 10.));
        q.hero.attack = 5;
        q.hero.prepare();
        q.fight(Intent::default());
        assert_eq!(q.enemies[0].unit.hp.remaining(), 5);
        q.enemies[0].unit.reset(vec3(0., 0., 10.));
        q.hero.reset(vec3(0., 0., 12.));
        for _ in 0..2 {
            q.hero.prepare();
            q.fight(Intent::default());
        }
        assert_eq!(q.enemies[0].unit.hp.remaining(), 4);
        q.fight(Intent {
            dash: true,
            ..Default::default()
        });
        assert_eq!(q.hero.hp.damage(5, 1), Impact::Blocked);
        for _ in 0..17 {
            q.hero.prepare();
        }
        assert_eq!(q.hero.hp.damage(5, 1), Impact::Hurt(5));
    }
    #[test]
    fn replay_walks_the_bridge_ramp_and_stairs_then_completes_the_quest() {
        let mut q = Quest::new();
        q.replay = true;
        let mut session = SceneRunner::new(q).session();
        let mut high = 0_f32;
        for i in 0..60 * 80 {
            session.step(Input::default());
            let g = &session.game.scene;
            assert!(
                g.pose.eye.is_finite()
                    && g.pose.target.is_finite()
                    && g.hero.position().is_finite()
            );
            high = high.max(g.hero.position().y);
            if i % 300 == 0 {
                eprintln!(
                    "t={} feet {:.2?}, {} hp, target {}, seals {}, guards {:?}",
                    i / 60,
                    g.hero.position(),
                    g.hero.hp.remaining(),
                    g.next,
                    g.seals,
                    g.enemies
                        .iter()
                        .map(|e| e.unit.hp.remaining())
                        .collect::<Vec<_>>()
                );
            }
            if matches!(g.goal, Goal::Complete | Goal::Fallen) {
                break;
            }
        }
        let g = &session.game.scene;
        assert_eq!(
            g.goal,
            Goal::Complete,
            "feet {:?}, hp {}",
            g.hero.position(),
            g.hero.hp.remaining()
        );
        assert_eq!((g.seals, g.hero.level), (3, 2));
        assert!(high >= 3.58);
    }
}
