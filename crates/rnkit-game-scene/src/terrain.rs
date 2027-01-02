//! Hills and valleys of a 3D level as a grid of heights, with up to four
//! painted grounds. Saved inside the scene, so that a server needs no files.
use crate::{NodeId, SceneDocument, SceneError, SceneResult, SpriteImage, SurfaceUse};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};
use std::{collections::BTreeMap, io::Write, sync::Arc};

/// One of the grounds that a terrain is painted with.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TerrainLayer {
    /// The color of the ground, or a tint of its image.
    pub color: [u8; 3],
    pub roughness: u8,
    pub color_image: Option<SpriteImage>,
    pub normal_image: Option<SpriteImage>,
    /// Meters that one image covers.
    pub tile: f32,
}
impl Default for TerrainLayer {
    fn default() -> Self {
        Self::new([104, 128, 72])
    }
}
impl TerrainLayer {
    pub fn new(color: [u8; 3]) -> Self {
        Self {
            color,
            roughness: 235,
            color_image: None,
            normal_image: None,
            tile: 3.,
        }
    }
    pub fn images(&self) -> impl Iterator<Item = (&SpriteImage, bool)> {
        let color = self.color_image.iter().map(|i| (i, true));
        color.chain(self.normal_image.iter().map(|i| (i, false)))
    }
}

/// What a brush does to a terrain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sculpt {
    /// Meters up, or down if negative, in the middle of the brush.
    Raise(f32),
    /// Toward the average of the neighbors, from 0 to 1.
    Smooth(f32),
    /// Toward this height, from 0 to 1.
    Flatten { height: f32, amount: f32 },
    /// Cover with a layer, from 0 to 1.
    Paint { layer: u8, amount: f32 },
}

/// Vertices that an edit changed, from the first to the last of each axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerrainPatch {
    pub min: [u16; 2],
    pub max: [u16; 2],
}
impl TerrainPatch {
    pub fn union(self, other: Self) -> Self {
        Self {
            min: std::array::from_fn(|i| self.min[i].min(other.min[i])),
            max: std::array::from_fn(|i| self.max[i].max(other.max[i])),
        }
    }
}

/// The middle of the node is the middle of the terrain, and a new one is flat
/// at its height. Cloning shares the ground until it is edited.
#[derive(Clone, Debug, PartialEq)]
pub struct Terrain {
    size: f32,
    height: f32,
    cells: u16,
    pub layers: Vec<TerrainLayer>,
    heights: Arc<Vec<i16>>,
    /// Shares of the four layers. Empty while everything is the first.
    paint: Arc<Vec<[u8; 4]>>,
}
impl Default for Terrain {
    fn default() -> Self {
        Self::new(100., 20., 128).expect("valid defaults")
    }
}

const FIRST: [u8; 4] = [255, 0, 0, 0];

impl Terrain {
    pub const KEY: &'static str = "rnkit.terrain";
    pub const LIMIT: usize = 16;
    pub const LAYERS: usize = 4;
    pub const CELLS: [u16; 4] = [64, 128, 256, 512];

