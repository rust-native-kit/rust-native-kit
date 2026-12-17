//! Interpret independent iterations of a counted loop instruction-major.
//! This is an optional link-time plan. No new image opcodes or machine code.
//! A failed tile has made no externally observable writes. Resume the exact
//! scalar program at its first iteration for trap and fuel ordering.
use super::*;
use Math as M;

pub(super) const WIDTH: usize = 64;
pub(super) type Lane = [u64; WIDTH];
const SLOTS: usize = 32;
const MAX_BODY: usize = 32;
// Share the scratch allocation between the normal and compact tiles.
const SMALL: usize = 8;
const MIN_GROUP: u32 = 4;
// Above four compact tiles the overhead of repeating the action loop
// starts to outweigh the cost of partially filling a wide tile.
const COMPACT_LIMIT: u32 = (4 * SMALL) as u32;
const WIDE_TAIL: u32 = 16;

#[derive(Debug, PartialEq)]
enum Action {
    Constant(u64),
    Move(Reg),
    Binary(M, Reg, Reg),
    Immediate(M, Reg, u64),
    Read(Load, Reg, u32),
    // One fixed memory range can be treated like a temporary register if
    // every iteration defines the entire range before any read.
    Store(Reg, u64),
    Reload(Load),
}
#[derive(Debug)]
pub(super) struct Plan {
    pub start: usize,
    len: usize,
    index: Reg,
    bound: Result<u32, Reg>,
    inputs: u32,
    outputs: u32,
    last: [Reg; SLOTS],
    slots: usize,
    actions: Vec<(Reg, Action)>,
    sum: Option<(M, Reg, Reg)>,
    conditional: Option<(bool, u64, u64)>,
    address: Option<usize>,
    child_slots: usize,
    cost: u64,
}

