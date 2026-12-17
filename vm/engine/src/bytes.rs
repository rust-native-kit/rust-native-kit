//! Link bounded, read-only byte traversals. Never speculatively touch an
//! invalid address, and keep the same charge for each original edge.
use super::*;
use crate::flow::Operand;
use Math::{I32Eq, I32Ne};

#[derive(Debug)]
pub(super) struct Scan {
    base: Reg,
    index: Reg,
    needle: Operand,
    bound: Reg,
    negate: bool,
    stride: usize,
}
impl Scan {
    pub(super) fn analyze(m: &Program, start: usize, pc: usize) -> Option<Self> {
        use Op::*;
        // On a hit, exit to the original code. A miss must jump directly
        // to the increment. The last trip will always rematerialize the
        // address and byte, even if it faults before reaching the bound.
        let [Plus(tmp, x, y), Read(Load::Byte, d, a, 0), cmp, ..] = m.code[start..pc] else {
            return None;
        };
        if tmp != a || d != tmp {
            return None;
        }
        let (needle, branch, hit) = match cmp {
            TestImm(k @ (I32Eq | I32Ne), src, n, l, yes) if src == tmp => {
                (Operand::Literal(n as u64), l, (k == I32Eq) == yes)
            }
            Test(k @ (I32Eq | I32Ne), a, b, l, yes) if a == tmp || b == tmp => (
                Operand::Register(if a == tmp { b } else { a }),
                l,
                (k == I32Eq) == yes,
            ),
            _ => return None,
        };
        let edge = m.targets[branch as usize];
        if edge.result.is_some() {
            return None;
        }
        let update = if hit { start + 3 } else { edge.pc as usize };
        if !(start + 3..pc).contains(&update) {
            return None;
        }
        let Add(index, prev, 1) = m.code[update] else {
            return None;
        };
        if index != prev || tmp == index {
            return None;
        }
        let base = if x == index {
            y
        } else if y == index {
            x
        } else {
            return None;
        };
        let (bound, negate) = match m.code[update + 1..=pc] {
            [Test(k @ (I32Eq | I32Ne), a, b, l, yes)]
                if (k == I32Ne) == yes
                    && (a == index || b == index)
                    && m.targets[l as usize].pc as usize == start =>
            {
                (if a == index { b } else { a }, false)
            }
            [Plus(t, a, b), Branch(l, _, c, true)]
                if tmp == t
                    && c == t
                    && (a == index || b == index)
                    && m.targets[l as usize].pc as usize == start
                    && m.targets[l as usize].result.is_none() =>
            {
                (if a == index { b } else { a }, true)
            }
            _ => return None,
        };
        let invariant = |r| r != index && r != tmp;
        if !invariant(base)
            || !invariant(bound)
            || matches!(needle,Operand::Register(r) if !invariant(r))
        {
            return None;
        }
        Some(Self {
            base,
            index,
            needle,
            bound,
            negate,
            stride: 3 + pc + 1 - update,
        })
    }

    pub(super) fn run(&self, r: &mut [u64], memory: &[u8], fuel: &mut u64) {
        let i = r[self.index as usize] as u32;
        let bound = r[self.bound as usize] as u32;
        let end = if self.negate {
            bound.wrapping_neg()
        } else {
            bound
        };
        let len = end.wrapping_sub(i).saturating_sub(1);
        let offset = i.wrapping_add(r[self.base as usize] as u32) as usize;
        let Some(bytes) = memory.get(offset..) else {
            return;
        };
        let work = u64::from(len).min(*fuel / self.stride as u64) as usize;
        let data = &bytes[..work.min(bytes.len())];
        let needle = self.needle.get(r) as u32;
        let skip = data
            .iter()
            .position(|&b| u32::from(b) == needle)
            .unwrap_or(data.len());
        r[self.index as usize] = i.wrapping_add(skip as u32).into();
        *fuel -= skip as u64 * self.stride as u64;
    }
}

