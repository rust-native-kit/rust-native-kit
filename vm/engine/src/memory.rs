//! Indexed and 64-bit memory operations. The common memory-zero 32-bit
//! loads and stores keep their existing linked handlers.
use super::*;
use std::ops::Range;

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Decl {
    pub min: u64,
    pub max: Option<u64>,
    pub wide: bool,
}
impl Decl {
    pub fn limit(&self) -> u64 {
        if self.wide { 1 << 48 } else { 1 << 16 }
    }
    pub fn valid(&self) -> bool {
        let max = self.max.unwrap_or(self.limit());
        self.min <= max && max <= self.limit()
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub(super) enum Access {
    Read(u32, Load, Reg, Reg, u64),
    Write(u32, u8, Reg, Reg, u64),
    Size(u32, Reg),
    Grow(u32, Reg, Reg),
    Copy(u32, u32, Reg, Reg, Reg),
    Fill(u32, Reg, Reg, Reg),
    Init(u32, u32, Reg, Reg, Reg),
}
impl Access {
    pub fn valid(self, m: &Program, registers: usize) -> bool {
        let valid = |i: u32| (i as usize) < m.memories.len();
        let reg = |i: Reg| (i as usize) < registers;
        match self {
            Self::Read(i, _, d, a, _) | Self::Grow(i, d, a) => valid(i) && reg(d) && reg(a),
            Self::Write(i, w, a, b, _) => {
                valid(i) && reg(a) && reg(b) && matches!(w, 1 | 2 | 4 | 8)
            }
            Self::Size(i, d) => valid(i) && reg(d),
            Self::Copy(dst, src, d, s, n) => valid(dst) && valid(src) && reg(d) && reg(s) && reg(n),
            Self::Fill(i, d, s, n) => valid(i) && reg(d) && reg(s) && reg(n),
            Self::Init(i, j, d, s, n) => {
                valid(i) && (j as usize) < m.data.len() && reg(d) && reg(s) && reg(n)
            }
        }
    }
}

pub(super) struct Memories {
    pub bytes: Vec<Vec<u8>>,
    max: Vec<usize>,
    spare: usize,
}
fn pos(v: u64) -> Result<usize, Trap> {
    usize::try_from(v).map_err(|_| Trap::Bounds)
}
fn addr(x: u64, y: u64) -> Result<usize, Trap> {
    pos(x.checked_add(y).ok_or(Trap::Bounds)?)
}
fn range(len: usize, start: u64, n: usize) -> Result<Range<usize>, Trap> {
    let a = pos(start)?;
    let b = a.checked_add(n).filter(|&b| b <= len).ok_or(Trap::Bounds)?;
    Ok(a..b)
}
fn charge(fuel: &mut u64, bytes: usize) -> Result<(), Trap> {
    *fuel = fuel.checked_sub((bytes / 64) as u64).ok_or(Trap::Fuel)?;
    Ok(())
}
impl Memories {
    pub fn new(
        m: &Program,
        limit: u32,
        imported: Vec<(Vec<u8>, Option<u64>)>,
    ) -> Result<Self, Trap> {
        let mut spare = (limit as usize).min(usize::MAX / PAGE);
        let mut bytes = Vec::with_capacity(m.memories.len().max(1));
        let mut max = Vec::with_capacity(m.memories.len());
        let mut imports = imported.into_iter();
        for decl in &m.memories {
            let (mut data, cap, pages) = match imports.next() {
                Some((buf, cap)) => {
                    let n = buf.len() / PAGE;
                    (buf, cap, n)
                }
                None => (vec![], decl.max, pos(decl.min)?),
            };
            spare = spare.checked_sub(pages).ok_or(Trap::Bounds)?;
            let len = pages * PAGE;
            data.try_reserve_exact(len - data.len())
                .map_err(|_| Trap::Bounds)?;
            data.resize(len, 0);
            bytes.push(data);
            max.push(
                cap.unwrap_or(decl.limit())
                    .min(usize::MAX as u64 / PAGE as u64) as usize,
            );
        }
        // Host callbacks always receive a valid slice even without memory.
        if bytes.is_empty() {
            bytes.push(vec![]);
        }
        Ok(Self { bytes, max, spare })
    }
    pub fn grow(&mut self, i: usize, delta: u64, wide: bool, fuel: &mut u64) -> Result<u64, Trap> {
        let fail = if wide { u64::MAX } else { u64::from(u32::MAX) };
        let data = &mut self.bytes[i];
        let old = data.len() / PAGE;
        if delta > self.spare.min(self.max[i] - old) as u64 {
            return Ok(fail);
        }
        let size = delta as usize * PAGE;
        charge(fuel, size)?;
        if data.try_reserve_exact(size).is_err() {
            return Ok(fail);
        }
        data.resize(data.len() + size, 0);
        self.spare -= delta as usize;
        Ok(old as u64)
    }
    pub fn execute(
        &mut self,
        m: &Program,
        access: Access,
        segments: &[&[u8]],
        r: &mut [u64],
        fuel: &mut u64,
    ) -> Result<(), Trap> {
        let get = |i: Reg| r[i as usize];
        match access {
            Access::Read(i, k, d, a, off) => {
                r[d as usize] = execute::read(&self.bytes[i as usize], addr(get(a), off)?, k)?;
            }
            Access::Write(i, w, a, b, off) => {
                let at = addr(get(a), off)?;
                let width = w as usize;
                self.bytes[i as usize]
                    .get_mut(at..)
                    .and_then(|s| s.get_mut(..width))
                    .ok_or(Trap::Bounds)?
                    .copy_from_slice(&get(b).to_le_bytes()[..width]);
            }
            Access::Size(i, d) => r[d as usize] = (self.bytes[i as usize].len() / PAGE) as u64,
            Access::Grow(i, d, a) => {
                r[d as usize] = self.grow(i as usize, get(a), m.memories[i as usize].wide, fuel)?
            }
            Access::Copy(di, si, d, s, n) => {
                let (di, si, n) = (di as usize, si as usize, pos(get(n))?);
                let src = range(self.bytes[si].len(), get(s), n)?;
                let dst = range(self.bytes[di].len(), get(d), n)?;
                charge(fuel, n)?;
                if di == si {
                    self.bytes[di].copy_within(src, dst.start);
                } else {
                    let [to, from] = self
                        .bytes
                        .get_disjoint_mut([di, si])
                        .map_err(|_| Trap::Bounds)?;
                    to[dst].copy_from_slice(&from[src]);
                }
            }
            Access::Fill(i, d, s, n) => {
                let data = &mut self.bytes[i as usize];
                let n = pos(get(n))?;
                let dst = range(data.len(), get(d), n)?;
                charge(fuel, n)?;
                data[dst].fill(get(s) as u8);
            }
            Access::Init(i, j, d, s, n) => {
                let data = &mut self.bytes[i as usize];
                let from = segments[j as usize];
                let n = pos(get(n))?;
                let dst = range(data.len(), get(d), n)?;
                let src = range(from.len(), get(s), n)?;
                charge(fuel, n)?;
                data[dst].copy_from_slice(&from[src]);
            }
        }
        Ok(())
    }
}