pub(super) fn plan(m: &Program, pc: usize, op: Op, mutable: &[bool]) -> Option<Plan> {
    use Op::*;
    let (index, bound, label) = match op {
        TestImm(M::I32LtU, i, bound, label, true) => (i, Ok(bound), label),
        Test(M::I32LtU, i, bound, label, true) => (i, Err(bound), label),
        _ => return None,
    };
    let start = m.targets[label as usize].pc as usize;
    if !(2..=MAX_BODY).contains(&(pc.checked_sub(start)? + 1)) || index as usize >= SLOTS {
        return None;
    }
    let [body @ .., Add(d, a, 1)] = &m.code[start..pc] else {
        return None;
    };
    if *d != index || *a != index {
        return None;
    }
    let mut sum = None;
    // A two-arm diamond that adds constants to the same accumulator
    // reduces to the number of lanes taking each arm. A taken branch
    // also bypasses the otherwise executed jump over the second arm.
    let mut conditional = None;
    let body = if let [
        rest @ ..,
        Branch(l, _, cond, yes),
        first,
        Jump(end, _),
        second,
    ] = body
    {
        let left = m.targets[*l as usize];
        let join = m.targets[*end as usize];
        if left.pc as usize != pc - 2
            || join.pc as usize != pc - 1
            || left.result.is_some()
            || join.result.is_some()
        {
            return None;
        }
        let increment = |op| match op {
            Imm(M::I64Add, d, a, n) if d == a => Some((d, n as u64)),
            Imm(M::I64Sub, d, a, n) if d == a => Some((d, (n as u64).wrapping_neg())),
            _ => None,
        };
        let (acc, x) = increment(*first)?;
        let (other, y) = increment(*second)?;
        if acc != other {
            return None;
        }
        conditional = Some((*yes, x, y));
        sum = Some((M::I64Add, acc, *cond));
        rest
    } else if let Some((last, rest)) = body.split_last() {
        let kind = match *last {
            Plus64(d, a, b) => Some((M::I64Add, d, a, b)),
            Plus(d, a, b) => Some((M::I32Add, d, a, b)),
            Xor64(d, a, b) => Some((M::I64Xor, d, a, b)),
            Math(k @ (M::I32Xor | M::I32Or | M::I64Or | M::I32And | M::I64And), d, a, b) => {
                Some((k, d, a, b))
            }
            _ => None,
        };
        if let Some((kind, d, a, b)) = kind
            && (d == a || d == b)
        {
            sum = Some((kind, d, if d == a { b } else { a }));
            rest
        } else {
            body
        }
    } else {
        body
    };

    let mut inputs = 0u32;
    let mut outputs = 0u32;
    let mut constants = [None::<u64>; SLOTS];
    let index_bit = 1u32 << index;
    let mut actions = Vec::with_capacity(body.len());
    let mut address = None;
    let mut child_slots = 0;
    let mut cost = pc + 1 - start;
    for &op in body {
        let mut read = |r: Reg| -> Option<Reg> {
            let mask = 1u32.checked_shl(r as u32)?;
            if mask & (outputs | index_bit) == 0 {
                inputs |= mask
            }
            Some(r)
        };
        let (d, action) = match op {
            // A direct or immutable-table call to a pure leaf can be
            // included in a tile. Account for its logical frame, entry
            // charge and both instructions even though no frame is pushed.
            Call(_, slot) | Indirect(_, slot, _, _) => {
                if actions.is_empty() {
                    return None;
                }
                let f = match op {
                    Call(f, _) => f,
                    Indirect(sig, _, selector, table) => {
                        if mutable[table as usize] {
                            return None;
                        }
                        let key = usize::try_from((*constants.get(selector as usize)?)?).ok()?;
                        let f = m
                            .tables
                            .get(table as usize)?
                            .slots
                            .get(key)?
                            .checked_sub(1)? as u32;
                        if m.functions[f as usize].signature != sig {
                            return None;
                        }
                        f
                    }
                    _ => unreachable!(),
                };
                let f = m.functions[f as usize];
                let sig = &m.signatures[f.signature as usize];
                if f.entry == UNSET || sig.result.len() != 1 || f.locals != sig.params.len() {
                    return None;
                }
                let &[first, Return(ret)] = m.code.get(f.entry as usize..)?.first_chunk::<2>()?
                else {
                    return None;
                };
                let mut arg = |r: Reg| {
                    if (r as usize) < f.locals {
                        read(slot.checked_add(r)?)
                    } else {
                        None
                    }
                };
                let (dst, act) = match first {
                    Add(d, a, n) => (d, Action::Immediate(M::I32Add, arg(a)?, n.into())),
                    Plus(d, a, b) => (d, Action::Binary(M::I32Add, arg(a)?, arg(b)?)),
                    Plus64(d, a, b) => (d, Action::Binary(M::I64Add, arg(a)?, arg(b)?)),
                    Imm(k, d, a, n) => (d, Action::Immediate(k, arg(a)?, n.into())),
                    Math(k, d, a, b) => {
                        let x = arg(a)?;
                        (d, Action::Binary(k, x, if k.unary() { x } else { arg(b)? }))
                    }
                    _ => return None,
                };
                if dst != ret {
                    return None;
                }
                child_slots = child_slots.max(slot as usize + f.registers);
                cost += 3;
                // Calls share the register window with their caller. Keep
                // the temporary as well as the returned slot observable.
                if dst != 0 {
                    let tmp = slot.checked_add(dst)?;
                    let mask = 1u32.checked_shl(tmp as u32)?;
                    if mask & (inputs | index_bit) != 0 {
                        return None;
                    }
                    outputs |= mask;
                    constants[tmp as usize] = None;
                    actions.push((tmp, act));
                    (slot, Action::Move(tmp))
                } else {
                    (slot, act)
                }
            }
            Const(d, n) => (d, Action::Constant(n)),
            Mov(d, a) => (d, Action::Move(read(a)?)),
            Math(k, d, a, b) => (
                d,
                Action::Binary(k, read(a)?, if k.unary() { a } else { read(b)? }),
            ),
            Plus(d, a, b) => (d, Action::Binary(M::I32Add, read(a)?, read(b)?)),
            Minus(d, a, b) => (d, Action::Binary(M::I32Sub, read(a)?, read(b)?)),
            Plus64(d, a, b) => (d, Action::Binary(M::I64Add, read(a)?, read(b)?)),
            Xor64(d, a, b) => (d, Action::Binary(M::I64Xor, read(a)?, read(b)?)),
            Or64(d, a, b) => (d, Action::Binary(M::I64Or, read(a)?, read(b)?)),
            Imm(k, d, a, n) => (d, Action::Immediate(k, read(a)?, n.into())),
            Add(d, a, n) => (d, Action::Immediate(M::I32Add, read(a)?, n.into())),
            And(d, a, n) => (d, Action::Immediate(M::I32And, read(a)?, n.into())),
            Rot64(d, a, n) => (d, Action::Immediate(M::I64Rotl, read(a)?, n.into())),
            Read(k, d, a, n) if address.is_none() => (d, Action::Read(k, read(a)?, n)),
            Write(size, a, b, n) => {
                let at = (*constants.get(a as usize)?)?.checked_add(n as u64)?;
                let at = usize::try_from(at).ok()?;
                if let Some(prev) = address {
                    if prev != at {
                        return None;
                    }
                } else {
                    if size != 8 || actions.iter().any(|(_, op)| matches!(op, Action::Read(..))) {
                        return None;
                    }
                    address = Some(at);
                }
                actions.push((0, Action::Store(read(b)?, u64::MAX >> (64 - size * 8))));
                continue;
            }
            Absolute(k, d, n) if address == Some(n as usize) => (d, Action::Reload(k)),
            _ => return None,
        };
        let mask = 1u32.checked_shl(d as u32)?;
        if mask & (inputs | index_bit) != 0 {
            return None;
        }
        outputs |= mask;
        constants[d as usize] = match action {
            Action::Constant(n) => Some(n),
            _ => None,
        };
        actions.push((d, action));
    }
    if let Some((_, acc, r)) = sum {
        let mask = 1u32.checked_shl(acc as u32)?;
        if mask & (inputs | outputs | index_bit) != 0 || acc == r {
            return None;
        }
        let val = 1u32.checked_shl(r as u32)?;
        if val & (outputs | index_bit) == 0 {
            inputs |= val
        }
    }
    if let Ok(limit) = bound
        && limit < MIN_GROUP
        && !actions.is_empty()
    {
        return None;
    }
    if let Err(reg) = bound
        && (reg == index
            || sum.is_some_and(|(_, acc, _)| acc == reg)
            || 1u32.checked_shl(reg as u32).unwrap_or(0) & outputs != 0)
    {
        return None;
    }
    // Rename each assignment once. The lane interpreter can then borrow
    // immutable inputs and write directly to disjoint output buffers. Reuse
    // identical immutable computations, including repeated address math.
    let mut slots = (32 - (inputs | index_bit).leading_zeros()) as usize;
    let mut last = std::array::from_fn(|r| r as Reg);
    let raw = actions;
    let mut actions: Vec<(Reg, Action)> = Vec::with_capacity(raw.len());
    for (reg, mut op) in raw {
        use Action::*;
        match &mut op {
            Move(a) => {
                last[reg as usize] = last[*a as usize];
                continue;
            }
            Immediate(_, a, _) | Read(_, a, _) | Store(a, _) => *a = last[*a as usize],
            Binary(_, a, b) => {
                *a = last[*a as usize];
                *b = last[*b as usize];
            }
            Constant(_) | Reload(_) => {}
        }
        if !matches!(op, Store(..) | Reload(_))
            && let Some((slot, _)) = actions.iter().find(|(_, prev)| *prev == op)
        {
            last[reg as usize] = *slot;
            continue;
        }
        if !matches!(op, Store(..)) {
            last[reg as usize] = slots as Reg;
        }
        actions.push((slots as Reg, op));
        slots += 1;
    }
    if let Some((_, _, ref mut r)) = sum {
        *r = last[*r as usize]
    }
    Some(Plan {
        start,
        len: pc + 1 - start,
        index,
        bound,
        inputs,
        outputs,
        last,
        slots,
        actions,
        sum,
        conditional,
        address,
        child_slots,
        cost: (cost * WIDTH) as u64,
    })
}