    /// A flat square of `size` meters that can rise and sink by `height`.
    /// More cells show smaller shapes.
    pub fn new(size: f32, height: f32, cells: u16) -> Result<Self, String> {
        let side = usize::from(cells) + 1;
        let terrain = Self {
            size,
            height,
            cells,
            layers: vec![
                TerrainLayer::new([104, 128, 72]),
                TerrainLayer::new([122, 116, 108]),
                TerrainLayer::new([142, 116, 82]),
                TerrainLayer::new([232, 236, 242]),
            ],
            heights: Arc::new(vec![0; side * side]),
            paint: Arc::default(),
        };
        terrain.validate()?;
        Ok(terrain)
    }
    pub fn validate(&self) -> Result<(), String> {
        if !(1. ..=10000.).contains(&self.size) {
            return Err("Set the size between 1 and 10000 meters.".into());
        }
        if !(0.1..=5000.).contains(&self.height) {
            return Err("Set the height between 0.1 and 5000 meters.".into());
        }
        if !Self::CELLS.contains(&self.cells) {
            return Err("Use 64, 128, 256 or 512 cells.".into());
        }
        if !(1..=Self::LAYERS).contains(&self.layers.len()) {
            return Err("Use one to four layers.".into());
        }
        if self
            .layers
            .iter()
            .any(|l| !(0.01..=10000.).contains(&l.tile))
        {
            return Err("Set the tile size of a layer between 0.01 and 10000 meters.".into());
        }
        let count = self.side() * self.side();
        if self.heights.len() != count || !(self.paint.is_empty() || self.paint.len() == count) {
            return Err("The ground does not match the number of cells.".into());
        }
        Ok(())
    }
    /// Length of an edge in meters.
    pub fn size(&self) -> f32 {
        self.size
    }
    /// Farthest up and down from the middle in meters.
    pub fn height(&self) -> f32 {
        self.height
    }
    pub fn cells(&self) -> u16 {
        self.cells
    }
    /// Vertices along an edge.
    pub fn side(&self) -> usize {
        usize::from(self.cells) + 1
    }
    pub fn cell_size(&self) -> f32 {
        self.size / f32::from(self.cells)
    }
    /// Stretch or squeeze. The shape stays the same in proportion.
    pub fn resize(&mut self, size: f32, height: f32) -> Result<(), String> {
        let mut next = self.clone();
        (next.size, next.height) = (size, height);
        next.validate()?;
        *self = next;
        Ok(())
    }
    /// The same ground with more or fewer cells.
    pub fn resample(&mut self, cells: u16) -> Result<(), String> {
        let mut next = Self::new(self.size, self.height, cells)?;
        next.layers = self.layers.clone();
        let side = next.side();
        let scale = f32::from(self.cells) / f32::from(cells);
        let old = self.side();
        let at = |i: usize| {
            let p = i as f32 * scale;
            let a = (p as usize).min(old - 2);
            (a, p - a as f32)
        };
        let mix = |x: usize, z: usize, read: &dyn Fn(usize) -> f32| {
            let ((x, u), (z, v)) = (at(x), at(z));
            let i = z * old + x;
            let near = read(i) * (1. - u) + read(i + 1) * u;
            let far = read(i + old) * (1. - u) + read(i + old + 1) * u;
            near * (1. - v) + far * v
        };
        next.heights = Arc::new(
            (0..side * side)
                .map(|i| mix(i % side, i / side, &|k| self.heights[k].into()).round() as i16)
                .collect(),
        );
        if !self.paint.is_empty() {
            next.paint = Arc::new(
                (0..side * side)
                    .map(|i| {
                        balance(std::array::from_fn(|c| {
                            mix(i % side, i / side, &|k| self.paint[k][c].into())
                        }))
                    })
                    .collect(),
            );
        }
        *self = next;
        Ok(())
    }

    fn unit(&self) -> f32 {
        self.height / f32::from(i16::MAX)
    }
    /// Height of a vertex in meters above the node.
    pub fn vertex_height(&self, x: usize, z: usize) -> f32 {
        f32::from(self.heights[z * self.side() + x]) * self.unit()
    }
    pub fn vertex(&self, x: usize, z: usize) -> Vec3 {
        let half = self.size * 0.5;
        let cell = self.cell_size();
        Vec3::new(
            x as f32 * cell - half,
            self.vertex_height(x, z),
            z as f32 * cell - half,
        )
    }
    /// Smooth direction of the surface at a vertex.
    pub fn vertex_normal(&self, x: usize, z: usize) -> Vec3 {
        let last = self.side() - 1;
        let (x0, x1) = (x.saturating_sub(1), (x + 1).min(last));
        let (z0, z1) = (z.saturating_sub(1), (z + 1).min(last));
        let cell = self.cell_size();
        let dx =
            (self.vertex_height(x1, z) - self.vertex_height(x0, z)) / ((x1 - x0) as f32 * cell);
        let dz =
            (self.vertex_height(x, z1) - self.vertex_height(x, z0)) / ((z1 - z0) as f32 * cell);
        Vec3::new(-dx, 1., -dz).normalize()
    }
    /// Shares of the layers at a vertex, 255 in total.
    pub fn vertex_paint(&self, x: usize, z: usize) -> [u8; 4] {
        self.paint
            .get(z * self.side() + x)
            .copied()
            .unwrap_or(FIRST)
    }
    /// Lowest and highest point in meters above the node.
    pub fn range(&self) -> (f32, f32) {
        let (lo, hi) = self
            .heights
            .iter()
            .fold((i16::MAX, i16::MIN), |(a, b), &h| (a.min(h), b.max(h)));
        (f32::from(lo) * self.unit(), f32::from(hi) * self.unit())
    }
    /// Height and direction of the ground at a place relative to the node,
    /// exactly as collisions see it. None outside.
    pub fn ground(&self, x: f32, z: f32) -> Option<(f32, Vec3)> {
        let cell = self.cell_size();
        let half = self.size * 0.5;
        let (u, v) = ((x + half) / cell, (z + half) / cell);
        let limit = f32::from(self.cells);
        if !(0. ..=limit).contains(&u) || !(0. ..=limit).contains(&v) {
            return None;
        }
        let last = usize::from(self.cells) - 1;
        let (i, j) = ((u as usize).min(last), (v as usize).min(last));
        let (u, v) = (u - i as f32, v - j as f32);
        let near = self.vertex_height(i + 1, j);
        let far = self.vertex_height(i, j + 1);
        // Two triangles that share the edge between those corners.
        let (y, dx, dz) = if u + v <= 1. {
            let a = self.vertex_height(i, j);
            (a + (near - a) * u + (far - a) * v, near - a, far - a)
        } else {
            let b = self.vertex_height(i + 1, j + 1);
            let (dx, dz) = (b - far, b - near);
            (b - dx * (1. - u) - dz * (1. - v), dx, dz)
        };
        Some((y, Vec3::new(-dx / cell, 1., -dz / cell).normalize()))
    }
    /// Where a ray relative to the node first meets the ground from above.
    pub fn raycast(&self, from: Vec3, direction: Vec3) -> Option<Vec3> {
        let direction = direction.try_normalize()?;
        let half = self.size * 0.5;
        // The part of the ray inside the box around the terrain.
        let (lo, hi) = self.range();
        let min = Vec3::new(-half, lo - 0.01, -half);
        let max = Vec3::new(half, hi + 0.01, half);
        let inverse = direction.recip();
        let (a, b) = ((min - from) * inverse, (max - from) * inverse);
        let near = a.min(b).max_element().max(0.);
        let far = a.max(b).min_element();
        if near.is_nan() || far.is_nan() || near > far {
            return None;
        }
        let above = |t: f32| {
            let p = from + direction * t;
            let x = p.x.clamp(-half, half);
            let z = p.z.clamp(-half, half);
            self.ground(x, z).map(|(y, _)| p.y - y)
        };
        let step = self.cell_size() * 0.5;
        let mut last = near;
        if above(near)? < 0. {
            return None;
        }
        let mut t = near;
        while t < far {
            t = (t + step).min(far);
            if above(t)? <= 0. {
                let (mut a, mut b) = (last, t);
                for _ in 0..20 {
                    let middle = (a + b) * 0.5;
                    if above(middle)? > 0. {
                        a = middle;
                    } else {
                        b = middle;
                    }
                }
                return Some(from + direction * b);
            }
            last = t;
        }
        None
    }

