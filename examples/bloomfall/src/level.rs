use super::Foe;
use rnkit_game::{
    physics2d::{Platform, TileCollisions, TileKind},
    prelude::*,
};
const TILE: f32 = 32.;
const ORIGIN: Vec2 = Vec2::new(-256., 8.);
#[derive(Clone, Copy)]
pub struct Island {
    pub rect: Rect,
    motion: u8,
}
impl Island {
    pub fn bounds(&self, t: f32) -> Rect {
        let shift = match self.motion {
            b'^' => vec2(0., (t * 1.9).sin() * 65.),
            b'~' => vec2((t * 1.6).sin() * 68., 0.),
            _ => Vec2::ZERO,
        };
        Rect::from_corners(self.rect.min + shift, self.rect.max + shift)
    }
}
pub struct Level {
    pub islands: Vec<Island>,
    pub surfaces: Vec<Platform>,
    pub pickups: Vec<(Vec2, bool)>,
    pub shrines: Vec<Vec2>,
    pub start: Vec2,
    pub end: Vec2,
    pub foes: Vec<Foe>,
}
impl Level {
    pub fn read() -> Self {
        let map = include_str!("../assets/pass.txt");
        let w = map.lines().next().unwrap().len();
        let mut out = Self {
            islands: vec![],
            surfaces: vec![],
            pickups: vec![],
            shrines: vec![],
            start: Vec2::ZERO,
            end: Vec2::ZERO,
            foes: vec![],
        };
        let mut layer = vec![];
        for (y, line) in map.lines().enumerate() {
            assert_eq!(line.len(), w, "uneven map row {y}");
            for (x, cell) in line.bytes().enumerate() {
                let p = ORIGIN + vec2(x as f32 + 0.5, y as f32 + 1.) * TILE;
                let center = p - Vec2::Y * TILE * 0.5;
                layer.push(match cell {
                    b'#' => TileKind::Solid,
                    b'=' | b'^' | b'~' => TileKind::Ledge,
                    marker => {
                        match marker {
                            b'P' => out.start = p,
                            b'G' => out.end = p,
                            b'R' => out.shrines.push(p),
                            b'M' => out.foes.push(Foe::new(center, false)),
                            b'B' => out.foes.push(Foe::new(p, true)),
                            b'*' => out.pickups.push((center, false)),
                            b'.' => {}
                            _ => panic!("unknown terrain at {x}, {y}"),
                        }
                        TileKind::Empty
                    }
                });
            }
        }
        let baked = TileCollisions::bake(&layer, w, ORIGIN, Vec2::splat(TILE), 1).unwrap();
        out.surfaces = baked.platforms;
        for p in &out.surfaces {
            let start = (p.bounds.min - ORIGIN) / TILE;
            let motion = map.lines().nth(start.y as usize).unwrap().as_bytes()[start.x as usize];
            out.islands.push(Island {
                rect: p.bounds,
                motion,
            });
        }
        out
    }
    pub fn update(&mut self, t: f32, dt: f32) {
        for (p, island) in self.surfaces.iter_mut().zip(&self.islands) {
            p.bounds = island.bounds(t - dt);
            p.delta = island.bounds(t).min - p.bounds.min;
        }
    }
}
