//! Bloomfall — an action platformer using only the public RNKit Game API.
use rnkit_game::{DT, bevy, combat::Impact, prelude::*, ui::Circle};
mod checkpoint;
mod foe;
mod hero;
mod level;
mod paint;
use foe::Foe;
use hero::{Control, Cue, Hero};
use level::Level;
use sounds::Cue as Sfx;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Playing,
    Victory,
    Fallen,
}
#[derive(Clone, Copy, Debug)]
pub enum Command {
    Restart,
    Resume,
    Suspend,
}
#[derive(Clone, Copy, Debug)]
pub enum Event {
    Collected(usize),
    Checkpoint(usize),
    Cleared(u64),
    Fell,
}

pub struct Bloomfall {
    sounds: sounds::Cues,
    level: Level,
    player: Hero,
    pad: TouchPad,
    fx: Particles,
    camera: Follow2d,
    last_camera: Vec2,
    age: u64,
    elapsed: u64,
    collected: usize,
    checkpoint: usize,
    stop: u8,
    notice: u8,
    state: Outcome,
    paused: bool,
    replay: bool,
    touch: bool,
}
impl Default for Bloomfall {
    fn default() -> Self {
        let level = Level::read();
        let player = Hero::new(level.start);
        let mut camera = Follow2d::new(vec2(595., 360.));
        camera.offset = vec2(190., -160.);
        camera.lead = vec2(0.145, 0.);
        camera.half_life = 0.105;
        camera.dead_zone = vec2(45., 180.);
        camera.limits = Some(Rect::from_corners(vec2(-60., -560.), vec2(4950., 1060.)));
        Self {
            level,
            player,
            pad: TouchPad::default(),
            fx: Particles::new(320, 143),
            last_camera: camera.center,
            camera,
            age: 0,
            sounds: sounds::Cues::default(),
            elapsed: 0,
            collected: 0,
            checkpoint: 0,
            stop: 0,
            notice: 0,
            state: Outcome::Playing,
            paused: false,
            replay: false,
            touch: cfg!(any(target_os = "ios", target_os = "android")),
        }
    }
}
fn intersects(a: Rect, b: Rect) -> bool {
    a.max.cmpgt(b.min).all() && b.max.cmpgt(a.min).all()
}
fn spark(fx: &mut Particles, p: Vec2, kind: u16, n: usize) {
    fx.burst(n, |r| {
        let mut e = Particle::new(kind, p.extend(0.), r.range(0.22, 0.64));
        let speed = if kind == 0 {
            r.range(20., 104.)
        } else {
            r.range(90., 396.)
        };
        e.velocity = r.direction2() * speed;
        if kind == 0 {
            e.velocity.y = -e.velocity.y.abs();
        }
        e.acceleration = Vec3::Y * if kind == 0 { -16. } else { 378. };
        e.drag = 1.9;
        e.angle = r.range(0., std::f32::consts::TAU);
        e.spin = r.range(-5., 5.);
        e.size = r.range(1.3, 4.3);
        e
    });
}

