//! Lower a pure binary reduction with one recursive edge and a loop for the
//! second child. Depth changes by a constant and the child states need not
//! coincide. No cache lookup or recursive native stack is required.
use super::*;
use crate::flow::{Flow, Id};
use Math as M;

#[derive(Clone, Copy, Debug)]
enum Map {
    Identity,
    Binary(M, bool),
}
impl Map {
    fn analyze(g: &Flow, v: Id) -> Option<Self> {
        if v.input() == Some(1) {
            return Some(Self::Identity);
        }
        let (op, a, b) = g.expr(v)?;
        let reverse = match (a.input()?, b.input()?) {
            (1, 0) => false,
            (0, 1) => true,
            _ => return None,
        };
        matches!(
            op,
            M::I32Add
                | M::I32Sub
                | M::I32Mul
                | M::I32Xor
                | M::I32And
                | M::I32Or
                | M::I32Rotl
                | M::I32Rotr
                | M::I32Shl
                | M::I32ShrU
        )
        .then_some(Self::Binary(op, reverse))
    }
    #[inline]
    fn apply(self, x: u32, d: u32) -> u32 {
        let Self::Binary(op, reverse) = self else {
            return x;
        };
        let (a, b) = if reverse { (d, x) } else { (x, d) };
        match op {
            M::I32Add => a.wrapping_add(b),
            M::I32Sub => a.wrapping_sub(b),
            M::I32Mul => a.wrapping_mul(b),
            M::I32Xor => a ^ b,
            M::I32And => a & b,
            M::I32Or => a | b,
            M::I32Rotl => a.rotate_left(b),
            M::I32Rotr => a.rotate_right(b),
            M::I32Shl => a.wrapping_shl(b),
            M::I32ShrU => a.wrapping_shr(b),
            _ => unreachable!(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Tree {
    left: Map,
    right: Map,
    combine: Math,
    step: u32,
    window: Reg,
    registers: Reg,
    loop_cost: u8,
}

fn reduction(op: Op) -> Option<(M, Reg, Reg, Reg)> {
    match op {
        Op::Plus(d, a, b) => Some((M::I32Add, d, a, b)),
        Op::Math(k, d, a, b) => Some((k, d, a, b)),
        _ => None,
    }
}
impl Tree {
    pub(super) fn analyze(m: &Program, i: u32) -> Option<Self> {
        let f = m.functions[i as usize];
        let sig = &m.signatures[f.signature as usize];
        if sig.params() != [ValType::I32; 2] || sig.results() != [ValType::I32] || f.locals > 9 {
            return None;
        }
        let start = f.entry as usize;
        let end = m
            .functions
            .get(i as usize + 1)
            .map_or(m.code.len(), |f| f.entry as usize);
        if end.checked_sub(start)? > 32 {
            return None;
        }
        let [
            Op::Branch(when, _, 0, true),
            Op::Return(1),
            Op::Const(acc, seed),
            ref body @ ..,
            Op::Branch(back, _, cond, true),
            finish,
            Op::Return(ret),
        ] = m.code[start..end]
        else {
            return None;
        };
        let entry = m.targets[when as usize];
        let repeat = m.targets[back as usize];
        if acc < 2
            || entry.result.is_some()
            || repeat.result.is_some()
            || entry.pc != f.entry + 2
            || repeat.pc != f.entry + 3
        {
            return None;
        }
        let (combine, d, a, b) = reduction(finish)?;
        if d != ret || !((a == acc && b == 1) || (a == 1 && b == acc)) {
            return None;
        }
        let neutral = match combine {
            M::I32Add | M::I32Or | M::I32Xor => 0,
            M::I32Mul => 1,
            M::I32And => u32::MAX as u64,
            _ => return None,
        };
        if seed != neutral {
            return None;
        }
        let at = body.iter().position(|op| matches!(op, Op::Call(..)))?;
        let Op::Call(callee, window) = body[at] else {
            return None;
        };
        if callee != i || window <= acc {
            return None;
        }
        let mut g = Flow::new();
        g.trace(&body[..at])?;
        let (depth, x, child) = g.child(window)?;
        g.trace(&body[at + 1..])?;
        let (before, delta) = g.operands(depth, M::I32Add)?;
        let step = (g.constant(delta)? as u32).wrapping_neg();
        if step == 0
            || before.input() != Some(0)
            || g.value(0)? != depth
            || g.value(cond)? != depth
            || g.carried().any(|r| r > 1 && r != acc)
        {
            return None;
        }
        let (a, b) = g.operands(g.value(acc)?, combine)?;
        if !((a == child && b.input() == Some(acc)) || (b == child && a.input() == Some(acc))) {
            return None;
        }
        Some(Self {
            combine,
            step,
            window,
            registers: f.registers.try_into().ok()?,
            left: Map::analyze(&g, x)?,
            right: Map::analyze(&g, g.value(1)?)?,
            loop_cost: (body.len() + 1) as u8,
        })
    }

    pub(crate) fn run(
        &self,
        args: &[u64],
        slots: usize,
        frames: usize,
        fuel: &mut u64,
    ) -> Option<u64> {
        let depth = u32::try_from(args[0]).ok()?;
        if !depth.is_multiple_of(self.step) {
            return None;
        }
        let n = (depth / self.step) as usize;
        // Each level doubles the leaf count. Even a u64 fuel budget
        // cannot cover 64 levels. Check limits before any guest mutation.
        if n >= 64 || n >= frames || n * self.window as usize + self.registers as usize > slots {
            return None;
        }
        // A leaf executes entry + guard + return. Each non-leaf invocation
        // executes five fixed steps (entry, guard, seed, combine, return).
        // The tail loop visits every non-root invocation exactly once.
        let leaves = 1u64 << n;
        // Exactly half of these invocations are non-leaf when n > 0.
        // The remaining leaves are evaluated directly by their parent's tail.
        let cost = leaves
            .checked_mul(3)?
            .checked_add(2 * (leaves / 2))?
            .checked_add((leaves - 1).checked_mul(self.loop_cost as u64)?)?;
        let left = fuel.checked_sub(cost)?;
        let mut pending = [(0u32, 0u32); 64];
        let (mut x, mut d, mut top) = (args[1] as u32, depth, 0usize);
        let mut value = match self.combine {
            M::I32Mul => 1u32,
            M::I32And => u32::MAX,
            _ => 0,
        };
        loop {
            while d != 0 {
                pending[top] = (self.right.apply(x, d), d - self.step);
                top += 1;
                x = self.left.apply(x, d);
                d -= self.step;
            }
            value = match self.combine {
                M::I32Add => value.wrapping_add(x),
                M::I32Mul => value.wrapping_mul(x),
                M::I32And => value & x,
                M::I32Or => value | x,
                M::I32Xor => value ^ x,
                _ => unreachable!(),
            };
            if top == 0 {
                break;
            }
            top -= 1;
            (x, d) = pending[top];
        }
        *fuel = left;
        Some(value.into())
    }
}