fn each(mut mask: u32, mut f: impl FnMut(usize)) {
    while mask != 0 {
        f(mask.trailing_zeros() as usize);
        mask &= mask - 1;
    }
}

impl Plan {
    pub(super) fn run(
        &self,
        regs: &mut [u64],
        slots: &mut Vec<Lane>,
        fuel: &mut u64,
        memory: &mut [u8],
        available: usize,
    ) -> Option<usize> {
        if self.child_slots > available {
            return None;
        }
        let i = regs[self.index as usize] as u32;
        let end = self.bound.unwrap_or_else(|r| regs[r as usize] as u32);
        // With no observable body the induction itself is the result.
        if self.outputs == 0 && self.actions.is_empty() && self.sum.is_none() && i < end {
            let cost = self.len as u64 * u64::from(end - i);
            *fuel = fuel.checked_sub(cost)?;
            regs[self.index as usize] = u64::from(end);
            return Some(self.start + self.len);
        }
        let remaining = end.saturating_sub(i);
        if remaining < MIN_GROUP {
            return None;
        }
        if let Some(at) = self.address {
            memory.get(at..)?.first_chunk::<8>()?;
        }
        if remaining <= COMPACT_LIMIT {
            let needed = (self.slots * SMALL).div_ceil(WIDTH);
            if slots.len() < needed {
                slots.resize(needed, [0; WIDTH]);
            }
            let (compact, _) = slots.as_flattened_mut().as_chunks_mut::<SMALL>();
            self.groups(regs, compact, fuel, memory, i, end)
        } else {
            if slots.len() < self.slots {
                slots.resize(self.slots, [0; WIDTH]);
            }
            self.groups(regs, slots, fuel, memory, i, end)
        }
    }