    /// Apply a round, soft brush at a place relative to the node. Returns what
    /// changed.
    pub fn sculpt(&mut self, at: Vec2, radius: f32, tool: Sculpt) -> Option<TerrainPatch> {
        if !at.is_finite() || !(radius > 0. && radius.is_finite()) {
            return None;
        }
        let cell = self.cell_size();
        let half = self.size * 0.5;
        let last = f32::from(self.cells);
        let low = ((at - radius + half) / cell).ceil().max(Vec2::ZERO);
        let high = ((at + radius + half) / cell).floor().min(Vec2::splat(last));
        if low.cmpgt(high).any() {
            return None;
        }
        let side = self.side();
        let unit = self.unit();
        let (x0, x1) = (low.x as usize, high.x as usize);
        let (z0, z1) = (low.y as usize, high.y as usize);
        let before = self.heights.clone();
        let mut patch: Option<TerrainPatch> = None;
        for z in z0..=z1 {
            for x in x0..=x1 {
                let place = Vec2::new(x as f32, z as f32) * cell - half;
                let edge = 1. - place.distance(at) / radius;
                if edge <= 0. {
                    continue;
                }
                let soft = edge * edge * (3. - 2. * edge);
                let i = z * side + x;
                let changed = if let Sculpt::Paint { layer, amount } = tool {
                    self.cover(i, layer, (amount * soft).clamp(0., 1.))
                } else {
                    let old = f32::from(before[i]);
                    let new = match tool {
                        Sculpt::Raise(meters) => old + meters / unit * soft,
                        Sculpt::Flatten { height, amount } => {
                            old + (height / unit - old) * (amount * soft).clamp(0., 1.)
                        }
                        Sculpt::Smooth(amount) => {
                            let read = |x: usize, z: usize| f32::from(before[z * side + x]);
                            let (l, r) = (x.saturating_sub(1), (x + 1).min(side - 1));
                            let (t, b) = (z.saturating_sub(1), (z + 1).min(side - 1));
                            let mean = (read(l, z) + read(r, z) + read(x, t) + read(x, b)) * 0.25;
                            old + (mean - old) * (amount * soft).clamp(0., 1.)
                        }
                        Sculpt::Paint { .. } => unreachable!("handled above"),
                    };
                    let limit = f32::from(i16::MAX);
                    let new = new.round().clamp(-limit, limit) as i16;
                    let changed = new != before[i];
                    if changed {
                        Arc::make_mut(&mut self.heights)[i] = new;
                    }
                    changed
                };
                if changed {
                    let own = TerrainPatch {
                        min: [x as u16, z as u16],
                        max: [x as u16, z as u16],
                    };
                    patch = Some(patch.map_or(own, |p| p.union(own)));
                }
            }
        }
        patch
    }
    fn cover(&mut self, i: usize, layer: u8, amount: f32) -> bool {
        let layer = usize::from(layer);
        if layer >= self.layers.len() || amount <= 0. {
            return false;
        }
        if self.paint.is_empty() {
            if layer == 0 {
                return false;
            }
            self.paint = Arc::new(vec![FIRST; self.heights.len()]);
        }
        let old = self.paint[i];
        let mut share = old.map(f32::from);
        for (c, s) in share.iter_mut().enumerate() {
            let goal = if c == layer { 255. } else { 0. };
            *s += (goal - *s) * amount;
        }
        let mut new = balance(share);
        if new == old && old[layer] < 255 {
            // Even the softest brush gets there in the end.
            let other = (0..4)
                .filter(|&c| c != layer)
                .max_by_key(|&c| old[c])
                .unwrap_or(0);
            new[other] -= 1;
            new[layer] += 1;
        }
        if new == old {
            return false;
        }
        Arc::make_mut(&mut self.paint)[i] = new;
        true
    }
    /// Paint steep ground with the second layer and the rest with the first,
    /// as a start. `degrees` is where the ground is half of each.
    pub fn paint_slopes(&mut self, degrees: f32) {
        if self.layers.len() < 2 {
            return;
        }
        let side = self.side();
        self.paint = Arc::new(
            (0..side * side)
                .map(|i| {
                    let slope = self.vertex_normal(i % side, i / side).y.acos().to_degrees();
                    let steep = ((slope - degrees) / 12. + 0.5).clamp(0., 1.) * 255.;
                    balance([255. - steep, steep, 0., 0.])
                })
                .collect(),
        );
    }
    /// Set each height with a function of the place in meters, such as noise.
    pub fn shape(&mut self, mut height: impl FnMut(Vec2) -> f32) {
        let side = self.side();
        let (cell, half) = (self.cell_size(), self.size * 0.5);
        let limit = f32::from(i16::MAX);
        let heights = (0..side * side).map(|i| {
            let at = Vec2::new((i % side) as f32, (i / side) as f32) * cell - half;
            let y = height(at) / self.unit();
            if y.is_finite() {
                y.round().clamp(-limit, limit) as i16
            } else {
                0
            }
        });
        self.heights = Arc::new(heights.collect());
    }
    /// Rolling hills that are the same for the same seed.
    pub fn hills(&mut self, seed: u32, width: f32, rise: f32) {
        let corner = |x: i32, z: i32| {
            let mut n = seed
                .wrapping_add((x as u32).wrapping_mul(0x9E37_79B1))
                .wrapping_add((z as u32).wrapping_mul(0x85EB_CA77));
            n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
            n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
            (n ^ (n >> 15)) as f32 / u32::MAX as f32 * 2. - 1.
        };
        let noise = |p: Vec2| {
            let base = p.floor();
            let f = p - base;
            let f = f * f * f * (f * (f * 6. - 15.) + 10.);
            let (x, z) = (base.x as i32, base.y as i32);
            let near = corner(x, z) * (1. - f.x) + corner(x + 1, z) * f.x;
            let far = corner(x, z + 1) * (1. - f.x) + corner(x + 1, z + 1) * f.x;
            near * (1. - f.y) + far * f.y
        };
        let width = width.max(0.01);
        self.shape(|at| {
            let mut p = at / width + 0.37;
            let (mut sum, mut part) = (0., 0.55);
            for _ in 0..5 {
                sum += noise(p) * part;
                part *= 0.45;
                p = Vec2::new(p.x * 0.8 - p.y * 0.6, p.x * 0.6 + p.y * 0.8) * 2.03;
            }
            sum * rise
        });
    }
    /// Whether both have the same ground in memory, without comparing it.
    pub fn same_ground(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.heights, &other.heights)
            && Arc::ptr_eq(&self.paint, &other.paint)
            && self.size == other.size
            && self.height == other.height
    }
    /// Whether the ground is the same inside a rectangle relative to the node.
    pub fn same_between(&self, other: &Self, low: Vec2, high: Vec2) -> bool {
        if self.same_ground(other) {
            return true;
        }
        if (self.size, self.height, self.cells) != (other.size, other.height, other.cells) {
            return false;
        }
        let side = self.side();
        let cell = |v: f32| (v / self.size + 0.5) * f32::from(self.cells);
        let from = |v: f32| (cell(v).floor() - 1.).max(0.) as usize;
        let to = |v: f32| ((cell(v).ceil() + 1.).max(0.) as usize).min(side - 1);
        (from(low.y)..=to(high.y)).all(|z| {
            let (a, b) = (z * side + from(low.x), z * side + to(high.x));
            a > b
                || self.heights[a..=b] == other.heights[a..=b]
                    && (Arc::ptr_eq(&self.paint, &other.paint)
                        || (from(low.x)..=to(high.x))
                            .all(|x| self.vertex_paint(x, z) == other.vertex_paint(x, z)))
        })
    }
    /// Raw heights by rows along Z, from -32767 to 32767.
    pub fn raw_heights(&self) -> &[i16] {
        &self.heights
    }

    pub(crate) fn read(
        id: NodeId,
        node: &crate::Node,
        value: &serde_json::Value,
    ) -> SceneResult<()> {
        let fail =
            |e: String| SceneError::Component(id, format!("{:?} · {} ({e})", node.name, Self::KEY));
        // The value was checked when it was saved. Parsing it again on each
        // edit would unpack the whole ground, so look at the outline only.
        let stored = Stored::deserialize(value).map_err(|e| fail(e.to_string()))?;
        stored.check().map_err(fail)?;
        for key in [
            crate::PRIMITIVE_KEY,
            crate::Model3D::KEY,
            crate::Sprite2D::KEY,
            crate::WidgetData::KEY,
        ] {
            if node.components.contains_key(key) {
                return Err(fail(format!("Use an object of its own, without {key}.")));
            }
        }
        Ok(())
    }
}
impl SceneDocument {
    /// Images of all terrain layers and what they are used for.
    pub(crate) fn terrain_images(
        &self,
        images: &mut BTreeMap<crate::AssetId, SurfaceUse>,
    ) -> SceneResult<()> {
        for (id, node) in self.nodes() {
            let Some(value) = node.components.get(Terrain::KEY) else {
                continue;
            };
            let stored = Stored::deserialize(value)
                .map_err(|e| SceneError::Component(id, format!("{} ({e})", Terrain::KEY)))?;
            for (image, color) in stored.layers.iter().flat_map(TerrainLayer::images) {
                images
                    .entry(image.id.clone())
                    .or_default()
                    .merge(SurfaceUse {
                        color,
                        normal: !color,
                        detail: false,
                    });
            }
        }
        Ok(())
    }
}