impl Bloomfall {
    pub fn outcome(&self) -> Outcome {
        self.state
    }
    pub fn score(&self) -> usize {
        self.collected
    }
    pub fn elapsed_ticks(&self) -> u64 {
        self.elapsed
    }
    pub fn position(&self) -> Vec2 {
        self.player.body.feet
    }
    pub fn replay() -> Self {
        Self {
            replay: true,
            ..Self::default()
        }
    }
    fn restart(&mut self) {
        let (replay, touch) = (self.replay, self.touch);
        *self = Self {
            replay,
            touch,
            ..Self::default()
        };
    }
    fn revive(&mut self) {
        let p = if self.checkpoint == 0 {
            self.level.start
        } else {
            self.level.shrines[self.checkpoint - 1]
        };
        self.player.teleport(p);
        self.player.hp.protect(90);
        self.camera.center = p + self.camera.offset;
        self.last_camera = self.camera.center;
        self.fx.clear();
    }
    fn hud(size: Vec2, insets: Insets) -> Option<Hud> {
        let scale = (size.y / 720.).min(size.x / 980.).clamp(0.48, 2.);
        Hud::new(size, insets, scale)
    }
    fn pause_button(h: Hud) -> Circle {
        Circle::new(h.top_right(vec2(61., 61.)), (34. * h.scale).max(22.))
    }
    fn pad_layout(h: Hud) -> (Circle, [PadButton; 3]) {
        let s = h.scale;
        (
            Circle::new(h.bottom_left(vec2(132., 128.)), 105. * s),
            [
                PadButton::new(Action::ATTACK, h.bottom_right(vec2(110., 117.)), 69. * s),
                PadButton::new(Action::JUMP, h.bottom_right(vec2(244., 88.)), 55. * s),
                PadButton::new(Action::DODGE, h.bottom_right(vec2(91., 254.)), 50. * s),
            ],
        )
    }
    fn control(&mut self, ctx: &GameContext<'_, Self>) -> Control {
        if ctx.resumed {
            self.pad.reset();
        }
        if let Some(h) = Self::hud(ctx.size, ctx.insets) {
            let (stick, buttons) = Self::pad_layout(h);
            self.pad.update(ctx.pointers, stick, &buttons, None);
            if ctx.pointers.iter().any(|p| p.id != u64::MAX) {
                self.touch = true;
            }
        }
        let pressed = |a| ctx.actions.pressed(a) || self.pad.actions.pressed(a);
        let jump = pressed(Action::JUMP);
        let drop = ctx.input.direction.y > 0.64 && jump;
        Control {
            axis: if self.pad.direction.x.abs() > 0.1 {
                self.pad.direction.x
            } else {
                ctx.input.direction.x
            },
            jump: jump && !drop,
            attack: pressed(Action::ATTACK) || ctx.actions.held(Action::ATTACK),
            release: ctx.actions.released(Action::JUMP) || self.pad.actions.released(Action::JUMP),
            dash: pressed(Action::DODGE),
            drop,
        }
    }
    /// QA uses the same controls and cooldowns as a player. No teleporting,
    /// forced contacts, boosted damage or skipped enemies.
    fn route(&self) -> Control {
        let player = &self.player;
        let p = player.body.feet;
        let edge = self
            .level
            .surfaces
            .iter()
            .find(|s| Some(s.id) == player.body.ground)
            .is_some_and(|s| s.bounds.max.x - p.x < 75.);
        let in_air = !player.body.grounded() && player.body.velocity.y > 25. && p.y < 450.;
        let mut control = Control {
            axis: 1.,
            jump: edge || in_air,
            ..Default::default()
        };
        if let Some(foe) = self.level.foes.iter().find(|f| {
            f.hp.alive()
                && (f.at.x - p.x).abs() < if f.boss { 260. } else { 185. }
                && (f.at.y - p.y).abs() < 214.
        }) {
            let distance = foe.at.x - p.x;
            if distance * player.body.facing < 0. {
                control.axis = distance.signum();
            } else if distance.abs() < if foe.boss { 132. } else { 90. } {
                control.axis = 0.;
            }
            control.attack = true;
            if foe.charge > 0.7 && foe.boss {
                control.jump = true;
            }
        }
        control
    }
    fn simulate(&mut self, control: Control, mut emit: impl FnMut(Event)) {
        if self.state != Outcome::Playing || self.paused {
            return;
        }
        self.elapsed += 1;
        self.last_camera = self.camera.center;
        if self.stop > 0 {
            self.stop -= 1;
            self.player.previous = self.player.body.feet;
            for foe in &mut self.level.foes {
                foe.previous = foe.at;
            }
            return;
        }
        self.age += 1;
        self.notice = self.notice.saturating_sub(1);
        let t = self.age as f32 * DT;
        self.level.update(t, DT);
        self.fx.advance(DT);
        let (cue, puff, dashed) = self.player.update(control, &self.level.surfaces);
        let player = &mut self.player;
        player.body.feet.x = player.body.feet.x.clamp(16., self.level.end.x + 60.);
        let p = player.body.feet;
        if puff || cue == Some(Cue::Foot) {
            spark(&mut self.fx, p, 0, if puff { 13 } else { 3 });
        }
        if dashed {
            self.sounds.play(Sfx::Dash);
            spark(&mut self.fx, p - Vec2::Y * 45., 1, 17);
        }
        if cue == Some(Cue::Blade) {
            self.sounds.at(
                Sfx::Swing,
                player.blade_dir * 0.18,
                0.95 + player.combo as f32 * 0.063,
            );
            spark(&mut self.fx, p + vec2(player.blade_dir * 85., -72.), 1, 9);
        }
        for (q, taken) in &mut self.level.pickups {
            if !*taken && (p - vec2(0., 64.)).distance_squared(*q) < 72_f32.powi(2) {
                *taken = true;
                self.collected += 1;
                self.sounds.at(
                    Sfx::Pickup,
                    (q.x - p.x) / 200.,
                    1. + (self.collected % 5) as f32 * 0.043,
                );
                emit(Event::Collected(self.collected));
                spark(&mut self.fx, *q, 2, 18);
                if self.collected.is_multiple_of(5) {
                    player.hp.heal(1);
                }
            }
        }
        for (i, &q) in self.level.shrines.iter().enumerate() {
            if i >= self.checkpoint && p.x >= q.x - 40. && p.y <= q.y + 40. {
                self.checkpoint = i + 1;
                self.notice = 105;
                player.hp.restore();
                self.sounds.play(Sfx::Magic);
                spark(&mut self.fx, q - Vec2::Y * 85., 2, 32);
                emit(Event::Checkpoint(self.checkpoint));
            }
        }
        let mut cleared = true;
        for (id, foe) in self.level.foes.iter_mut().enumerate() {
            if !foe.hp.alive() {
                continue;
            }
            if player.swing.active()
                && intersects(player.swing_rect(), foe.hurtbox())
                && player.swing.register(id)
            {
                let critical = player.combo == 3;
                let impact = foe.hp.damage(if critical { 2 } else { 1 }, 0);
                foe.flash = 8;
                self.sounds.at(
                    Sfx::Hit,
                    (foe.at.x - p.x) / 440.,
                    if critical { 0.76 } else { 1.02 },
                );
                let dead = matches!(impact, Impact::Defeated(_));
                if dead {
                    foe.ai.defeat();
                } else if !foe.boss || critical {
                    foe.ai.interrupt(if foe.boss { 8 } else { 17 });
                }
                let power = if critical || dead { 9. } else { 4. };
                self.camera.kick(vec2(power, power * 0.65));
                self.stop = if dead || critical { 4 } else { 2 };
                spark(
                    &mut self.fx,
                    foe.hurtbox().center(),
                    if dead { 2 } else { 1 },
                    if dead { 54 } else { 23 },
                );
                if dead {
                    continue;
                }
            }
            if foe.boss {
                cleared = false;
            }
            let winding = foe.ai.state() == Behavior::Windup;
            let damage = foe.update(p, t);
            if foe.boss && !winding && foe.ai.state() == Behavior::Windup {
                self.sounds.at(
                    Sfx::Warning,
                    (foe.at.x - p.x) / 550.,
                    if foe.hp.fraction() < 0.46 { 2.0 } else { 1.22 },
                );
            }
            if let Some(hit) = damage
                && intersects(hit, player.body.bounds())
            {
                let result = player.hp.damage(if foe.boss { 2 } else { 1 }, 63);
                if result != Impact::Blocked {
                    self.sounds.at(Sfx::Hurt, 0., 0.72);
                    player.flash = 20;
                    player.body.impulse(vec2(foe.facing * 380., -315.));
                    self.camera.kick(vec2(10., 7.));
                    self.stop = 4;
                    spark(&mut self.fx, p - Vec2::Y * 64., 3, 30);
                }
            }
        }
        if p.y > 830. {
            player.hp.advance();
            if !player.hp.protected() {
                player.hp.damage(1, 0);
            }
            if player.hp.alive() {
                self.revive();
            }
        }
        if !self.player.hp.alive() {
            self.state = Outcome::Fallen;
            emit(Event::Fell);
        } else if cleared && p.distance_squared(self.level.end) < 128_f32.powi(2) {
            self.state = Outcome::Victory;
            self.sounds.play(Sfx::Finish);
            emit(Event::Cleared(self.elapsed));
        }
        self.camera.follow(
            self.player.body.feet,
            self.player.body.velocity * vec2(1., 0.),
            DT,
        );
        // Preserve the landing zone during a double jump. Raise the camera
        // further only when the hero would otherwise leave through the top.
        let high = (self.player.body.feet.y + 194.).min(284.);
        self.camera.center.y = self.camera.center.y.clamp(high, 412.);
    }
}