    fn groups<const N: usize>(
        &self,
        regs: &mut [u64],
        slots: &mut [[u64; N]],
        fuel: &mut u64,
        memory: &mut [u8],
        mut i: u32,
        end: u32,
    ) -> Option<usize> {
        let unit = self.cost / WIDTH as u64;
        if *fuel < unit * u64::from((end - i).min(N as u32)) {
            return None;
        }
        let min = if N == SMALL { 1 } else { WIDE_TAIL };
        each(self.inputs, |r| slots[r] = [regs[r]; N]);
        while end - i >= min {
            let active = (end - i).min(N as u32) as usize;
            let cost = unit * active as u64;
            if *fuel < cost {
                break;
            }
            // Repeat the last valid input in inactive lanes. This prevents
            // speculative reads or divisions outside the original domain and
            // leaves the last committed temporary/store in the usual slot.
            let indices = &mut slots[self.index as usize];
            *indices = std::array::from_fn(|j| u64::from(i) + j as u64);
            if active < N {
                indices[active..].fill(u64::from(end - 1));
            }
            // All writes are speculative until this tile has completed.
            let stored = self.tile(slots, memory)?;
            let mut spent = cost;
            if let Some((kind, acc, r)) = self.sum {
                let dst = &mut regs[acc as usize];
                let mut v = slots[r as usize];
                if active < N {
                    // Add, XOR and OR have zero as identity. AND needs ones.
                    let identity = if matches!(kind, M::I32And | M::I64And) {
                        u64::MAX
                    } else {
                        0
                    };
                    v[active..].fill(identity);
                }
                *dst = match kind {
                    M::I64Add if self.conditional.is_some() => {
                        let (yes, left, right) = self.conditional.unwrap();
                        let taken = v[..active].iter().filter(|&&x| (x != 0) == yes).count() as u64;
                        spent -= active as u64 + taken;
                        dst.wrapping_add(left.wrapping_mul(active as u64 - taken))
                            .wrapping_add(right.wrapping_mul(taken))
                    }
                    M::I64Add => v.into_iter().fold(*dst, u64::wrapping_add),
                    M::I32Add => v.into_iter().fold(*dst, u64::wrapping_add) as u32 as u64,
                    M::I32Xor | M::I64Xor => v.into_iter().fold(*dst, |a, b| a ^ b),
                    M::I32Or | M::I64Or => v.into_iter().fold(*dst, |a, b| a | b),
                    M::I32And | M::I64And => v.into_iter().fold(*dst, |a, b| a & b),
                    _ => unreachable!(),
                };
            }
            if let Some(at) = self.address {
                memory[at..at + 8].copy_from_slice(&stored.to_le_bytes())
            }
            each(self.outputs, |r| {
                regs[r] = slots[self.last[r] as usize][N - 1]
            });
            i += active as u32;
            regs[self.index as usize] = i as u64;
            *fuel -= spent;
        }
        Some(if i == end {
            self.start + self.len
        } else {
            self.start
        })
    }

    fn tile<const N: usize>(&self, r: &mut [[u64; N]], memory: &[u8]) -> Option<u64> {
        let mut store = [0; N];
        for &(d, ref op) in &self.actions {
            use Action::*;
            let (r, t) = r.split_at_mut(d as usize);
            let v = &mut t[0];
            match *op {
                Constant(n) => v.fill(n),
                Move(_) => unreachable!(),
                Binary(k, a, b) => k.lanes(&r[a as usize], &r[b as usize], v)?,
                Immediate(k, a, n) => k.lanes(&r[a as usize], &[n; N], v)?,
                Read(k, a, n) => {
                    for (slot, &at) in v.iter_mut().zip(&r[a as usize]) {
                        let at = (at as u32).checked_add(n)? as usize;
                        *slot = crate::execute::read(memory, at, k).ok()?;
                    }
                }
                Store(b, mask) => {
                    for (cell, x) in store.iter_mut().zip(r[b as usize]) {
                        *cell = (*cell & !mask) | (x & mask);
                    }
                    continue;
                }
                Reload(k) => {
                    *v = store.map(|x| crate::execute::read(&x.to_le_bytes(), 0, k).unwrap())
                }
            };
        }
        Some(store[N - 1])
    }
}