/// Whole numbers with the exact total of 255.
fn balance(share: [f32; 4]) -> [u8; 4] {
    let total = share.iter().sum::<f32>().max(1e-3);
    let mut out = share.map(|s| (s.max(0.) / total * 255.).floor() as u8);
    let rest = 255 - out.iter().map(|v| u32::from(*v)).sum::<u32>();
    let largest = (0..4)
        .max_by(|&a, &b| share[a].total_cmp(&share[b]))
        .unwrap_or(0);
    out[largest] += rest as u8;
    out
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    size: f32,
    height: f32,
    cells: u16,
    layers: Vec<TerrainLayer>,
    /// Compressed changes from one vertex to the next. Empty is flat.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    heights: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    paint: String,
}
impl Stored {
    fn check(&self) -> Result<(), String> {
        let flat = Terrain {
            size: self.size,
            height: self.height,
            cells: self.cells,
            layers: self.layers.clone(),
            heights: Arc::default(),
            paint: Arc::default(),
        };
        if !Terrain::CELLS.contains(&self.cells) {
            return flat.validate();
        }
        // More than the ground can ever need is not a terrain.
        if self.heights.len().max(self.paint.len()) > flat.side() * flat.side() * 6 + 1024 {
            return Err("The ground does not match the number of cells.".into());
        }
        let checked = Terrain {
            heights: Arc::new(vec![0; flat.side() * flat.side()]),
            ..flat
        };
        checked.validate()
    }
}
fn pack(bytes: &[u8]) -> String {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    // Writing to memory cannot fail.
    let _ = encoder.write_all(bytes);
    base64(&encoder.finish().unwrap_or_default())
}
fn unpack(text: &str, length: usize) -> Result<Vec<u8>, String> {
    let bad = || "The saved ground is damaged.".to_owned();
    let bytes = unbase64(text).ok_or_else(bad)?;
    let mut out = Vec::with_capacity(length);
    // One byte more than expected shows a file of the wrong size without
    // unpacking an endless one.
    let decoder = flate2::read::ZlibDecoder::new(bytes.as_slice());
    std::io::Read::read_to_end(
        &mut std::io::Read::take(decoder, length as u64 + 1),
        &mut out,
    )
    .map_err(|_| bad())?;
    if out.len() != length {
        return Err(bad());
    }
    Ok(out)
}
const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let n = part
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= part.len() {
                DIGITS[(n >> (18 - 6 * i)) as usize & 63] as char
            } else {
                '='
            });
        }
    }
    out
}
fn unbase64(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let last = text.len() / 4;
    for (i, part) in text.as_chunks::<4>().0.iter().enumerate() {
        let pad = part.iter().rev().take_while(|c| **c == b'=').count();
        if pad > 2 || pad > 0 && i + 1 != last {
            return None;
        }
        let mut n = 0u32;
        for &c in &part[..4 - pad] {
            let digit = match c {
                b'A'..=b'Z' => c - b'A',
                b'a'..=b'z' => c - b'a' + 26,
                b'0'..=b'9' => c - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                _ => return None,
            };
            n = n << 6 | u32::from(digit);
        }
        n <<= 6 * pad;
        out.extend_from_slice(&n.to_be_bytes()[1..4 - pad]);
    }
    Some(out)
}