// Compare two increasing byte streams until the first difference. The
// translator checks every address, exit and write before replacing a call.
// A fault or insufficient fuel replays the original function from entry.
#[derive(Clone, Copy, Debug)]
pub(super) struct Compare {
    a: Reg,
    b: Reg,
    len: Reg,
    reverse: bool,
}
impl Compare {
    pub(super) fn analyze(m: &Program, f: Function) -> Option<Self> {
        use Op::*;
        let sig = &m.signatures[f.signature as usize];
        if sig.params() != [ValType::I32; 3] || sig.results() != [ValType::I32] || f.locals > 10 {
            return None;
        }
        let s = f.entry;
        let &[
            Const(res, 0),
            Branch(z, _, n, false),
            Read(Load::Byte, u, a, 0),
            Read(Load::Byte, v, b, 0),
            Test(k @ (I32Eq | I32Ne), x, y, neq, yes),
            Add(d1, p, 1),
            Add(d2, q, 1),
            Add(d3, count, delta),
            Branch(done, _, test, false),
            Jump(back, _),
            Minus(out, j, l),
            Return(ret),
        ] = m.code.get(s as usize..)?.first_chunk::<12>()?
        else {
            return None;
        };
        let target = |t: u32, at| {
            let x = m.targets[t as usize];
            x.result.is_none() && x.pc == s + at
        };
        let pair = |x, y, a, b| (x == a && y == b) || (x == b && y == a);
        if a >= 3
            || b >= 3
            || n >= 3
            || a == b
            || a == n
            || b == n
            || res < 3
            || u < 3
            || v < 3
            || u == v
            || u == res
            || v == res
            || !target(z, 11)
            || !target(neq, 10)
            || !target(done, 11)
            || !target(back, 2)
            || (k == I32Ne) != yes
            || !pair(x, y, u, v)
            || !pair(j, l, u, v)
            || !pair(p, q, a, b)
            || d1 != p
            || d2 != q
            || d3 != n
            || count != n
            || test != n
            || delta != u32::MAX
            || out != res
            || ret != res
        {
            return None;
        }
        Some(Self {
            a,
            b,
            len: n,
            reverse: j == v,
        })
    }
    pub(super) fn run(self, r: &[u64], memory: &[u8], fuel: &mut u64) -> Option<u64> {
        let len = r[self.len as usize] as u32 as usize;
        if len == 0 {
            *fuel = fuel.checked_sub(3)?;
            return Some(0);
        }
        // At most one partial iteration may follow the completed prefix.
        let cap = len.min((fuel.saturating_add(1) / 8).min(u32::MAX as u64) as usize);
        let bytes = |idx: Reg| memory.get(r[idx as usize] as u32 as usize..)?.get(..cap);
        let a = bytes(self.a)?;
        let b = bytes(self.b)?;
        if let Some(i) = a.iter().zip(b).position(|(x, y)| x != y) {
            *fuel = fuel.checked_sub((i as u64 + 1) * 8 - 1)?;
            let diff = i32::from(a[i]) - i32::from(b[i]);
            return Some((if self.reverse { -diff } else { diff }) as u32 as u64);
        }
        *fuel = fuel.checked_sub(2 + 8 * len as u64)?;
        Some(0)
    }
}

// A bounded byte-to-integer reduction. The source may be a moving
// pointer or an indexed slice that publishes its cursor to linear memory.
// All radix, bias and range constants come from the guest.
#[derive(Debug)]
pub(super) struct Accumulate {
    index: Reg,
    accumulator: Reg,
    product: Reg,
    offset: u32,
    radix: u32,
    max: u32,
    input: Input,
}

#[derive(Debug)]
enum Input {
    Pointer { remaining: Reg },
    Indexed { base: Reg, end: Reg, cursor: Reg },
}

