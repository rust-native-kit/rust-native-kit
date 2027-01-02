//! Lighter versions of a triangle mesh. Corners only move onto existing ones,
//! so that texture coordinates, colors and bone weights stay valid.
use glam::{DVec3, Vec3};
use std::{
    cmp::Ordering,
    collections::BinaryHeap,
    hash::{BuildHasherDefault, Hasher},
};

/// The same order in every run, so that a build can be repeated.
#[derive(Default)]
struct Mix(u64);
impl Hasher for Mix {
    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 32
    }
    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..part.len()].copy_from_slice(part);
            self.write_u64(u64::from_le_bytes(word));
        }
    }
    fn write_u32(&mut self, v: u32) {
        self.write_u64(u64::from(v));
    }
    fn write_i32(&mut self, v: i32) {
        self.write_u64(v as u32 as u64);
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(23) ^ v).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}
type HashMap<K, V> = std::collections::HashMap<K, V, BuildHasherDefault<Mix>>;

/// One version of the mesh with the same vertices and fewer triangles.
#[derive(Clone, Debug, PartialEq)]
pub struct LighterMesh {
    pub indices: Vec<u32>,
    /// Largest distance from a vertex of the original to this surface.
    pub error: f32,
}

/// Sum of squared distances to planes, weighted by area.
#[derive(Clone, Copy, Default)]
struct Quadric {
    m: [f64; 10],
    weight: f64,
}
impl Quadric {
    fn plane(n: DVec3, at: DVec3, weight: f64) -> Self {
        let d = -n.dot(at);
        let m = [
            n.x * n.x,
            n.x * n.y,
            n.x * n.z,
            n.x * d,
            n.y * n.y,
            n.y * n.z,
            n.y * d,
            n.z * n.z,
            n.z * d,
            d * d,
        ];
        Self {
            m: m.map(|v| v * weight),
            weight,
        }
    }
    fn add(&mut self, other: &Self) {
        for (a, b) in self.m.iter_mut().zip(other.m) {
            *a += b;
        }
        self.weight += other.weight;
    }
    /// Mean squared distance of a point to all planes.
    fn at(&self, p: DVec3) -> f64 {
        let [xx, xy, xz, xd, yy, yz, yd, zz, zd, dd] = self.m;
        let sum = p.x * (xx * p.x + 2. * (xy * p.y + xz * p.z + xd))
            + p.y * (yy * p.y + 2. * (yz * p.z + yd))
            + p.z * (zz * p.z + 2. * zd)
            + dd;
        (sum / self.weight.max(1e-30)).max(0.)
    }
}