impl GameScene for Bloomfall {
    type Event = Event;
    type Command = Command;
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        for cmd in ctx.commands.by_ref() {
            match cmd {
                Command::Restart => self.restart(),
                Command::Resume => self.paused = false,
                Command::Suspend => self.paused = true,
            }
        }
        if ctx.input.reset {
            self.restart();
            return;
        }

        if self.state != Outcome::Playing {
            if !ctx.taps.is_empty() || ctx.actions.pressed(Action::JUMP) {
                self.restart();
            }
            return;
        }
        self.touch |= ctx.pointers.iter().any(|p| p.id != u64::MAX);
        let menu = self.touch
            && Self::hud(ctx.size, ctx.insets).is_some_and(|h| {
                ctx.pointers.iter().any(|p| {
                    p.phase == Contact::Down
                        && (self.paused || Self::pause_button(h).contains(p.position))
                })
            });
        if menu || ctx.actions.pressed(Action::MENU) {
            self.paused = !self.paused;
            self.pad.reset();
            return;
        }
        if self.paused {
            return;
        }
        let controls = if self.replay {
            self.route()
        } else {
            self.control(ctx)
        };
        self.simulate(controls, |e| ctx.emit(e));
    }
    fn present(&self, draw: &mut Draw2D, frame: FrameTime) {
        self.paint(draw, frame);
    }
}

