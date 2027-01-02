//! Texture compression that graphics cards read directly, a quarter of the
//! memory of plain colors. BC7 and BC5 for computers, ASTC for phones. Each
//! format is used in one well understood mode, and can be read back on the
//! rare device that does not know it.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockFormat {
    /// Colors with opacity.
    Bc7,
    /// The two directions of a bump. The renderer computes the third.
    Bc5,
    /// Everything on phones.
    Astc4x4,
}
pub type Texel = [u8; 4];
type Vec4 = [f32; 4];

impl BlockFormat {
    pub fn encode(self, block: &[Texel; 16]) -> [u8; 16] {
        match self {
            Self::Bc7 => bc7(block),
            Self::Bc5 => {
                let mut out = [0; 16];
                out[..8].copy_from_slice(&bc4(&block.map(|p| p[0])));
                out[8..].copy_from_slice(&bc4(&block.map(|p| p[1])));
                out
            }
            Self::Astc4x4 => astc(block),
        }
    }
    /// Only for blocks made here.
    pub fn decode(self, data: &[u8; 16]) -> [Texel; 16] {
        match self {
            Self::Bc7 => read_bc7(data),
            Self::Bc5 => {
                let (x, y) = (read_bc4(&data[..8]), read_bc4(&data[8..]));
                std::array::from_fn(|i| {
                    let [a, b] = [x[i], y[i]].map(|v| v as f32 / 127.5 - 1.);
                    let z = (1. - a * a - b * b).max(0.).sqrt();
                    [x[i], y[i], ((z + 1.) * 127.5).round() as u8, 255]
                })
            }
            Self::Astc4x4 => read_astc(data),
        }
    }
}

fn dot(a: Vec4, b: Vec4) -> f32 {
    (0..4).map(|i| a[i] * b[i]).sum()
}
/// The line through the colors that is closest to all of them, from its
/// first to its last color.
fn line(points: &[Vec4; 16]) -> [Vec4; 2] {
    let mean: Vec4 = std::array::from_fn(|c| points.iter().map(|p| p[c]).sum::<f32>() / 16.);
    let away = points.map(|p| std::array::from_fn::<f32, 4, _>(|c| p[c] - mean[c]));
    let mut spread = [[0.; 4]; 4];
    for p in &away {
        for (row, a) in spread.iter_mut().zip(p) {
            for (cell, b) in row.iter_mut().zip(p) {
                *cell += a * b;
            }
        }
    }
    // Start with the color farthest from the average.
    let mut axis = away
        .into_iter()
        .max_by(|a, b| dot(*a, *a).total_cmp(&dot(*b, *b)))
        .unwrap_or_default();
    for _ in 0..6 {
        let next: Vec4 = spread.map(|row| dot(row, axis));
        let length = dot(next, next).sqrt();
        if length < 1e-6 {
            break;
        }
        axis = next.map(|v| v / length);
    }
    let size = dot(axis, axis).sqrt();
    if size < 1e-6 {
        return [mean; 2];
    }
    axis = axis.map(|v| v / size);
    let (mut lo, mut hi) = (0f32, 0f32);
    for p in &away {
        let t = dot(*p, axis);
        (lo, hi) = (lo.min(t), hi.max(t));
    }
    [lo, hi].map(|t| std::array::from_fn(|c| (mean[c] + axis[c] * t).clamp(0., 255.)))
}
/// The best ends for given places between them, from 0 to 1.
fn refit(points: &[Vec4; 16], places: &[f32; 16]) -> Option<[Vec4; 2]> {
    let (mut aa, mut ab, mut bb) = (0., 0., 0.);
    let (mut a, mut b) = ([0.; 4], [0.; 4]);
    for (p, &t) in points.iter().zip(places) {
        let s = 1. - t;
        aa += s * s;
        ab += s * t;
        bb += t * t;
        for c in 0..4 {
            a[c] += s * p[c];
            b[c] += t * p[c];
        }
    }
    let det = aa * bb - ab * ab;
    if det.abs() < 1e-4 {
        return None;
    }
    let first = std::array::from_fn(|c| ((bb * a[c] - ab * b[c]) / det).clamp(0., 255.));
    let last = std::array::from_fn(|c| ((aa * b[c] - ab * a[c]) / det).clamp(0., 255.));
    Some([first, last])
}
/// The closest of the colors that a block can show for each texel.
fn choose<const N: usize>(points: &[Vec4; 16], palette: &[Vec4; N]) -> ([u8; 16], f32) {
    let mut total = 0.;
    let indices = points.map(|p| {
        let (index, error) = palette
            .iter()
            .map(|c| (0..4).map(|i| (p[i] - c[i]).powi(2)).sum::<f32>())
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or_default();
        total += error;
        index as u8
    });
    (indices, total)
}
fn floats(block: &[Texel; 16]) -> [Vec4; 16] {
    block.map(|p| p.map(f32::from))
}

