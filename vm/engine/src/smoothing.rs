//! Resolve weighted moving averages from data flow in a counted loop.
//! The final trip stays in the interpreter so every temporary is correct.
//! No reassociation, fused multiply-add or parallel reduction is legal here.
use super::{
    flow::{Flow, Id, Operand},
    *,
};
use Math::*;

#[derive(Debug, Clone, Copy)]
struct Sample {
    offset: Operand,
    shift: u32,
    gain: Operand,
    weight: Operand,
}

#[derive(Debug)]
pub(super) struct Plan {
    index: Reg,
    stride: Operand,
    counter: Reg,
    step: u32,
    state: Reg,
    sum: Reg,
    width: usize,
    samples: Vec<Sample>,
    narrow: bool,
}

fn increment(g: &Flow, r: Reg) -> Option<Id> {
    let (x, y) = g.operands(g.value(r)?, I32Add)?;
    if x.input() == Some(r) {
        Some(y)
    } else if y.input() == Some(r) {
        Some(x)
    } else {
        None
    }
}

struct Precision {
    add: Math,
    sub: Math,
    mul: Math,
    convert: Math,
}
const DOUBLE: Precision = Precision {
    add: F64Add,
    sub: F64Sub,
    mul: F64Mul,
    convert: F64ConvertI32U,
};
const SINGLE: Precision = Precision {
    add: F32Add,
    sub: F32Sub,
    mul: F32Mul,
    convert: F32ConvertI32U,
};

impl Precision {
    // Trace the sum and filter state backwards together. Every sample must
    // use exactly the state produced by its predecessor, in the same order.
    fn samples(&self, g: &Flow, index: Reg, state: Reg, sum: Reg) -> Option<Vec<Sample>> {
        let mut s = g.value(state)?;
        let mut z = g.value(sum)?;
        let mut stages = Vec::new();
        while s.input() != Some(state) {
            if stages.len() >= 4 {
                return None;
            }
            let (prior_sum, weighted) = g.operands(z, self.add)?;
            let (value, w) = g.operands(weighted, self.mul)?;
            if value != s {
                return None;
            }
            let (prev, adjustment) = g.operands(s, self.add)?;
            let (error, gain) = g.operands(adjustment, self.mul)?;
            let (signal, prior) = g.operands(error, self.sub)?;
            if prior != prev {
                return None;
            }
            let (source, _) = g.operands(signal, self.convert)?;
            let (raw, shift) = match g.operands(source, I32ShrU) {
                Some((a, b)) => (a, g.constant(b)? as u32 & 31),
                None => (source, 0),
            };
            let offset = if raw.input() == Some(index) {
                Operand::Literal(0)
            } else {
                let (x, y) = g.operands(raw, I32Add)?;
                if x.input() == Some(index) {
                    g.invariant(y)?
                } else if y.input() == Some(index) {
                    g.invariant(x)?
                } else {
                    return None;
                }
            };
            stages.push(Sample {
                offset,
                shift,
                gain: g.invariant(gain)?,
                weight: g.invariant(w)?,
            });
            z = prior_sum;
            s = prev;
        }
        if z.input() != Some(sum) || stages.is_empty() {
            return None;
        }
        stages.reverse();
        Some(stages)
    }
}

pub(super) fn analyze(ops: &[Op], counter: Reg) -> Option<Plan> {
    // Limit analysis work even for code with many backward branches.
    if !(8..=48).contains(&ops.len())
        || !ops
            .iter()
            .any(|op| matches!(op, Op::Math(F64ConvertI32U | F32ConvertI32U, ..)))
    {
        return None;
    }
    let mut g = Flow::new();
    g.trace(ops)?;
    let step = (g.constant(increment(&g, counter)?)? as u32).wrapping_neg();
    if step == 0 {
        return None;
    }
    let mut other = g.carried().filter(|&r| r != counter);
    let regs = [other.next()?, other.next()?, other.next()?];
    if other.next().is_some() {
        return None;
    }
    let index = *regs.iter().find(|&&r| increment(&g, r).is_some())?;
    let stride = g.invariant(increment(&g, index)?)?;
    let mut rest = regs.into_iter().filter(|&r| r != index);
    let (a, b) = (rest.next()?, rest.next()?);
    for (state, sum) in [(a, b), (b, a)] {
        for (ty, narrow) in [(&DOUBLE, false), (&SINGLE, true)] {
            if let Some(samples) = ty.samples(&g, index, state, sum) {
                return Some(Plan {
                    index,
                    stride,
                    counter,
                    step,
                    state,
                    sum,
                    width: ops.len() + 1,
                    samples,
                    narrow,
                });
            }
        }
    }
    None
}

impl Plan {
    pub(super) fn run(&self, r: &mut [u64], fuel: &mut u64) {
        let mut i = r[self.index as usize] as u32;
        let stride = self.stride.get(r) as u32;
        let count = r[self.counter as usize] as u32;
        if !count.is_multiple_of(self.step) {
            return;
        }
        let trips = count / self.step;
        if trips < 2 {
            return;
        }
        let cost = u64::from(trips - 1) * self.width as u64;
        if cost > *fuel {
            return;
        }
        // Bind the constants/registers once, before the hot loop.
        macro_rules! run {
            ($float:ty,$bits:ty) => {{
                let mut s = <$float>::from_bits(r[self.state as usize] as $bits);
                let mut z = <$float>::from_bits(r[self.sum as usize] as $bits);
                let mut args = [(0, 0, 0.0 as $float, 0.0 as $float); 4];
                for (arg, x) in args.iter_mut().zip(&self.samples) {
                    *arg = (
                        x.offset.get(r) as u32,
                        x.shift,
                        <$float>::from_bits(x.gain.get(r) as $bits),
                        <$float>::from_bits(x.weight.get(r) as $bits),
                    );
                }
                for _ in 1..trips {
                    for &(bias, shift, gain, weight) in &args[..self.samples.len()] {
                        let signal = (i.wrapping_add(bias) >> shift) as $float;
                        s += (signal - s) * gain;
                        z += s * weight;
                    }
                    i = i.wrapping_add(stride);
                }
                r[self.state as usize] = s.to_bits() as u64;
                r[self.sum as usize] = z.to_bits() as u64;
            }};
        }
        if self.narrow {
            run!(f32, u32)
        } else {
            run!(f64, u64)
        }
        r[self.index as usize] = i.into();
        r[self.counter as usize] = self.step.into();
        *fuel -= cost;
    }
}
