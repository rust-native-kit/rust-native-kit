//! Many units that walk together without standing in each other.
use bevy::math::{Rect, Vec2};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    pub at: Vec2,
    pub velocity: Vec2,
    /// Where it wants to be. None stands, and makes way for others.
    pub goal: Option<Vec2>,
    pub radius: f32,
    pub speed: f32,
}
impl Unit {
    pub fn new(at: Vec2, radius: f32, speed: f32) -> Self {
        Self {
            at,
            velocity: Vec2::ZERO,
            goal: None,
            radius,
            speed,
        }
    }
}
/// Velocities for all units of a tick. Use `x` and `z` for a 3D game.
///
/// Walls are the work of the navigation: give each unit the next corner of its
/// way as the goal. Keeps its memory from tick to tick.
#[derive(Clone, Debug, Default)]
pub struct Crowd {
    cells: HashMap<[i32; 2], Vec<u32>>,
    wanted: Vec<Vec2>,
}
impl Crowd {
    /// Changes `velocity` and `at`.
    pub fn step(&mut self, units: &mut [Unit], dt: f32) {
        let widest = units.iter().map(|u| u.radius).fold(0.01, f32::max);
        let size = widest * 6.;
        let cell = |at: Vec2| (at / size).floor().as_ivec2().to_array();
        for list in self.cells.values_mut() {
            list.clear();
        }
        if self.cells.len() > units.len() * 4 + 64 {
            self.cells.clear();
        }
        for (i, unit) in units.iter().enumerate() {
            self.cells.entry(cell(unit.at)).or_default().push(i as u32);
        }
        self.wanted.clear();
        for (i, unit) in units.iter().enumerate() {
            let way = unit.goal.map_or(Vec2::ZERO, |goal| goal - unit.at);
            let far = way.length();
            // Arrives without running past it. Who is there already comes back
            // gently, and lets others through.
            let pace = unit.speed.min(far * 4.);
            let mut wish = way.normalize_or_zero() * pace;
            let mut push = Vec2::ZERO;
            let [x, y] = cell(unit.at);
            for (j, k) in (-1..=1).flat_map(|j| (-1..=1).map(move |k| (j, k))) {
                for &other in self.cells.get(&[x + j, y + k]).into_iter().flatten() {
                    if other as usize == i {
                        continue;
                    }
                    let other = units[other as usize];
                    let gap = unit.at - other.at;
                    let both = unit.radius + other.radius;
                    let distance = gap.length();
                    // Two in the same place leave it in different directions.
                    let away = if distance > 1e-4 {
                        gap / distance
                    } else {
                        Vec2::from_angle(i as f32 * 2.4)
                    };
                    if distance < both {
                        push += away * (both - distance) / dt * 0.5;
                    }
                    // Who comes towards it in the next moment? Pass beside.
                    let closing = unit.velocity - other.velocity;
                    let toward = -gap.dot(closing);
                    let speed = closing.length_squared();
                    if toward <= 0. || speed < 1e-4 {
                        continue;
                    }
                    let time = toward / speed;
                    let miss = gap + closing * time;
                    if time < 1.2 && miss.length() < both * 1.15 {
                        let side = Vec2::new(-closing.y, closing.x).normalize_or_zero();
                        // Both choose their own right when they meet head on.
                        let sign = if miss.dot(side) < -1e-3 { -1. } else { 1. };
                        let urgent = 1. - time / 1.2;
                        wish += side * sign * unit.speed * urgent * 0.8;
                    }
                }
            }
            let calm = wish.clamp_length_max(unit.speed);
            self.wanted
                .push((calm + push).clamp_length_max(unit.speed * 1.5 + push.length()));
        }
        let soft = 1. - (-dt * 12.).exp();
        for (unit, wanted) in units.iter_mut().zip(&self.wanted) {
            unit.velocity += (*wanted - unit.velocity) * soft;
            unit.at += unit.velocity * dt;
        }
    }
}

/// Places around a goal for a group, in rows that look where they walk. The
/// result has the order of `units`, and nobody crosses the whole group.
pub fn formation(units: &[Vec2], goal: Vec2, space: f32) -> Vec<Vec2> {
    let count = units.len();
    if count == 0 {
        return Vec::new();
    }
    let middle = units.iter().sum::<Vec2>() / count as f32;
    let ahead = (goal - middle).normalize_or(Vec2::Y);
    let side = Vec2::new(ahead.y, -ahead.x);
    let wide = (count as f32).sqrt().ceil() as usize;
    // The ones in front take the front row, from left to right.
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by(|a, b| units[*b].dot(ahead).total_cmp(&units[*a].dot(ahead)));
    let mut places = vec![goal; count];
    let rows = count.div_ceil(wide);
    for (row, part) in order.chunks_mut(wide).enumerate() {
        part.sort_by(|a, b| units[*a].dot(side).total_cmp(&units[*b].dot(side)));
        let left = (part.len() as f32 - 1.) * 0.5;
        let back = row as f32 - (rows as f32 - 1.) * 0.5;
        for (i, unit) in part.iter().enumerate() {
            places[*unit] = goal + (side * (i as f32 - left) - ahead * back) * space;
        }
    }
    places
}