struct Step {
    cost: f64,
    from: u32,
    to: u32,
    stamps: [u32; 2],
}
impl PartialEq for Step {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Step {}
impl PartialOrd for Step {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Step {
    /// The cheapest is the greatest. Equal ones have a fixed order.
    fn cmp(&self, other: &Self) -> Ordering {
        let key = |s: &Self| (s.from, s.to);
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| key(other).cmp(&key(self)))
    }
}

/// Points that are the same but for rounding become one.
fn weld(positions: &[[f32; 3]]) -> Option<(Vec<DVec3>, Vec<u32>)> {
    let (mut low, mut high) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
    for p in positions {
        let p = Vec3::from_array(*p).as_dvec3();
        if !p.is_finite() {
            return None;
        }
        (low, high) = (low.min(p), high.max(p));
    }
    let near = ((high - low).max_element() * 1e-5).max(1e-30);
    let cell = near * 4.;
    let mut known = HashMap::<[i32; 3], Vec<u32>>::default();
    let mut points = Vec::<DVec3>::new();
    let mut ids = Vec::with_capacity(positions.len());
    for p in positions {
        let p = Vec3::from_array(*p).as_dvec3();
        let key = |p: DVec3| ((p - low) / cell).floor().as_ivec3();
        // Mostly one cell, more only close to a border.
        let (a, b) = (key(p - near), key(p + near));
        let mut found = None;
        for x in a.x..=b.x {
            for y in a.y..=b.y {
                for z in a.z..=b.z {
                    let same = |i: &&u32| points[**i as usize].distance(p) <= near;
                    let here = known.get(&[x, y, z]);
                    found = found.or_else(|| here?.iter().find(same).copied());
                }
            }
        }
        ids.push(found.unwrap_or_else(|| {
            let id = points.len() as u32;
            points.push(p);
            known.entry(key(p).to_array()).or_default().push(id);
            id
        }));
    }
    Some((points, ids))
}

struct Net {
    points: Vec<DVec3>,
    /// Point of each vertex. Several vertices share one along a seam.
    point: Vec<u32>,
    triangles: Vec<[u32; 3]>,
    around: Vec<Vec<u32>>,
    cost: Vec<Quadric>,
    border: Vec<bool>,
    /// Where more than two triangles meet, nothing moves.
    fixed: Vec<bool>,
    stamp: Vec<u32>,
    /// Where a point went.
    moved: Vec<u32>,
    live: usize,
}
const GONE: [u32; 3] = [u32::MAX; 3];

impl Net {
    fn new(positions: &[[f32; 3]], indices: &[u32]) -> Option<Self> {
        let (points, point) = weld(positions)?;
        let mut triangles = Vec::with_capacity(indices.len() / 3);
        for t in indices.chunks_exact(3) {
            let t = [t[0], t[1], t[2]];
            if t.iter().any(|v| *v as usize >= point.len()) {
                return None;
            }
            let [a, b, c] = t.map(|v| point[v as usize]);
            if a != b && b != c && a != c {
                triangles.push(t);
            }
        }
        let n = points.len();
        let mut net = Self {
            around: vec![Vec::new(); n],
            cost: vec![Quadric::default(); n],
            border: vec![false; n],
            fixed: vec![false; n],
            stamp: vec![0; n],
            moved: (0..n as u32).collect(),
            live: triangles.len(),
            points,
            point,
            triangles,
        };
        net.measure();
        Some(net)
    }
    fn corners(&self, t: u32) -> [u32; 3] {
        self.triangles[t as usize].map(|v| self.point[v as usize])
    }
    fn measure(&mut self) {
        // Triangles at each edge, and whether they share both vertices.
        let mut edges = HashMap::<(u32, u32), (u32, u32, [u32; 2])>::default();
        for t in 0..self.triangles.len() as u32 {
            let ids = self.triangles[t as usize];
            let c = self.corners(t);
            let [a, b, d] = c.map(|i| self.points[i as usize]);
            let normal = (b - a).cross(d - a);
            let area = normal.length();
            for i in 0..3 {
                self.around[c[i] as usize].push(t);
                if area > 0. {
                    self.cost[c[i] as usize].add(&Quadric::plane(normal / area, a, area));
                }
                let (v, w) = (i, (i + 1) % 3);
                let low = c[v] < c[w];
                let pair = if low {
                    [ids[v], ids[w]]
                } else {
                    [ids[w], ids[v]]
                };
                let edge = edges
                    .entry((c[v].min(c[w]), c[v].max(c[w])))
                    .or_insert((0, t, pair));
                // The count goes up by a lot where the vertices differ.
                edge.0 += if edge.2 == pair { 1 } else { 1 << 16 };
            }
        }
        for ((a, b), (count, t, _)) in edges {
            let seam = count >> 16 > 0;
            let count = (count & 0xffff) + (count >> 16);
            let ends = [a, b].map(|i| i as usize);
            if count > 2 {
                for i in ends {
                    self.fixed[i] = true;
                }
            }
            if count == 1 {
                for i in ends {
                    self.border[i] = true;
                }
            }
            if count == 1 || seam {
                // Keep the outline and the seams of the texture in place with
                // a wall through the edge.
                let [p, q, r] = self.corners(t).map(|i| self.points[i as usize]);
                let normal = (q - p).cross(r - p).normalize_or_zero();
                let [from, to] = ends.map(|i| self.points[i]);
                let along = to - from;
                if let Some(wall) = along.cross(normal).try_normalize() {
                    let weight = along.length_squared() * if seam { 1. } else { 10. };
                    let plane = Quadric::plane(wall, from, weight);
                    for i in ends {
                        self.cost[i].add(&plane);
                    }
                }
            }
        }
    }
    fn step(&self, from: u32, to: u32) -> Step {
        let mut q = self.cost[from as usize];
        q.add(&self.cost[to as usize]);
        // Among equals, short ones first. They keep the triangles even.
        let (a, b) = (self.points[from as usize], self.points[to as usize]);
        Step {
            cost: q.at(b) + a.distance_squared(b) * 1e-7,
            from,
            to,
            stamps: [self.stamp[from as usize], self.stamp[to as usize]],
        }
    }
    fn neighbors(&self, p: u32, out: &mut Vec<u32>) {
        out.clear();
        for &t in &self.around[p as usize] {
            for c in self.corners(t) {
                if c != p && !out.contains(&c) {
                    out.push(c);
                }
            }
        }
    }
    /// Move one point onto another, if the surface stays sound.
    fn collapse(&mut self, from: u32, to: u32, work: &mut Work) -> bool {
        let (f, t) = (from as usize, to as usize);
        if self.fixed[f] {
            return false;
        }
        work.pairs.clear();
        let mut shared = 0;
        for &id in &self.around[f] {
            let ids = self.triangles[id as usize];
            let corners = self.corners(id);
            let Some(at) = corners.iter().position(|c| *c == to) else {
                continue;
            };
            shared += 1;
            let own = ids[corners.iter().position(|c| *c == from).expect("around")];
            match work.pairs.iter().find(|p| p.0 == own) {
                Some(p) if p.1 != ids[at] => return false,
                Some(_) => {}
                None => work.pairs.push((own, ids[at])),
            }
        }
        // An outline only shrinks along itself.
        if shared == 0 || self.border[f] && shared != 1 {
            return false;
        }
        // Otherwise two sheets would be glued together.
        self.neighbors(from, &mut work.near);
        self.neighbors(to, &mut work.far);
        if work.near.iter().filter(|p| work.far.contains(p)).count() != shared {
            return false;
        }
        let goal = self.points[t];
        for &id in &self.around[f] {
            let corners = self.corners(id);
            if corners.contains(&to) {
                continue;
            }
            let ids = self.triangles[id as usize];
            let i = corners.iter().position(|c| *c == from).expect("around");
            // Every side of a seam needs a vertex to go to.
            if !work.pairs.iter().any(|p| p.0 == ids[i]) {
                return false;
            }
            let [a, b] = [1, 2].map(|k| self.points[corners[(i + k) % 3] as usize]);
            let before = (a - self.points[f]).cross(b - self.points[f]);
            let after = (a - goal).cross(b - goal);
            // No triangle may fold over or shrink to a line.
            if after.dot(before) <= 0.25 * after.length() * before.length()
                || after.length_squared() < 1e-6 * (a - b).length_squared().powi(2)
            {
                return false;
            }
        }
        for id in std::mem::take(&mut self.around[f]) {
            if self.corners(id).contains(&to) {
                for c in self.corners(id) {
                    if c != from {
                        self.around[c as usize].retain(|t| *t != id);
                    }
                }
                self.triangles[id as usize] = GONE;
                self.live -= 1;
                continue;
            }
            for v in &mut self.triangles[id as usize] {
                if let Some(pair) = work.pairs.iter().find(|p| p.0 == *v) {
                    *v = pair.1;
                }
            }
            self.around[t].push(id);
        }
        let own = self.cost[f];
        self.cost[t].add(&own);
        self.moved[f] = to;
        self.stamp[f] = u32::MAX;
        self.stamp[t] += 1;
        true
    }
    fn root(&mut self, mut p: u32) -> u32 {
        while self.moved[p as usize] != p {
            let next = self.moved[self.moved[p as usize] as usize];
            self.moved[p as usize] = next;
            p = next;
        }
        p
    }
    /// How far the original points are from the triangles that replaced them.
    fn error(&mut self) -> f32 {
        let mut worst = 0_f64;
        let (mut ring, mut close, mut last) = (Vec::new(), Vec::new(), u32::MAX);
        for p in 0..self.points.len() as u32 {
            let root = self.root(p);
            if root == p {
                continue;
            }
            let at = self.points[p as usize];
            // The closest place may be on a triangle next to those it left.
            if last != root {
                self.neighbors(root, &mut ring);
                ring.push(root);
                close.clear();
                close.extend(ring.iter().flat_map(|p| &self.around[*p as usize]));
                close.sort_unstable();
                close.dedup();
                last = root;
            }
            let near = close.iter().map(|&t| {
                let [a, b, c] = self.corners(t).map(|i| self.points[i as usize]);
                distance_squared(at, a, b, c)
            });
            let near = near.fold(f64::INFINITY, f64::min);
            // All its triangles are gone. The place itself remains.
            worst = worst.max(if near.is_finite() {
                near
            } else {
                at.distance_squared(self.points[root as usize])
            });
        }
        worst.sqrt() as f32
    }
    fn indices(&self) -> Vec<u32> {
        let live = self.triangles.iter().filter(|t| **t != GONE);
        live.flatten().copied().collect()
    }
}
#[derive(Default)]
struct Work {
    pairs: Vec<(u32, u32)>,
    near: Vec<u32>,
    far: Vec<u32>,
}

fn distance_squared(p: DVec3, a: DVec3, b: DVec3, c: DVec3) -> f64 {
    let normal = (b - a).cross(c - a);
    let inside = |a: DVec3, b: DVec3| (b - a).cross(p - a).dot(normal) >= 0.;
    if normal != DVec3::ZERO && inside(a, b) && inside(b, c) && inside(c, a) {
        return (p - a).dot(normal).powi(2) / normal.length_squared();
    }
    let edge = |a: DVec3, b: DVec3| {
        let d = b - a;
        let t = ((p - a).dot(d) / d.length_squared().max(1e-300)).clamp(0., 1.);
        p.distance_squared(a + d * t)
    };
    edge(a, b).min(edge(b, c)).min(edge(c, a))
}

/// Versions with about a half, a quarter and so on of the triangles, as far as
/// the shape allows. The errors grow from one to the next. Empty for a mesh
/// that is already light or cannot be simplified.
pub fn lighter_meshes(positions: &[[f32; 3]], indices: &[u32]) -> Vec<LighterMesh> {
    /// Fewer triangles would hardly draw faster.
    const LEAST: usize = 48;
    let Some(mut net) = Net::new(positions, indices) else {
        return Vec::new();
    };
    let mut heap = BinaryHeap::new();
    let mut work = Work::default();
    let mut near = Vec::new();
    for p in 0..net.points.len() as u32 {
        net.neighbors(p, &mut near);
        heap.extend(near.iter().map(|&q| net.step(p, q)));
    }
    let mut result: Vec<LighterMesh> = Vec::new();
    let mut before = net.live;
    while before / 2 >= LEAST {
        let goal = before / 2;
        while net.live > goal {
            let Some(step) = heap.pop() else {
                break;
            };
            let now = [step.from, step.to].map(|p| net.stamp[p as usize]);
            if now != step.stamps || !net.collapse(step.from, step.to, &mut work) {
                continue;
            }
            net.neighbors(step.to, &mut near);
            for &q in &near {
                heap.push(net.step(step.to, q));
                heap.push(net.step(q, step.to));
            }
        }
        // Stop when the shape resists.
        if net.live * 4 > before * 3 {
            break;
        }
        before = net.live;
        let last = result.last().map_or(0., |l| l.error);
        result.push(LighterMesh {
            indices: net.indices(),
            error: net.error().max(last),
        });
    }
    result
}