struct Bits(u128, u32);
impl Bits {
    fn put(&mut self, value: u32, count: u32) {
        self.0 |= u128::from(value) << self.1;
        self.1 += count;
    }
    fn take(&mut self, count: u32) -> u32 {
        let value = (self.0 >> self.1) as u32 & ((1 << count) - 1);
        self.1 += count;
        value
    }
}

// BC7 mode 6. One line of 16 steps through the block, ends of 8 bits.
const STEPS: [u32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];
fn bc7_palette(ends: [[u8; 4]; 2]) -> [Texel; 16] {
    STEPS.map(|w| {
        std::array::from_fn(|c| {
            let [a, b] = [ends[0][c], ends[1][c]].map(u32::from);
            (((64 - w) * a + w * b + 32) >> 6) as u8
        })
    })
}
fn bc7(block: &[Texel; 16]) -> [u8; 16] {
    let points = floats(block);
    let mut best = (f32::INFINITY, [[0u8; 4]; 2], [0u8; 16]);
    let mut ends = line(&points);
    let opaque = block.iter().all(|p| p[3] == 255);
    for _ in 0..3 {
        let before = best.0;
        for low in 0..4u8 {
            // Opaque must stay exactly opaque.
            if opaque && low != 3 {
                continue;
            }
            let bit = [low & 1, low >> 1];
            let rounded: [[u8; 4]; 2] = std::array::from_fn(|e| {
                ends[e].map(|v| {
                    let half = ((v - f32::from(bit[e])) / 2.).round().clamp(0., 127.);
                    (half as u8) << 1 | bit[e]
                })
            });
            let palette = bc7_palette(rounded).map(|c| c.map(f32::from));
            let (indices, error) = choose(&points, &palette);
            if error < best.0 {
                best = (error, rounded, indices);
            }
        }
        if best.0 >= before || best.0 == 0. {
            break;
        }
        let places = best.2.map(|i| STEPS[i as usize] as f32 / 64.);
        match refit(&points, &places) {
            Some(next) => ends = next,
            None => break,
        }
    }
    let (_, mut ends, mut indices) = best;
    // The highest bit of the first index is not stored.
    if indices[0] >= 8 {
        ends.swap(0, 1);
        indices = indices.map(|i| 15 - i);
    }
    let mut bits = Bits(0, 0);
    bits.put(1 << 6, 7);
    for (a, b) in ends[0].into_iter().zip(ends[1]) {
        bits.put(u32::from(a >> 1), 7);
        bits.put(u32::from(b >> 1), 7);
    }
    bits.put(u32::from(ends[0][0] & 1), 1);
    bits.put(u32::from(ends[1][0] & 1), 1);
    for (i, index) in indices.into_iter().enumerate() {
        bits.put(u32::from(index), if i == 0 { 3 } else { 4 });
    }
    bits.0.to_le_bytes()
}
fn read_bc7(data: &[u8; 16]) -> [Texel; 16] {
    let mut bits = Bits(u128::from_le_bytes(*data), 7);
    let mut ends = [[0u8; 4]; 2];
    for c in 0..4 {
        for end in &mut ends {
            end[c] = (bits.take(7) << 1) as u8;
        }
    }
    for end in &mut ends {
        let low = bits.take(1) as u8;
        end.iter_mut().for_each(|v| *v |= low);
    }
    let palette = bc7_palette(ends);
    std::array::from_fn(|i| palette[bits.take(if i == 0 { 3 } else { 4 }) as usize])
}

