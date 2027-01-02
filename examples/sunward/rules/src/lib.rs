use rnkit_game::{
    DT, Game, Input,
    bevy::prelude::*,
    level::{Level, neighbours},
};
use std::collections::VecDeque;

#[derive(Clone, Copy)]
pub struct Property {
    pub key: &'static str,
    pub label: &'static str,
    pub min: i32,
    pub max: i32,
    pub step: i32,
    pub default: i32,
}
impl Property {
    pub fn value(self, level: &Level) -> i32 {
        level
            .number(self.key)
            .unwrap_or(self.default)
            .clamp(self.min, self.max)
    }
}
pub const SPEED: Property = Property {
    key: "speed",
    label: "Move  %",
    min: 50,
    max: 180,
    step: 10,
    default: 100,
};
pub const HEARTS: Property = Property {
    key: "hearts",
    label: "Hearts",
    min: 1,
    max: 9,
    step: 1,
    default: 3,
};
pub const ENEMY_SPEED: Property = Property {
    key: "enemy_speed",
    label: "Bot   %",
    min: 20,
    max: 200,
    step: 10,
    default: 100,
};
pub const DASH: Property = Property {
    key: "dash_power",
    label: "Dash  %",
    min: 50,
    max: 150,
    step: 10,
    default: 100,
};
pub const PROPERTIES: [Property; 4] = [SPEED, HEARTS, ENEMY_SPEED, DASH];
pub const W: usize = 15;
pub const H: usize = 9;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Harbor,
    Grove,
}
impl Mode {
    pub fn level(self) -> Level {
        let bytes: &[u8] = match self {
            Self::Harbor => include_bytes!("../assets/harbor.json"),
            Self::Grove => include_bytes!("../assets/grove.json"),
        };
        Level::parse(bytes).expect("bundled level")
    }
    pub fn toggle(self) -> Self {
        if self == Self::Harbor {
            Self::Grove
        } else {
            Self::Harbor
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Harbor => "SOLAR HARBOR",
            Self::Grove => "MINT GROVE",
        }
    }
    pub fn file(self) -> &'static str {
        match self {
            Self::Harbor => "harbor.json",
            Self::Grove => "grove.json",
        }
    }
    /// Diagnostics for authors. A work in progress can still be saved.
    /// The grid search checks connectivity, not jump timing or combat.
    pub fn check_map(self, level: &Level) -> Result<(), String> {
        if level.size() != (W, H) {
            return Err(format!("Expected a {W} x {H} grid"));
        }
        for p in PROPERTIES {
            if let Some(value) = level.number(p.key)
                && !(p.min..=p.max).contains(&value)
            {
                return Err(format!("{} must be in {}..={}", p.key, p.min, p.max));
            }
        }
        if self == Self::Grove {
            let (sx, sy, _) = level.cells().find(|c| c.2 == b'S').expect("validated map");
            let distance = level.distances((sx, sy));
            if let Some((x, y, _)) = level
                .cells()
                .find(|&(x, y, tile)| tile == b'*' && distance[y * W + x] == u16::MAX)
            {
                return Err(format!("No path to shard at cell {x:02} {y:02}"));
            }
        }
        Ok(())
    }
}
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Phase {
    Ready,
    Running,
    Won,
    Lost,
}
#[derive(Clone)]
pub struct Pickup {
    pub pos: Vec2,
    pub taken: bool,
}
#[derive(Clone)]
pub struct Enemy {
    pub pos: Vec2,
    pub home: Vec2,
    pub stunned: u16,
    goal: Vec2,
}
#[derive(Clone, Copy)]
pub struct Platform {
    pub base: Vec2,
    pub spring: bool,
}
impl Platform {
    pub fn position(self, tick: u32) -> Vec2 {
        if self.spring {
            self.base
        } else {
            self.base + Vec2::X * (tick as f32 * 0.028).sin() * 1.1
        }
    }
}
#[derive(Clone)]
pub struct Board {
    pub mode: Mode,
    pub level: Level,
    pub phase: Phase,
    pub replay: bool,
    pub player: Vec2,
    pub previous: Vec2,
    pub velocity: Vec2,
    pub facing: f32,
    pub enemies: Vec<Enemy>,
    pub platforms: Vec<Platform>,
    pub strike: u16,
    riding: Option<usize>,
    speed: f32,
    enemy_speed: f32,
    dash_power: f32,
    pub pickups: Vec<Pickup>,
    pub score: usize,
    pub tick_count: u32,
    pub hearts: u8,
    pub cooldown: u16,
    pub invincible: u16,
    pub particles: Vec<Spark>,
    pub jumps: u8,
    spawn: Vec2,
    field: Vec<u16>,
    queue: VecDeque<(usize, usize)>,
    target: (usize, usize),
    grace: u8,
    buffer: u8,
}
#[derive(Clone)]
pub struct Spark {
    pub pos: Vec2,
    pub velocity: Vec2,
    pub life: u8,
}
impl Board {
    pub fn new(mode: Mode, level: Level) -> Self {
        assert_eq!(level.size(), (W, H));
        let mut spawn = Vec2::ZERO;
        let mut pickups = vec![];
        let mut enemies = vec![];
        let mut platforms = vec![];
        for (x, y, cell) in level.cells() {
            let pos = vec2(x as f32, y as f32);
            match cell {
                b'S' => spawn = pos,
                b'*' => pickups.push(Pickup { pos, taken: false }),
                b'=' | b'/' if mode == Mode::Harbor => platforms.push(Platform {
                    base: pos,
                    spring: cell == b'/',
                }),
                b'!' => enemies.push(Enemy {
                    pos,
                    home: pos,
                    stunned: 0,
                    goal: pos,
                }),
                _ => {}
            }
        }
        Self {
            mode,
            speed: SPEED.value(&level) as f32 / 100.,
            enemy_speed: ENEMY_SPEED.value(&level) as f32 / 100.,
            dash_power: DASH.value(&level) as f32 / 100.,
            hearts: HEARTS.value(&level) as u8,
            level,
            phase: Phase::Ready,
            replay: false,
            player: spawn,
            spawn,
            previous: spawn,
            velocity: Vec2::ZERO,
            facing: 1.,
            enemies,
            platforms,
            riding: None,
            strike: 0,
            pickups,
            score: 0,
            tick_count: 0,
            cooldown: 0,
            invincible: 0,
            particles: Vec::with_capacity(96),
            jumps: 2,
            field: Vec::with_capacity(W * H),
            queue: VecDeque::with_capacity(W * H),
            target: (usize::MAX, usize::MAX),
            grace: 0,
            buffer: 0,
        }
    }
    /// Grove uses walkable height tiles. A ramp rises to the east and a
    /// three-step stair descends in the same direction.
    pub fn height(&self, p: Vec2) -> f32 {
        if self.mode != Mode::Grove || p.x < -0.5 || p.y < -0.5 {
            return 0.;
        }
        let cell = p.round();
        let x = (p.x - cell.x + 0.5).clamp(0., 1.);
        match self.level.at(cell.x as usize, cell.y as usize) {
            Some(b'/') => x * 0.45,
            Some(b'=') => (3. - (x * 3.).floor()).max(0.) * 0.15,
            _ => 0.,
        }
    }
    fn land(&mut self) {
        self.riding = None;
        if self.velocity.y <= 0. {
            return;
        }
        for (i, platform) in self.platforms.iter().enumerate() {
            let top = platform.position(self.tick_count);
            let floor = top.y - 0.4;
            if (self.player.x - top.x).abs() < 0.78
                && self.previous.y <= floor + 0.001
                && self.player.y >= floor
            {
                self.player.y = floor;
                self.jumps = 2;
                if platform.spring {
                    self.velocity.y = -14.;
                    self.burst(top);
                } else {
                    self.riding = Some(i);
                    self.velocity.y = 0.;
                    self.grace = 6;
                }
                break;
            }
        }
    }
    fn solid(&self, p: Vec2) -> bool {
        let x = p.x.round() as i32;
        let y = p.y.round() as i32;
        x < 0
            || x >= W as i32
            || (self.mode == Mode::Grove && (y < 0 || y >= H as i32))
            || self.level.at(x as usize, y as usize) == Some(b'#')
    }
    fn collides(&self, p: Vec2) -> bool {
        let h = if self.mode == Mode::Grove { 0.27 } else { 0.4 };
        [-0.26, 0.26]
            .iter()
            .any(|&x| [-h, h].iter().any(|&y| self.solid(p + vec2(x, y))))
    }
    fn travel(&mut self, axis: usize) {
        let mut delta = self.velocity[axis] * DT;
        let mut next = self.player;
        next[axis] += delta;
        if !self.collides(next) {
            self.player = next;
            return;
        }
        // Sweep only on contact. Max speed is below half a tile per tick.
        for _ in 0..8 {
            delta *= 0.5;
            next = self.player;
            next[axis] += delta;
            if !self.collides(next) {
                self.player = next
            }
        }
        if axis == 1 && self.mode == Mode::Harbor && self.velocity.y > 0. {
            self.grace = 6;
            self.jumps = 2;
        }
        self.velocity[axis] = 0.;
    }
    fn burst(&mut self, pos: Vec2) {
        for i in 0..12 {
            if self.particles.len() == 96 {
                break;
            }
            self.particles.push(Spark {
                pos,
                velocity: Vec2::from_angle(i as f32 * 2.4) * (2. + (i % 3) as f32),
                life: 24,
            });
        }
    }
    fn chase(&mut self) {
        let cell = self.player.round().as_uvec2();
        let target = (cell.x as usize, cell.y as usize);
        if self.target != target {
            self.target = target;
            self.level
                .distances_into(target, &mut self.field, &mut self.queue);
        }
        for e in &mut self.enemies {
            if e.stunned > 0 {
                e.stunned -= 1;
                continue;
            }
            if e.pos.distance_squared(e.goal) < 0.002 {
                let p = e.pos.round().as_uvec2();
                let (x, y) = (p.x as usize, p.y as usize);
                e.goal = if (x, y) == target {
                    self.player
                } else {
                    neighbours(x, y)
                        .into_iter()
                        .filter(|&(a, b)| a < W && b < H && self.field[b * W + a] != u16::MAX)
                        .min_by_key(|&(a, b)| self.field[b * W + a])
                        .map_or(e.pos, |(a, b)| vec2(a as f32, b as f32))
                };
            }
            e.pos = e.pos.move_towards(
                e.goal,
                (1.6 + self.score as f32 * 0.16) * DT * self.enemy_speed,
            );
        }
    }
}
/// A recording of legal controls for each bundled level. Every symbol lasts
/// ten fixed ticks and uppercase adds a jump or dash on the first tick.
pub fn recording(mode: Mode, tick: u32) -> Input {
    let path: &[u8] = match mode {
        Mode::Harbor => b"LllrrrrRRrrRrrrLlllLllllrrrrRrrr",
        Mode::Grove => b"UurrruurRdrrrrruRrdrddddDddlllddL-luluuuLuruu--dRu---u-uDurrd-r-LllldddlL",
    };
    let ch = path.get((tick / 10) as usize).copied().unwrap_or(b'-');
    let direction = match ch.to_ascii_lowercase() {
        b'l' => Vec2::NEG_X,
        b'r' => Vec2::X,
        b'u' => Vec2::NEG_Y,
        b'd' => Vec2::Y,
        _ => Vec2::ZERO,
    };
    Input {
        direction,
        secondary: false,
        action: tick.is_multiple_of(10) && (ch.is_ascii_uppercase() || ch == b'.'),
        reset: false,
    }
}
impl Game for Board {
    fn tick(&mut self, i: Input) {
        if i.reset || ((self.phase == Phase::Won || self.phase == Phase::Lost) && i.action) {
            *self = Self::new(self.mode, self.level.clone());
            return;
        }
        let i = if self.replay {
            recording(self.mode, self.tick_count)
        } else {
            i
        };
        if self.phase == Phase::Ready
            && (i.action || i.secondary || i.direction.length_squared() > 0.01)
        {
            self.phase = Phase::Running
        }
        if self.phase != Phase::Running {
            return;
        }
        self.previous = self.player;
        self.tick_count += 1;
        self.cooldown = self.cooldown.saturating_sub(1);
        self.strike = self.strike.saturating_sub(1);
        self.invincible = self.invincible.saturating_sub(1);
        if i.direction.x.abs() > 0.1 {
            self.facing = i.direction.x.signum()
        }
        if self.mode == Mode::Harbor {
            self.grace = self.grace.saturating_sub(1);
            if self.grace == 0 {
                self.jumps = self.jumps.min(1)
            }
            self.buffer = if i.action {
                6
            } else {
                self.buffer.saturating_sub(1)
            };
            if self.buffer > 0 && self.jumps > 0 {
                self.velocity.y = -10.8;
                self.jumps -= 1;
                self.grace = 0;
                self.buffer = 0;
            }
            if i.secondary && self.cooldown == 0 {
                self.cooldown = 55;
                self.invincible = self.invincible.max(10);
                self.velocity.x = self.facing * 12. * self.dash_power;
                self.burst(self.player);
            }
            if self.cooldown <= 46 {
                self.velocity.x = i.direction.x * 5.5 * self.speed;
                if let Some(platform) = self.riding.map(|k| self.platforms[k]) {
                    self.velocity.x += (platform.position(self.tick_count).x
                        - platform.position(self.tick_count - 1).x)
                        / DT;
                }
            }
            self.velocity.y = (self.velocity.y + 25. * DT).min(15.);
            for e in &mut self.enemies {
                e.pos.x = e.home.x + (self.tick_count as f32 * 0.032 * self.enemy_speed).sin() * 2.;
            }
        } else {
            if i.action && self.cooldown == 0 {
                self.cooldown = 80;
                self.invincible = self.invincible.max(16);
                let dir = if i.direction.length_squared() > 0.01 {
                    i.direction.normalize()
                } else {
                    Vec2::X * self.facing
                };
                self.velocity = dir * 12. * self.dash_power;
                self.burst(self.player);
            }
            if self.cooldown <= 69 {
                self.velocity = i.direction * 4.3 * self.speed
            }
            if i.secondary && self.strike == 0 {
                self.strike = 42;
                let player = self.player;
                let mut contact = None;
                for enemy in &mut self.enemies {
                    let delta = enemy.pos - player;
                    if delta.length_squared() < 1.55 * 1.55
                        && !self
                            .level
                            .at(
                                (player.x + delta.x * 0.5).round() as usize,
                                (player.y + delta.y * 0.5).round() as usize,
                            )
                            .is_some_and(|tile| tile == b'#')
                    {
                        enemy.stunned = 100;
                        contact = Some(enemy.pos);
                    }
                }
                if let Some(pos) = contact {
                    self.burst(pos);
                }
            }
            self.chase();
        }
        self.travel(0);
        self.travel(1);
        if self.mode == Mode::Harbor {
            self.land();
        }
        if self.player.y > H as f32
            || self.invincible == 0
                && self
                    .enemies
                    .iter()
                    .any(|e| e.stunned == 0 && e.pos.distance_squared(self.player) < 0.38)
        {
            self.hearts -= 1;
            self.invincible = 95;
            self.player = self.spawn;
            self.riding = None;
            self.jumps = 2;
            self.cooldown = 0;
            self.previous = self.spawn;
            self.velocity = Vec2::ZERO;
            if self.hearts == 0 {
                self.phase = Phase::Lost;
                return;
            }
        }
        for k in 0..self.pickups.len() {
            let p = &mut self.pickups[k];
            if !p.taken && p.pos.distance_squared(self.player) < 0.52 {
                p.taken = true;
                let pos = p.pos;
                self.score += 1;
                self.burst(pos);
            }
        }
        for s in &mut self.particles {
            s.pos += s.velocity * DT;
            s.velocity.y += 8. * DT;
            s.life -= 1
        }
        self.particles.retain(|s| s.life > 0);
        if self.score == self.pickups.len() {
            self.phase = Phase::Won
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authored_maps_load_and_run() {
        let base = std::env::var_os("RNKIT_TEST_LEVELS").map(std::path::PathBuf::from);
        for mode in [Mode::Harbor, Mode::Grove] {
            let map = match base.as_ref().map(|p| p.join(mode.file())) {
                Some(path) if path.try_exists().unwrap() => {
                    Level::load(&path).unwrap_or_else(|e| panic!("{} — {e}", path.display()))
                }
                _ => mode.level(),
            };
            mode.check_map(&map)
                .unwrap_or_else(|e| panic!("{} — {e}", mode.file()));
            let mut game = Board::new(mode, map);
            for t in 0..600 {
                game.tick(recording(mode, t));
                assert!(game.player.is_finite() && game.velocity.is_finite());
                assert!(game.score <= game.pickups.len());
            }
            game.tick(Input {
                reset: true,
                ..default()
            });
            assert_eq!(game.phase, Phase::Ready);
            assert_eq!(game.score, 0);
        }
    }
    #[test]
    fn checks_report_an_isolated_shard_and_bad_properties() {
        use rnkit_game::level::Document;
        let mut doc = Document::new(Mode::Grove.level());
        for (x, y) in [(1, 0), (0, 1), (2, 1), (1, 2)] {
            doc.edit(x, y, b'#').unwrap();
        }
        let check = || Mode::Grove.check_map(doc.level());
        assert!(check().unwrap_err().contains("01 01"));
        doc.undo();
        Mode::Grove.check_map(doc.level()).unwrap();
        doc.set_number(HEARTS.key, 0).unwrap();
        assert!(
            Mode::Grove
                .check_map(doc.level())
                .unwrap_err()
                .contains("hearts")
        );
    }
    #[test]
    fn finish_both_bundled_levels_using_only_inputs() {
        for mode in [Mode::Harbor, Mode::Grove] {
            let mut board = Board::new(mode, mode.level());
            for i in 0..800 {
                board.tick(recording(mode, i));
            }
            assert_eq!(board.phase, Phase::Won, "{mode:?}");
            assert_eq!(board.hearts, 3);
            assert_eq!(board.score, board.pickups.len());
        }
    }
    #[test]
    fn replay_and_collision() {
        for mode in [Mode::Harbor, Mode::Grove] {
            let mut a = Board::new(mode, mode.level());
            let mut b = a.clone();
            for t in 0..3000 {
                let i = Input {
                    direction: Vec2::from_angle(t as f32 * 0.02),
                    action: t % 40 == 0,
                    secondary: t % 61 == 0,
                    reset: t % 313 == 0,
                };
                a.tick(i);
                b.tick(i);
                assert_eq!(a.player, b.player);
                assert!(!a.collides(a.player));
            }
        }
    }
    #[test]
    fn combat_and_floor_heights() {
        let mut b = Board::new(Mode::Grove, Mode::Grove.level());
        assert!(b.height(vec2(6.25, 2.)) > b.height(vec2(5.75, 2.)));
        assert!(b.height(vec2(6.75, 2.)) > b.height(vec2(7.25, 2.)));
        b.enemies[0].pos = b.player + Vec2::X * 0.4;
        b.tick(Input {
            secondary: true,
            ..default()
        });
        assert!(b.enemies[0].stunned > 0);
        assert_eq!(b.hearts, 3);
        let mut a = Board::new(Mode::Harbor, Mode::Harbor.level());
        a.tick(Input {
            secondary: true,
            ..default()
        });
        assert!(a.player.x > 3.15 && a.cooldown > 0);
    }
    #[test]
    fn moving_platform_carries_player() {
        let mut b = Board::new(Mode::Harbor, Mode::Harbor.level());
        b.phase = Phase::Running;
        let lift = Platform {
            base: vec2(7., 2.),
            spring: false,
        };
        b.platforms = vec![lift];
        b.player = lift.base - Vec2::Y * 0.41;
        b.velocity.y = 1.;
        for _ in 0..12 {
            b.tick(default());
        }
        assert_eq!(b.riding, Some(0));
        assert!(b.player.x > 7.2);
        assert!((b.player.y - 1.6).abs() < 0.01);
        b.tick(Input {
            action: true,
            ..default()
        });
        assert!(b.player.y < 1.5 && b.riding.is_none());
    }
    #[test]
    fn collect_and_reset() {
        for m in [Mode::Harbor, Mode::Grove] {
            let mut a = Board::new(m, m.level());
            a.phase = Phase::Running;
            for k in 0..a.pickups.len() {
                a.player = a.pickups[k].pos;
                a.tick(Input::default());
            }
            assert_eq!(a.phase, Phase::Won);
            a.tick(Input {
                reset: true,
                ..default()
            });
            assert_eq!(a.score, 0);
            assert_eq!(a.phase, Phase::Ready);
        }
    }
}
pub mod race;