#[path = "../../sounds/mod.rs"]
mod sounds;
#[cfg(feature = "audio")]
impl sounds::SoundScene for Bloomfall {
    fn sounds(&mut self) -> (&mut sounds::Cues, bool) {
        (&mut self.sounds, self.paused)
    }
}
fn load_art(app: &mut bevy::app::App) -> std::io::Result<()> {
    use rnkit_game::{assets::Bundle, streaming};
    const KEYS: &[&str] = &[
        "valley", "blossom", "terrace", "guardian", "enemy", "relics",
    ];
    fn packed<R: std::io::Read + std::io::Seek + Send + 'static>(
        app: &mut bevy::app::App,
        mut pack: Bundle<R>,
    ) -> std::io::Result<()> {
        #[cfg(feature = "audio")]
        match pack.load("theme") {
            Ok(music) => {
                if let Err(e) = sounds::install::<Bloomfall>(app, music.bytes.into()) {
                    eprintln!("Audio disabled ({e})");
                }
            }
            Err(e) => eprintln!("Missing theme ({e})"),
        }
        streaming::images(app, pack, KEYS, Default::default())
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    if let Some(path) = std::env::args().find_map(|v| v.strip_prefix("--pack=").map(str::to_owned))
    {
        return packed(app, Bundle::open(path)?);
    }
    #[cfg(feature = "packaged")]
    {
        let data = include_bytes!(env!(
            "BLOOMFALL_PACK",
            "provide the absolute path of a compiled .rnp package"
        ));
        packed(app, Bundle::from_bytes(data)?)?;
    }
    #[cfg(all(not(feature = "packaged"), feature = "audio"))]
    if let Err(e) =
        sounds::install::<Bloomfall>(app, (&include_bytes!("../assets/silk.ogg")[..]).into())
    {
        eprintln!("Audio disabled ({e})");
    }
    Ok(())
}
pub fn run() -> bevy::app::AppExit {
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    let profile = rnkit_game::Capture::from_args("Bloomfall");
    #[cfg(any(target_os = "ios", target_os = "android"))]
    let profile = if cfg!(feature = "qa-replay") {
        rnkit_game::Capture::mobile("Bloomfall")
    } else {
        None
    };
    let mut game = Bloomfall::default();
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        game.replay = std::env::args().any(|v| v == "--replay");
        game.touch = std::env::args().any(|v| v == "--touch");
    }
    let splash = cfg!(any(target_os = "ios", target_os = "android"))
        || std::env::args().any(|v| v == "--splash");
    let mut app = rnkit_game::host::window_with("Bloomfall   •   Moonlit Pass", |w| {
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            w.resolution = bevy::window::WindowResolution::new(1280, 720);
            w.visible = splash;
        }
        let _ = w;
    });
    if let Err(e) = load_art(&mut app) {
        eprintln!("Loading bloomfall artwork failed ({e})");
        return bevy::app::AppExit::error();
    }
    if cfg!(feature = "qa-replay") {
        game.replay = true;
        game.touch = true;
    } else {
        checkpoint::attach(&mut app, &mut game);
    }
    SceneRunner::new(game).mount(&mut app);
    rnkit_game::host::warm_up(
        &mut app,
        std::time::Duration::from_secs(if splash { 12 } else { 6 }),
        !splash,
    );
    if splash {
        rnkit_game::host::loading_screen(&mut app, rnkit_game::host::LoadingTheme::Blossom);
    }
    if let Some(profile) = profile {
        profile.attach::<SceneRunner<Bloomfall>>(&mut app);
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    if std::env::args().any(|v| v == "--single") {
        rnkit_game::host::use_single_threaded_schedules(&mut app);
    }
    app.run()
}
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: bevy::android::android_activity::AndroidApp) {
    bevy::android::ANDROID_APP
        .set(app)
        .unwrap_or_else(|_| panic!("Android already started"));
    run();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_controls_cross_the_level_and_defeat_the_warden() {
        let mut session = SceneRunner::new(Bloomfall::replay()).session();
        let mut farthest = 0_f32;
        for i in 0..60 * 80 {
            session.step(Input::default());
            let g = &session.game.scene;
            let p = g.position();
            assert!(p.is_finite());
            assert!(g.fx.len() <= g.fx.capacity());
            farthest = farthest.max(p.x);
            if i % 300 == 0 {
                eprintln!(
                    "{}s feet {p:.1?} hp {} ground {:?} checkpoints {} foes {}",
                    i / 60,
                    g.player.hp.remaining(),
                    g.player.body.ground,
                    g.checkpoint,
                    g.level.foes.iter().filter(|f| f.hp.alive()).count()
                );
            }
            if g.state != Outcome::Playing {
                break;
            }
        }
        let g = &session.game.scene;
        assert_eq!(
            g.outcome(),
            Outcome::Victory,
            "farthest {farthest}, position {:?}, hp {}, boss {}",
            g.position(),
            g.player.hp.remaining(),
            g.level.foes.last().unwrap().hp.remaining()
        );
        assert_eq!(g.checkpoint, 2);
        assert!(g.collected >= 3);
        assert!(g.level.foes.last().is_some_and(|boss| !boss.hp.alive()));
        session.game.handle().send(Command::Restart).unwrap();
        session.step(Input::default());
        assert_eq!(session.game.scene.score(), 0);
        assert_eq!(session.game.scene.outcome(), Outcome::Playing);
    }
}