// BC4, one channel with eight steps. BC5 is two of them.
fn bc4_palette(a: u8, b: u8) -> [u8; 8] {
    let (x, y) = (u32::from(a), u32::from(b));
    std::array::from_fn(|i| match i as u32 {
        0 => a,
        1 => b,
        i if a > b => (((8 - i) * x + (i - 1) * y + 3) / 7) as u8,
        6 => 0,
        7 => 255,
        i => (((6 - i) * x + (i - 1) * y + 2) / 5) as u8,
    })
}
fn bc4(values: &[u8; 16]) -> [u8; 8] {
    let (lo, hi) = values
        .iter()
        .fold((255u8, 0u8), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    let mut best = (u32::MAX, hi, lo, [0u8; 16]);
    // Slightly closer ends often fit the values between them better.
    let room = ((hi - lo) / 16).min(4);
    for (a, b) in (0..=room).flat_map(|i| (0..=room).map(move |j| (hi - i, lo + j))) {
        if a <= b && hi != lo {
            continue;
        }
        let palette = bc4_palette(a, b);
        let mut total = 0;
        let indices = values.map(|v| {
            let (index, error) = palette
                .iter()
                .map(|p| u32::from(p.abs_diff(v)).pow(2))
                .enumerate()
                .min_by_key(|(_, e)| *e)
                .unwrap_or_default();
            total += error;
            index as u8
        });
        if total < best.0 {
            best = (total, a, b, indices);
        }
    }
    let (_, a, b, indices) = best;
    let mut bits = Bits(0, 0);
    bits.put(a.into(), 8);
    bits.put(b.into(), 8);
    indices.into_iter().for_each(|i| bits.put(i.into(), 3));
    let mut out = [0; 8];
    out.copy_from_slice(&bits.0.to_le_bytes()[..8]);
    out
}
fn read_bc4(data: &[u8]) -> [u8; 16] {
    let mut bytes = [0; 16];
    bytes[..8].copy_from_slice(data);
    let mut bits = Bits(u128::from_le_bytes(bytes), 0);
    let (a, b) = (bits.take(8) as u8, bits.take(8) as u8);
    let palette = bc4_palette(a, b);
    std::array::from_fn(|_| palette[bits.take(3) as usize])
}

// ASTC with one line through 4 by 4 texels and ends of 8 bits. Eight steps
// for opaque colors, four where opacity needs the space.
fn astc_steps(bits: u32) -> ([u32; 8], usize) {
    let count = 1usize << bits;
    let steps = std::array::from_fn(|i| {
        let i = i as u32;
        let wide = if bits == 3 {
            i << 3 | i
        } else {
            i << 4 | i << 2 | i
        };
        if wide > 32 { wide + 1 } else { wide }
    });
    (steps, count)
}
fn astc_palette(ends: [Texel; 2], bits: u32) -> [Texel; 8] {
    let (steps, count) = astc_steps(bits);
    std::array::from_fn(|i| {
        let w = steps[i.min(count - 1)];
        std::array::from_fn(|c| {
            let [a, b] = [ends[0][c], ends[1][c]].map(|v| u32::from(v) * 257);
            (((a * (64 - w) + b * w + 32) >> 6) >> 8) as u8
        })
    })
}
fn astc(block: &[Texel; 16]) -> [u8; 16] {
    let points = floats(block);
    let opaque = block.iter().all(|p| p[3] == 255);
    let bits = if opaque { 3 } else { 2 };
    let (steps, count) = astc_steps(bits);
    let mut best = (f32::INFINITY, [[0u8; 4]; 2], [0u8; 16]);
    let mut ends = line(&points);
    for _ in 0..4 {
        let rounded = ends.map(|e| e.map(|v| v.round() as u8));
        let palette = astc_palette(rounded, bits).map(|c| c.map(f32::from));
        let (indices, error) = choose(&points, &palette);
        if error >= best.0 {
            break;
        }
        best = (error, rounded, indices);
        let places = indices.map(|i| steps[i as usize] as f32 / 64.);
        match refit(&points, &places) {
            Some(next) => ends = next,
            None => break,
        }
    }
    let (_, mut ends, mut indices) = best;
    // The other order has a different meaning in the format.
    let sum = |e: Texel| e[..3].iter().map(|v| u32::from(*v)).sum::<u32>();
    if sum(ends[1]) < sum(ends[0]) {
        ends.swap(0, 1);
        indices = indices.map(|i| (count - 1) as u8 - i.min((count - 1) as u8));
    }
    let mut data = Bits(0, 0);
    // A 4 by 4 grid of steps, then one part, then how the ends are stored.
    data.put(if opaque { 0x53 } else { 0x42 }, 11);
    data.put(0, 2);
    data.put(if opaque { 8 } else { 12 }, 4);
    let channels = if opaque { 3 } else { 4 };
    for (a, b) in ends[0].into_iter().zip(ends[1]).take(channels) {
        data.put(a.into(), 8);
        data.put(b.into(), 8);
    }
    // The steps are written backwards from the end.
    let mut tail = Bits(0, 0);
    indices.into_iter().for_each(|i| tail.put(i.into(), bits));
    (data.0 | tail.0.reverse_bits()).to_le_bytes()
}
fn read_astc(data: &[u8; 16]) -> [Texel; 16] {
    let all = u128::from_le_bytes(*data);
    let mut head = Bits(all, 0);
    let bits = if head.take(11) == 0x53 { 3 } else { 2 };
    head.take(6);
    let mut ends = [[255u8; 4]; 2];
    for c in 0..if bits == 3 { 3 } else { 4 } {
        for end in &mut ends {
            end[c] = head.take(8) as u8;
        }
    }
    let palette = astc_palette(ends, bits);
    let mut tail = Bits(all.reverse_bits(), 0);
    std::array::from_fn(|_| palette[tail.take(bits) as usize])
}

/// Compress a picture. Sizes that are no multiple of four repeat their edge.
pub fn encode_image(format: BlockFormat, pixels: &[u8], width: u32, height: u32) -> Vec<u8> {
    let (columns, rows) = (width.div_ceil(4), height.div_ceil(4));
    let mut out = vec![0; (columns * rows) as usize * 16];
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    // Small pictures are done before a thread starts.
    let share = (rows as usize).div_ceil(threads).max(32);
    std::thread::scope(|scope| {
        for (part, chunk) in out.chunks_mut(share * columns as usize * 16).enumerate() {
            let mut work = move || {
                for (i, target) in chunk.chunks_exact_mut(16).enumerate() {
                    let x = (i as u32 % columns) * 4;
                    let y = (part * share) as u32 * 4 + (i as u32 / columns) * 4;
                    let block = std::array::from_fn(|t| {
                        let x = (x + t as u32 % 4).min(width - 1);
                        let y = (y + t as u32 / 4).min(height - 1);
                        let at = (y * width + x) as usize * 4;
                        [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]]
                    });
                    target.copy_from_slice(&format.encode(&block));
                }
            };
            if rows as usize <= share {
                work();
            } else {
                scope.spawn(work);
            }
        }
    });
    out
}
/// All sizes of a compressed picture without compression.
pub fn decode_levels(
    format: BlockFormat,
    data: &[u8],
    (mut width, mut height): (u32, u32),
    mips: u32,
) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut at = 0;
    for _ in 0..mips {
        let size = width.div_ceil(4) as usize * height.div_ceil(4) as usize * 16;
        out.extend(decode_image(
            format,
            data.get(at..at + size)?,
            width,
            height,
        ));
        at += size;
        (width, height) = ((width / 2).max(1), (height / 2).max(1));
    }
    Some(out)
}
/// Plain colors again, for a device without this format.
pub fn decode_image(format: BlockFormat, data: &[u8], width: u32, height: u32) -> Vec<u8> {
    let columns = width.div_ceil(4);
    let mut out = vec![0; (width * height) as usize * 4];
    for (i, block) in data.as_chunks::<16>().0.iter().enumerate() {
        let (x, y) = (i as u32 % columns * 4, i as u32 / columns * 4);
        for (t, texel) in format.decode(block).into_iter().enumerate() {
            let (x, y) = (x + t as u32 % 4, y + t as u32 / 4);
            if x < width && y < height {
                let at = (y * width + x) as usize * 4;
                out[at..at + 4].copy_from_slice(&texel);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(seed: &mut u32) -> u8 {
        *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (*seed >> 24) as u8
    }
    fn likeness(a: &[u8], b: &[u8], channels: usize) -> f64 {
        let (mut sum, mut count) = (0f64, 0f64);
        for (a, b) in a.chunks(4).zip(b.chunks(4)) {
            for c in 0..channels {
                sum += (f64::from(a[c]) - f64::from(b[c])).powi(2);
                count += 1.;
            }
        }
        10. * (255f64.powi(2) / (sum / count).max(1e-9)).log10()
    }
    /// Soft shading with grain, like a photo of a wall.
    fn photo(width: u32, height: u32, alpha: bool) -> Vec<u8> {
        let mut seed = 5;
        (0..width * height)
            .flat_map(|i| {
                let (x, y) = ((i % width) as f32, (i / width) as f32);
                let light = 120. + 60. * (x * 0.05).sin() + 40. * (y * 0.08).cos();
                let grain = f32::from(noise(&mut seed) % 16);
                let a = if alpha {
                    128. + 100. * (x * 0.1).sin()
                } else {
                    255.
                };
                [light + grain, light * 0.7 + grain, light * 0.4 + grain, a].map(|v| v as u8)
            })
            .collect()
    }
    #[test]
    fn compressed_pictures_stay_close_to_the_original() {
        let (w, h) = (130, 67);
        for (format, alpha, channels, least) in [
            (BlockFormat::Bc7, false, 4, 40.),
            (BlockFormat::Bc7, true, 4, 38.),
            (BlockFormat::Bc5, false, 2, 44.),
            (BlockFormat::Astc4x4, false, 4, 38.),
            (BlockFormat::Astc4x4, true, 4, 31.),
        ] {
            let image = photo(w, h, alpha);
            let data = encode_image(format, &image, w, h);
            assert_eq!(data.len(), 33 * 17 * 16);
            let back = decode_image(format, &data, w, h);
            let db = likeness(&image, &back, channels);
            eprintln!("{format:?} opacity {alpha} {db:.1} dB");
            assert!(db > least, "{format:?} {alpha} {db}");
            if !alpha && format != BlockFormat::Bc5 {
                assert!(
                    back.chunks(4).all(|p| p[3] == 255),
                    "{format:?} lost opacity"
                );
            }
        }
    }
    #[test]
    fn single_colors_and_any_noise_survive() {
        let mut seed = 9;
        for format in [BlockFormat::Bc7, BlockFormat::Bc5, BlockFormat::Astc4x4] {
            for _ in 0..500 {
                let color: Texel = std::array::from_fn(|_| noise(&mut seed));
                let back = format.decode(&format.encode(&[color; 16]));
                for texel in back {
                    for c in 0..if format == BlockFormat::Bc5 { 2 } else { 4 } {
                        assert!(
                            texel[c].abs_diff(color[c]) <= 1,
                            "{format:?} {color:?} {texel:?}"
                        );
                    }
                }
                let wild = std::array::from_fn(|_| std::array::from_fn(|_| noise(&mut seed)));
                format.decode(&format.encode(&wild));
            }
        }
    }
}
