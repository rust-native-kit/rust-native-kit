use crate::Dice;
use std::collections::VecDeque;

type Cell = [i32; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    /// The lowest cell.
    pub at: Cell,
    pub size: Cell,
}
impl Room {
    pub fn middle(self) -> Cell {
        [self.at[0] + self.size[0] / 2, self.at[1] + self.size[1] / 2]
    }
    pub fn holds(self, cell: Cell) -> bool {
        (0..2).all(|i| cell[i] >= self.at[i] && cell[i] < self.at[i] + self.size[i])
    }
}
/// Rooms with ways between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rooms {
    pub count: u32,
    /// The shortest and the longest side of a room.
    pub side: Cell,
    pub way_width: i32,
    /// More ways than needed, 0 to 1, so that there is more than one route.
    pub loops: f32,
}
impl Default for Rooms {
    fn default() -> Self {
        Self {
            count: 10,
            side: [4, 9],
            way_width: 2,
            loops: 0.2,
        }
    }
}
/// Natural caves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caves {
    /// How much begins as a wall, 0.3 to 0.6.
    pub walls: f32,
    /// More rounds make smoother walls.
    pub rounds: u32,
}
impl Default for Caves {
    fn default() -> Self {
        Self {
            walls: 0.45,
            rounds: 5,
        }
    }
}

/// Which cells are open. Every open cell can be reached from every other one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    size: Cell,
    open: Vec<bool>,
    /// Empty for caves.
    pub rooms: Vec<Room>,
    pub start: Cell,
    /// As far from the start as possible.
    pub end: Cell,
}
impl Plan {
    pub const LARGEST: i32 = 2048;