impl Serialize for Terrain {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let heights = if self.heights.iter().all(|h| *h == 0) {
            String::new()
        } else {
            // High and low bytes apart, which compresses best.
            let side = self.side();
            let steps: Vec<i16> = (0..self.heights.len())
                .map(|i| self.heights[i].wrapping_sub(guess(&self.heights, i, side)))
                .collect();
            let high = steps.iter().map(|s| s.to_be_bytes()[0]);
            let low = steps.iter().map(|s| s.to_be_bytes()[1]);
            pack(&high.chain(low).collect::<Vec<_>>())
        };
        let paint = if self.paint.iter().all(|p| *p == FIRST) {
            String::new()
        } else {
            let plane = |c: usize| self.paint.iter().map(move |p| p[c]);
            pack(&(1..4).flat_map(plane).collect::<Vec<_>>())
        };
        Stored {
            size: self.size,
            height: self.height,
            cells: self.cells,
            layers: self.layers.clone(),
            heights,
            paint,
        }
        .serialize(serializer)
    }
}
/// What the vertices before this one suggest.
fn guess(heights: &[i16], i: usize, side: usize) -> i16 {
    let (x, z) = (i % side, i / side);
    match (x, z) {
        (0, 0) => 0,
        (_, 0) => heights[i - 1],
        (0, _) => heights[i - side],
        _ => heights[i - 1]
            .wrapping_add(heights[i - side])
            .wrapping_sub(heights[i - side - 1]),
    }
}
impl<'de> Deserialize<'de> for Terrain {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let stored = Stored::deserialize(deserializer)?;
        stored.check().map_err(D::Error::custom)?;
        let mut terrain =
            Self::new(stored.size, stored.height, stored.cells).map_err(D::Error::custom)?;
        terrain.layers = stored.layers;
        let side = terrain.side();
        let count = side * side;
        if !stored.heights.is_empty() {
            let bytes = unpack(&stored.heights, count * 2).map_err(D::Error::custom)?;
            let mut heights = vec![0i16; count];
            for i in 0..count {
                let step = i16::from_be_bytes([bytes[i], bytes[count + i]]);
                heights[i] = guess(&heights, i, side).wrapping_add(step);
            }
            terrain.heights = Arc::new(heights);
        }
        if !stored.paint.is_empty() {
            let bytes = unpack(&stored.paint, count * 3).map_err(D::Error::custom)?;
            let paint = (0..count)
                .map(|i| {
                    let [b, c, d] = [0, 1, 2].map(|k| bytes[count * k + i]);
                    let rest = u32::from(b) + u32::from(c) + u32::from(d);
                    let first = 255u32.checked_sub(rest)?;
                    Some([first as u8, b, c, d])
                })
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| D::Error::custom("The saved ground is damaged."))?;
            terrain.paint = Arc::new(paint);
        }
        terrain.validate().map_err(D::Error::custom)?;
        Ok(terrain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;

    fn hills() -> Terrain {
        let mut t = Terrain::new(200., 30., 128).unwrap();
        t.hills(7, 60., 18.);
        t
    }
    #[test]
    fn ground_survives_saving_and_stays_small() {
        let mut t = hills();
        t.paint_slopes(24.);
        let text = serde_json::to_string(&t).unwrap();
        assert!(text.len() < 60_000, "{} bytes", text.len());
        let back: Terrain = serde_json::from_str(&text).unwrap();
        assert_eq!(back, t);
        assert_eq!(serde_json::to_string(&back).unwrap(), text);
        // A new one needs no data at all.
        let flat = serde_json::to_string(&Terrain::default()).unwrap();
        assert!(flat.len() < 700 && !flat.contains("heights"), "{flat}");
        let value = serde_json::to_value(&t).unwrap();
        for (key, wrong) in [
            ("heights", json!("abc")),
            ("heights", json!("####")),
            ("heights", json!(base64(b"nothing"))),
            ("paint", json!(pack(&vec![200; 129 * 129 * 3]))),
            ("cells", json!(100)),
            ("size", json!(0)),
            ("layers", json!([])),
        ] {
            let mut broken = value.clone();
            broken[key] = wrong;
            assert!(serde_json::from_value::<Terrain>(broken).is_err(), "{key}");
        }
        for length in 0..70 {
            let bytes: Vec<u8> = (0..length).map(|i: u8| i.wrapping_mul(37)).collect();
            assert_eq!(unbase64(&base64(&bytes)).unwrap(), bytes);
        }
    }
    #[test]
    fn brushes_change_only_what_they_touch() {
        let mut t = Terrain::new(64., 10., 64).unwrap();
        let shared = t.clone();
        let patch = t.sculpt(Vec2::ZERO, 5., Sculpt::Raise(2.)).unwrap();
        assert!((t.ground(0., 0.).unwrap().0 - 2.).abs() < 1e-3);
        assert_eq!(t.ground(6., 0.).unwrap().0, 0.);
        assert!(patch.min[0] >= 27 && patch.max[0] <= 37, "{patch:?}");
        assert_eq!(shared.range(), (0., 0.), "a copy keeps its ground");
        // It never passes the limit.
        for _ in 0..20 {
            t.sculpt(Vec2::ZERO, 5., Sculpt::Raise(2.));
        }
        assert!((t.range().1 - 10.).abs() < 1e-3);
        for _ in 0..60 {
            t.sculpt(Vec2::ZERO, 8., Sculpt::Smooth(1.));
        }
        assert!(t.range().1 < 6., "{:?}", t.range());
        let tool = Sculpt::Flatten {
            height: -1.,
            amount: 1.,
        };
        for _ in 0..40 {
            t.sculpt(Vec2::ZERO, 4., tool);
        }
        assert!((t.ground(0.5, 0.5).unwrap().0 + 1.).abs() < 0.01);
        // Paint reaches full strength even with a very soft brush.
        assert!(
            t.sculpt(
                Vec2::ZERO,
                3.,
                Sculpt::Paint {
                    layer: 0,
                    amount: 1.
                }
            )
            .is_none()
        );
        for _ in 0..2000 {
            t.sculpt(
                Vec2::ZERO,
                3.,
                Sculpt::Paint {
                    layer: 2,
                    amount: 0.004,
                },
            );
        }
        assert_eq!(t.vertex_paint(32, 32), [0, 0, 255, 0]);
        assert_eq!(t.vertex_paint(0, 0), [255, 0, 0, 0]);
        assert!(t.sculpt(Vec2::splat(500.), 3., Sculpt::Raise(1.)).is_none());
        assert!(t.sculpt(Vec2::NAN, 3., Sculpt::Raise(1.)).is_none());
    }
    #[test]
    fn rays_find_the_same_ground_as_queries() {
        let t = hills();
        for i in 0..200 {
            let a = i as f32 * 0.31;
            let from = Vec3::new(a.cos() * 80., 60., a.sin() * 80.);
            let to = Vec3::new((a * 3.).sin() * 50., -20., (a * 2.).cos() * 50.);
            let hit = t.raycast(from, to - from).unwrap();
            let (y, normal) = t.ground(hit.x, hit.z).unwrap();
            assert!((hit.y - y).abs() < 0.01, "{hit} {y}");
            assert!(normal.y > 0.);
        }
        assert!(t.raycast(Vec3::Y * 60., Vec3::Y).is_none());
        assert!(t.raycast(Vec3::new(900., 5., 0.), Vec3::X).is_none());
        assert_eq!(t.ground(101., 0.), None);
        // Triangles meet without a step.
        for i in 0..400 {
            let x = i as f32 * 0.21 - 42.;
            let (a, b) = (
                t.ground(x, 3.).unwrap().0,
                t.ground(x + 1e-3, 3.).unwrap().0,
            );
            assert!((a - b).abs() < 0.02);
        }
    }
    #[test]
    fn more_cells_keep_the_shape() {
        let mut t = hills();
        t.paint_slopes(20.);
        let before = t.clone();
        t.resample(256).unwrap();
        assert_eq!(t.cells(), 256);
        for i in 0..50 {
            let (x, z) = (i as f32 * 3. - 75., 40. - i as f32);
            let (a, b) = (before.ground(x, z).unwrap().0, t.ground(x, z).unwrap().0);
            assert!((a - b).abs() < 0.25, "{a} {b}");
        }
        t.resize(400., 60.).unwrap();
        assert!((t.range().1 - before.range().1 * 2.).abs() < 0.01);
        assert!(t.resample(100).is_err() && t.resize(-1., 1.).is_err());
        assert_eq!(t.cells(), 256);
    }

    /// The world of `rnkit game init --player --landscape`.
    fn landscape() -> SceneDocument {
        let mut ground = Terrain::new(200., 30., 128).unwrap();
        ground.hills(23, 62., 13.);
        // A level place to start, a path to the lake, and the lake itself.
        for _ in 0..4 {
            let level = Sculpt::Flatten {
                height: 1.5,
                amount: 1.,
            };
            ground.sculpt(Vec2::ZERO, 22., level);
            let bed = Sculpt::Flatten {
                height: -5.,
                amount: 0.8,
            };
            ground.sculpt(Vec2::new(14., -46.), 34., bed);
        }
        for _ in 0..3 {
            ground.sculpt(Vec2::new(4., -18.), 16., Sculpt::Smooth(1.));
        }
        ground.paint_slopes(27.);
        for i in 0..24 {
            let z = 7. - i as f32 * 1.5;
            let at = Vec2::new((z * 0.16).sin() * 3. - z * 0.14, z);
            for _ in 0..2 {
                ground.sculpt(
                    at,
                    2.6,
                    Sculpt::Paint {
                        layer: 2,
                        amount: 1.,
                    },
                );
            }
        }
        let start = ground.ground(0., 0.).unwrap().0;
        let mut doc = SceneDocument::new("Landscape").unwrap();
        doc.edit(|e| {
            let id = e.insert("Ground", None)?;
            let node = e.node(id)?;
            node.set(Terrain::KEY, &ground)?;
            node.set(
                crate::Body::KEY,
                crate::Body::fixed(crate::BodySpace::Spatial),
            )?;
            let id = e.insert("Grass", None)?;
            let node = e.node(id)?;
            node.local.scale = Vec3::new(200., 1., 200.);
            node.set(crate::Scatter3D::KEY, crate::Scatter3D::default())?;
            let id = e.insert("Lake", None)?;
            let node = e.node(id)?;
            node.local.translation.y = -1.2;
            node.local.scale = Vec3::new(200., 1., 200.);
            node.set(crate::Water3D::KEY, crate::Water3D::default())?;
            let id = e.insert("Sun", None)?;
            let node = e.node(id)?;
            node.local.translation.y = 12.;
            node.local.rotation = glam::Quat::from_rotation_arc(
                Vec3::NEG_Z,
                Vec3::new(-0.62, -0.55, -0.42).normalize(),
            );
            let mut sun = crate::Light3D::sun();
            sun.color = [255, 240, 218];
            node.set(crate::Light3D::KEY, sun)?;
            let id = e.insert("World", None)?;
            let node = e.node(id)?;
            let sky = crate::Environment {
                sky: true,
                ..crate::Environment::default()
            };
            node.set(crate::Environment::KEY, sky)?;
            node.set(crate::Picture::KEY, crate::Picture::default())?;
            let player = include_bytes!("../presets/player-3d.scene");
            let player = SceneDocument::parse(player)?;
            let (_, source) = player
                .nodes()
                .find(|(_, n)| n.components.contains_key(crate::Character::KEY))
                .expect("a player in the preset");
            let id = e.insert("Player", None)?;
            let node = e.node(id)?;
            *node = source.clone();
            node.local.translation = Vec3::new(0., start + 0.92, 0.);
            Ok(())
        })
        .unwrap();
        doc
    }
    #[test]
    fn the_landscape_preset_is_what_the_code_makes() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/presets/player-land.scene");
        let doc = landscape();
        if std::env::var_os("RNKIT_WRITE_PRESETS").is_some() {
            std::fs::write(path, doc.bytes().unwrap()).unwrap();
        }
        // Compressed data may differ between versions, the ground may not.
        let saved = SceneDocument::load(path).unwrap();
        let parts = |doc: &SceneDocument| {
            doc.nodes()
                .map(|(id, n)| {
                    let ground: Option<Terrain> = n.read(Terrain::KEY).unwrap();
                    let mut rest = n.components.clone();
                    rest.remove(Terrain::KEY);
                    (id, n.name.clone(), n.local, ground, rest)
                })
                .collect::<Vec<_>>()
        };
        assert!(
            parts(&saved) == parts(&doc),
            "Run this test once with RNKIT_WRITE_PRESETS=1."
        );
    }
}
