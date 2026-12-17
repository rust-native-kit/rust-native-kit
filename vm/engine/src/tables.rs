//! Table entries are instance-local handles. Zero is null. A non-null
//! function handle encodes its module index plus one, never a code pointer.
use super::*;
use std::{borrow::Cow, ops::Range};

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Table {
    pub slots: Vec<u64>,
    pub max: usize,
    pub external: bool,
}

pub(super) fn valid(m: &Program) -> bool {
    let in_range = |x: &u64| *x <= m.functions.len() as u64;
    m.tables.len() <= TABLE_LIMIT
        && m.tables.iter().map(|t| t.slots.len() as u64).sum::<u64>() <= TABLE_LIMIT as u64
        && m.tables.iter().all(|t| {
            t.slots.len() <= t.max
                && t.max <= TABLE_LIMIT
                && if t.external {
                    t.slots.iter().all(|x| *x == 0)
                } else {
                    t.slots.iter().all(in_range)
                }
        })
        && m.elements.iter().flatten().all(in_range)
}

pub(super) fn written(m: &Program) -> Vec<bool> {
    let mut result = vec![false; m.tables.len()];
    for (i, ..) in &m.table_initializers {
        result[*i as usize] = true;
    }
    for (_, _, r) in &m.resources {
        if let Required::Table(i, _) = r {
            result[*i as usize] = true;
        }
    }
    for &op in &m.code {
        use Op::*;
        match op {
            TableInit(i, ..)
            | TableCopy(i, ..)
            | TableSet(i, ..)
            | TableGrow(i, ..)
            | TableFill(i, ..) => result[i as usize] = true,
            _ => {}
        }
    }
    result
}

pub(super) struct Tables<'a> {
    slots: Vec<Cow<'a, [u64]>>,
    elements: Vec<&'a [u64]>,
    remaining: usize,
    imported_max: Vec<usize>,
}

fn span(len: usize, start: usize, n: usize) -> Result<Range<usize>, Trap> {
    let end = start
        .checked_add(n)
        .filter(|&e| e <= len)
        .ok_or(crate::Trap::TableBounds)?;
    Ok(start..end)
}
fn charge(fuel: &mut u64, n: usize) -> Result<(), Trap> {
    *fuel = fuel.checked_sub((n / 8) as u64).ok_or(crate::Trap::Fuel)?;
    Ok(())
}

impl<'a> Tables<'a> {
    pub fn new(
        m: &'a Program,
        imported: Vec<(Vec<u64>, usize)>,
        globals: &[u64],
    ) -> Result<Self, Trap> {
        if m.element_oob {
            return Err(Trap::TableBounds);
        }
        let mut slots = m
            .tables
            .iter()
            .map(|t| Cow::Borrowed(t.slots.as_slice()))
            .collect::<Vec<_>>();
        let mut imported_max = vec![];
        for (i, (values, max)) in imported.into_iter().enumerate() {
            slots[i] = Cow::Owned(values);
            imported_max.push(max);
        }
        let remaining = slots
            .iter()
            .try_fold(TABLE_LIMIT, |n, t| n.checked_sub(t.len()))
            .ok_or(Trap::TableBounds)?;
        for (i, offset, values) in &m.table_initializers {
            let dst = &mut slots[*i as usize];
            let start = usize::try_from(offset.read(globals)?).map_err(|_| Trap::TableBounds)?;
            let r = span(dst.len(), start, values.len())?;
            dst.to_mut()[r].copy_from_slice(values);
        }
        Ok(Self {
            slots,
            imported_max,
            elements: m.elements.iter().map(Vec::as_slice).collect(),
            remaining,
        })
    }
    pub fn resolve(&self, m: &Program, table: u32, index: u64, ty: u32) -> Result<u32, Trap> {
        let key = self.slots[table as usize]
            .get(index as u32 as usize)
            .ok_or(crate::Trap::TableBounds)?;
        let index = key.checked_sub(1).ok_or(crate::Trap::Uninitialized)?;
        let f = m
            .functions
            .get(index as usize)
            .ok_or(crate::Trap::TableBounds)?;
        if f.signature != ty && m.signatures[f.signature as usize] != m.signatures[ty as usize] {
            return Err(crate::Trap::IndirectSignature);
        }
        Ok(index as u32)
    }

    pub fn execute(
        &mut self,
        m: &Program,
        op: Op,
        regs: &mut [u64],
        fuel: &mut u64,
    ) -> Result<(), Trap> {
        use Op::*;
        let pos = |r: Reg| regs[r as usize] as u32 as usize;
        match op {
            ElemDrop(e) => self.elements[e as usize] = &[],
            TableSize(t, d) => regs[d as usize] = self.slots[t as usize].len() as u64,
            TableGet(t, d, a) => {
                regs[d as usize] = *self.slots[t as usize]
                    .get(pos(a))
                    .ok_or(crate::Trap::TableBounds)?
            }
            TableSet(t, a, b) => {
                let tab = &mut self.slots[t as usize];
                let i = pos(a);
                if i >= tab.len() {
                    return Err(crate::Trap::TableBounds);
                }
                tab.to_mut()[i] = regs[b as usize];
            }
            TableGrow(t, d, a, b) => {
                let tab = &mut self.slots[t as usize];
                let n = pos(b);
                let old = tab.len();
                regs[d as usize] = if n > self.remaining
                    || n > self
                        .imported_max
                        .get(t as usize)
                        .copied()
                        .unwrap_or(m.tables[t as usize].max)
                        - old
                {
                    u32::MAX as u64
                } else {
                    if n != 0 {
                        charge(fuel, n)?;
                        tab.to_mut().resize(old + n, regs[a as usize]);
                        self.remaining -= n;
                    }
                    old as u64
                };
            }
            TableInit(t, e, a, b, c) => {
                let src = self.elements[e as usize];
                let tab = &mut self.slots[t as usize];
                let n = pos(c);
                let s = span(src.len(), pos(b), n)?;
                let d = span(tab.len(), pos(a), n)?;
                charge(fuel, n)?;
                if n > 0 {
                    tab.to_mut()[d].copy_from_slice(&src[s]);
                }
            }
            TableFill(t, a, b, c) => {
                let tab = &mut self.slots[t as usize];
                let n = pos(c);
                let d = span(tab.len(), pos(a), n)?;
                charge(fuel, n)?;
                if n > 0 {
                    tab.to_mut()[d].fill(regs[b as usize]);
                }
            }
            TableCopy(dst, src, a, b, c) => {
                let (dst, src, n) = (dst as usize, src as usize, pos(c));
                let d = span(self.slots[dst].len(), pos(a), n)?;
                let s = span(self.slots[src].len(), pos(b), n)?;
                charge(fuel, n)?;
                if n == 0 {
                    return Ok(());
                }
                if dst == src {
                    self.slots[dst].to_mut().copy_within(s, d.start);
                } else {
                    let [to, from] = self
                        .slots
                        .get_disjoint_mut([dst, src])
                        .map_err(|_| crate::Trap::TableBounds)?;
                    to.to_mut()[d].copy_from_slice(&from[s]);
                }
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}