    fn solid(size: Cell) -> Result<Self, String> {
        if size.iter().any(|n| !(8..=Self::LARGEST).contains(n)) {
            return Err("Use 8 to 2048 cells for each side.".into());
        }
        Ok(Self {
            size,
            open: vec![false; (size[0] * size[1]) as usize],
            rooms: Vec::new(),
            start: [0; 2],
            end: [0; 2],
        })
    }
    fn index(&self, [x, y]: Cell) -> Option<usize> {
        let inside = x >= 0 && y >= 0 && x < self.size[0] && y < self.size[1];
        inside.then(|| (y * self.size[0] + x) as usize)
    }
    fn dig(&mut self, cell: Cell) {
        // The edge stays closed.
        let inner = (0..2).all(|i| cell[i] > 0 && cell[i] < self.size[i] - 1);
        if let Some(i) = self.index(cell).filter(|_| inner) {
            self.open[i] = true;
        }
    }
    pub fn size(&self) -> Cell {
        self.size
    }
    pub fn is_open(&self, cell: Cell) -> bool {
        self.index(cell).is_some_and(|i| self.open[i])
    }
    pub fn open_cells(&self) -> impl Iterator<Item = Cell> + '_ {
        let all = (0..self.size[1]).flat_map(|y| (0..self.size[0]).map(move |x| [x, y]));
        all.filter(|cell| self.is_open(*cell))
    }
    /// Closed cells next to an open one, where a wall has to be drawn.
    pub fn walls(&self) -> impl Iterator<Item = Cell> + '_ {
        let all = (0..self.size[1]).flat_map(|y| (0..self.size[0]).map(move |x| [x, y]));
        all.filter(|cell| !self.is_open(*cell) && self.around(*cell) > 0)
    }
    /// How many of the eight neighbors are open.
    fn around(&self, [x, y]: Cell) -> usize {
        let near = (-1..=1).flat_map(|j| (-1..=1).map(move |i| [x + i, y + j]));
        near.filter(|c| *c != [x, y] && self.is_open(*c)).count()
    }

    pub fn rooms(seed: u64, size: Cell, rules: Rooms) -> Result<Self, String> {
        let mut plan = Self::solid(size)?;
        let [short, long] = rules.side;
        if short < 2 || long < short || long + 2 > size[0].min(size[1]) {
            return Err("Use rooms of 2 cells or more that fit into the map.".into());
        }
        if !(1..=8).contains(&rules.way_width) || rules.count == 0 {
            return Err("Use one room or more, and ways of 1 to 8 cells.".into());
        }
        let mut dice = Dice::new(seed);
        for _ in 0..rules.count.saturating_mul(30) {
            if plan.rooms.len() as u32 >= rules.count {
                break;
            }
            let side = [dice.between(short, long), dice.between(short, long)];
            let room = Room {
                at: std::array::from_fn(|i| dice.between(1, size[i] - side[i] - 1)),
                size: side,
            };
            let apart = |other: &Room| {
                (0..2).any(|i| {
                    room.at[i] > other.at[i] + other.size[i]
                        || other.at[i] > room.at[i] + room.size[i]
                })
            };
            if plan.rooms.iter().all(apart) {
                plan.rooms.push(room);
            }
        }
        for room in plan.rooms.clone() {
            for y in 0..room.size[1] {
                for x in 0..room.size[0] {
                    plan.dig([room.at[0] + x, room.at[1] + y]);
                }
            }
        }
        // Connect each room with the nearest one that is connected already.
        let middles: Vec<_> = plan.rooms.iter().map(|room| room.middle()).collect();
        let far = |a: Cell, b: Cell| (a[0] - b[0]).abs() + (a[1] - b[1]).abs();
        let (mut done, mut left) = (vec![0], (1..middles.len()).collect::<Vec<_>>());
        while !left.is_empty() {
            let pairs = left
                .iter()
                .enumerate()
                .flat_map(|(i, to)| done.iter().map(move |from| (i, *from, *to)));
            let (i, from, to) = pairs
                .min_by_key(|(_, a, b)| far(middles[*a], middles[*b]))
                .expect("rooms are left");
            plan.way(middles[from], middles[to], rules.way_width, &mut dice);
            left.remove(i);
            done.push(to);
        }
        for a in 0..middles.len() {
            if dice.chance(rules.loops) {
                let b = dice.below(middles.len() as u32) as usize;
                plan.way(middles[a], middles[b], rules.way_width, &mut dice);
            }
        }
        plan.finish()
    }
    fn way(&mut self, from: Cell, to: Cell, width: i32, dice: &mut Dice) {
        let first = usize::from(dice.chance(0.5));
        let mut at = from;
        for axis in [first, 1 - first] {
            loop {
                for j in 0..width {
                    for i in 0..width {
                        self.dig([at[0] + i - width / 2, at[1] + j - width / 2]);
                    }
                }
                if at[axis] == to[axis] {
                    break;
                }
                at[axis] += (to[axis] - at[axis]).signum();
            }
        }
    }

    pub fn caves(seed: u64, size: Cell, rules: Caves) -> Result<Self, String> {
        let mut plan = Self::solid(size)?;
        let mut dice = Dice::new(seed);
        for y in 0..size[1] {
            for x in 0..size[0] {
                if !dice.chance(rules.walls) {
                    plan.dig([x, y]);
                }
            }
        }
        for _ in 0..rules.rounds.min(32) {
            let mut next = plan.clone();
            next.open.fill(false);
            for y in 0..size[1] {
                for x in 0..size[0] {
                    let near = plan.around([x, y]);
                    if near > 4 || near == 4 && plan.is_open([x, y]) {
                        next.dig([x, y]);
                    }
                }
            }
            plan = next;
        }
        plan.finish()
    }

    /// Keep the largest part, and choose the two ends.
    fn finish(mut self) -> Result<Self, String> {
        let mut seen = vec![false; self.open.len()];
        let mut best = Vec::new();
        for cell in self.open_cells().collect::<Vec<_>>() {
            if !seen[self.index(cell).expect("open")] {
                let part = self.flood(cell, &mut seen);
                if part.len() > best.len() {
                    best = part;
                }
            }
        }
        if best.len() < 2 {
            return Err("Nothing is open. Use fewer walls or a larger map.".into());
        }
        self.open.fill(false);
        for cell in &best {
            let i = self.index(*cell).expect("open");
            self.open[i] = true;
        }
        let far = |plan: &Self, from| {
            let mut seen = vec![false; plan.open.len()];
            *plan.flood(from, &mut seen).last().expect("open")
        };
        self.start = far(&self, best[0]);
        self.end = far(&self, self.start);
        Ok(self)
    }
    /// Everything that can be reached, the nearest first.
    fn flood(&self, from: Cell, seen: &mut [bool]) -> Vec<Cell> {
        let (mut found, mut next) = (Vec::new(), VecDeque::from([from]));
        seen[self.index(from).expect("open")] = true;
        while let Some([x, y]) = next.pop_front() {
            found.push([x, y]);
            for cell in [[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]] {
                if let Some(i) = self.index(cell).filter(|i| self.open[*i] && !seen[*i]) {
                    seen[i] = true;
                    next.push_back(cell);
                }
            }
        }
        found
    }
    /// Steps of the shortest way, or None if one end is closed.
    pub fn steps(&self, from: Cell, to: Cell) -> Option<usize> {
        if !self.is_open(from) || !self.is_open(to) {
            return None;
        }
        let mut far = vec![usize::MAX; self.open.len()];
        far[self.index(from)?] = 0;
        let mut next = VecDeque::from([from]);
        while let Some([x, y]) = next.pop_front() {
            let here = far[self.index([x, y])?];
            if [x, y] == to {
                return Some(here);
            }
            for cell in [[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]] {
                if let Some(i) = self.index(cell).filter(|i| self.open[*i])
                    && far[i] == usize::MAX
                {
                    far[i] = here + 1;
                    next.push_back(cell);
                }
            }
        }
        None
    }
    /// Open cells for enemies or treasure, apart from each other and from the
    /// start. Returns fewer if there is no more room.
    pub fn spots(&self, dice: &mut Dice, count: usize, apart: i32) -> Vec<Cell> {
        let mut all: Vec<_> = self.open_cells().collect();
        dice.shuffle(&mut all);
        let mut found = Vec::<Cell>::new();
        for cell in all {
            if found.len() == count {
                break;
            }
            let near = |other: &Cell| (0..2).all(|i| (cell[i] - other[i]).abs() < apart);
            if !near(&self.start) && !found.iter().any(near) {
                found.push(cell);
            }
        }
        found
    }
}