/// What the player has chosen with a click or a frame on the screen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selection<T: Copy + PartialEq> {
    chosen: Vec<T>,
    from: Option<Vec2>,
    to: Vec2,
}
impl<T: Copy + PartialEq> Selection<T> {
    pub fn chosen(&self) -> &[T] {
        &self.chosen
    }
    pub fn clear(&mut self) {
        self.chosen.clear();
        self.from = None;
    }
    /// A unit that is gone.
    pub fn forget(&mut self, unit: T) {
        self.chosen.retain(|one| *one != unit);
    }
    pub fn press(&mut self, at: Vec2) {
        (self.from, self.to) = (Some(at), at);
    }
    pub fn drag(&mut self, at: Vec2) {
        self.to = at;
    }
    /// The frame to draw, once it is more than a click.
    pub fn frame(&self) -> Option<Rect> {
        let from = self.from?;
        (from.distance(self.to) > 6.).then(|| Rect::from_corners(from, self.to))
    }
    /// Choose from the units with their places on the screen. A click takes
    /// the nearest within `reach`. `add` keeps the ones chosen before, and a
    /// click on one of them lets it go.
    pub fn release(&mut self, units: impl IntoIterator<Item = (T, Vec2)>, reach: f32, add: bool) {
        let frame = self.frame();
        let Some(at) = self.from.take() else {
            return;
        };
        if !add {
            self.chosen.clear();
        }
        match frame {
            Some(frame) => {
                for (unit, place) in units {
                    if frame.contains(place) && !self.chosen.contains(&unit) {
                        self.chosen.push(unit);
                    }
                }
            }
            None => {
                let near = units
                    .into_iter()
                    .map(|(unit, place)| (unit, place.distance(at)));
                let near = near.filter(|(_, far)| *far <= reach);
                if let Some((unit, _)) = near.min_by(|a, b| a.1.total_cmp(&b.1)) {
                    if self.chosen.contains(&unit) {
                        self.forget(unit);
                    } else {
                        self.chosen.push(unit);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::vec2;

    #[test]
    fn two_groups_walk_through_each_other() {
        let mut units = Vec::new();
        for side in [-1., 1.] {
            for i in 0..50 {
                let at = vec2(side * (12. + (i % 5) as f32), (i / 5) as f32 - 4.5);
                let mut unit = Unit::new(at, 0.4, 3.);
                unit.goal = Some(vec2(-at.x, at.y));
                units.push(unit);
            }
        }
        let mut crowd = Crowd::default();
        let mut worst = 0f32;
        for _ in 0..60 * 25 {
            crowd.step(&mut units, 1. / 60.);
            for (i, a) in units.iter().enumerate() {
                for b in &units[..i] {
                    worst = worst.max(0.8 - a.at.distance(b.at));
                }
            }
        }
        let late = units
            .iter()
            .filter(|u| u.at.distance(u.goal.unwrap()) > 0.5)
            .count();
        assert_eq!(late, 0, "everybody arrives");
        assert!(worst < 0.35, "two were {worst:.2} inside of each other");
    }
    #[test]
    fn a_group_keeps_its_order_and_its_space() {
        let units: Vec<_> = (0..10).map(|i| vec2(i as f32, (i % 3) as f32)).collect();
        let places = formation(&units, vec2(5., 40.), 2.);
        for (i, a) in places.iter().enumerate() {
            assert!(places[..i].iter().all(|b| a.distance(*b) > 1.99));
        }
        let middle = places.iter().sum::<Vec2>() / 10.;
        assert!(middle.distance(vec2(5., 40.)) < 1.5);
        assert!(formation(&[], Vec2::ZERO, 1.).is_empty());
    }
    #[test]
    fn a_frame_and_a_click_choose() {
        let units = [
            (1, vec2(10., 10.)),
            (2, vec2(50., 50.)),
            (3, vec2(200., 200.)),
        ];
        let mut chosen = Selection::default();
        chosen.press(vec2(60., 60.));
        chosen.drag(vec2(0., 0.));
        assert!(chosen.frame().is_some());
        chosen.release(units, 20., false);
        assert_eq!(chosen.chosen(), [1, 2]);
        chosen.press(vec2(195., 200.));
        chosen.release(units, 20., true);
        assert_eq!(chosen.chosen(), [1, 2, 3]);
        chosen.press(vec2(50., 50.));
        chosen.release(units, 20., true);
        assert_eq!(chosen.chosen(), [1, 3]);
        chosen.press(vec2(400., 50.));
        chosen.release(units, 20., false);
        assert!(chosen.chosen().is_empty());
    }
}