impl Accumulate {
    pub(super) fn analyze(m: &Program, start: usize, pc: usize) -> Option<Self> {
        use Op::*;
        let code = &m.code[start..=pc];
        let (index, input, byte, prefix) = match *code {
            [
                Read(Load::Byte, byte, index, 0),
                ..,
                Add(n, prev, u32::MAX),
                Branch(l, _, c, true),
            ] if n == prev && n == c && m.targets[l as usize].result.is_none() => {
                (index, Input::Pointer { remaining: n }, byte, 1)
            }
            [
                Plus(t, a, b),
                Read(Load::Byte, byte, at, 0),
                ..,
                Add(index, prev, 1),
                Write(4, cursor, value, 0),
                _,
                _,
                Test(k @ (I32Ne | I32Eq), x, y, _, yes),
            ] if index == prev && index == value && at == t && t == byte && (k == I32Ne) == yes => {
                let other = |a, b| {
                    if a == index {
                        Some(b)
                    } else if b == index {
                        Some(a)
                    } else {
                        None
                    }
                };
                (
                    index,
                    Input::Indexed {
                        base: other(a, b)?,
                        end: other(x, y)?,
                        cursor,
                    },
                    byte,
                    2,
                )
            }
            _ => return None,
        };
        let Add(adjusted, src, offset) = code[prefix] else {
            return None;
        };
        if src != byte {
            return None;
        }
        let (digit, check) = match input {
            Input::Pointer { .. } => (adjusted, prefix + 1),
            Input::Indexed { .. } => {
                let And(d, a, 255) = code[prefix + 1] else {
                    return None;
                };
                if adjusted != a {
                    return None;
                }
                (d, prefix + 2)
            }
        };
        let TestImm(k, src, bound, l, yes) = code[check] else {
            return None;
        };
        let max = match (k, yes) {
            (crate::Math::I32LtU, true) | (crate::Math::I32GeU, false) => bound.checked_sub(1)?,
            (crate::Math::I32LeU, true) | (crate::Math::I32GtU, false) => bound,
            _ => return None,
        };
        let body = m.targets[l as usize];
        let tail = 5;
        // The rejected byte must take the original side exit. Its arm can
        // contain arbitrary code, which is never considered for elision.
        if src != digit
            || body.result.is_some()
            || body.pc as usize != pc + 1 - tail
            || code.len() <= check + tail
        {
            return None;
        }
        let (mul, sum) = match input {
            Input::Pointer { .. } => {
                let Add(dst, src, 1) = code[code.len() - 5] else {
                    return None;
                };
                if dst != index || src != index {
                    return None;
                }
                (code[code.len() - 4], code[code.len() - 3])
            }
            Input::Indexed { .. } => (code[code.len() - 3], code[code.len() - 2]),
        };
        let Imm(crate::Math::I32Mul, product, acc, radix) = mul else {
            return None;
        };
        let Plus(dst, a, b) = sum else { return None };
        if dst != acc
            || product == digit
            || !((a == digit && b == product) || (b == digit && a == product))
        {
            return None;
        }
        // The final scalar pass refreshes the byte and digit. No input may
        // have been clobbered on any accepted path.
        let distinct = |r| ![byte, adjusted, digit, product].contains(&r);
        let invariant = |r| distinct(r) && r != index && r != acc;
        if !distinct(index) || !distinct(acc) || index == acc {
            return None;
        }
        match input {
            Input::Pointer { remaining } if !invariant(remaining) => return None,
            Input::Indexed { base, end, cursor }
                if !invariant(base) || !invariant(end) || !invariant(cursor) =>
            {
                return None;
            }
            _ => {}
        }
        Some(Self {
            index,
            accumulator: acc,
            product,
            offset,
            radix,
            max,
            input,
        })
    }

    pub(super) fn run(&self, r: &mut [u64], memory: &mut [u8], fuel: &mut u64) {
        let index = r[self.index as usize] as u32;
        let (base, count, cost, mask) = match self.input {
            Input::Pointer { remaining } => (0, r[remaining as usize] as u32, 8, u32::MAX),
            Input::Indexed { base, end, .. } => (
                r[base as usize] as u32,
                (r[end as usize] as u32).wrapping_sub(index),
                10,
                255,
            ),
        };
        let start = base.wrapping_add(index) as usize;
        let n = u64::from(count.saturating_sub(1)).min(*fuel / cost) as usize;
        let n = n.min(memory.len().saturating_sub(start));
        if n == 0 {
            return;
        }
        if let Input::Indexed { cursor, .. } = self.input {
            let at = r[cursor as usize] as u32 as usize;
            if at > memory.len().saturating_sub(4) || (at < start + n && at + 4 > start) {
                return;
            }
        }
        let mut acc = r[self.accumulator as usize] as u32;
        let mut used = 0u32;
        let mut product = 0;
        for &byte in &memory[start..start + n] {
            let v = (byte as u32).wrapping_add(self.offset) & mask;
            if v > self.max {
                break;
            }
            product = acc.wrapping_mul(self.radix);
            acc = product.wrapping_add(v);
            used += 1;
        }
        if used == 0 {
            return;
        }
        let next = index.wrapping_add(used);
        match self.input {
            Input::Pointer { remaining } => r[remaining as usize] = (count - used).into(),
            Input::Indexed { cursor, .. } => {
                let at = r[cursor as usize] as u32 as usize;
                memory[at..at + 4].copy_from_slice(&next.to_le_bytes())
            }
        }
        // Rejection branches before multiplication. The previous product
        // can be a named local that the exit arm still observes.
        r[self.product as usize] = product.into();
        r[self.accumulator as usize] = acc.into();
        r[self.index as usize] = next.into();
        *fuel -= u64::from(used) * cost;
    }
}
