//! Collapse chains of side-effect-free integer folds. Every logical
//! invocation still consumes its stack and instruction budget. If the whole
//! chain cannot be proved to finish within the limits, execute it normally.
use super::*;
mod tree;

/// Resolved once per callee. Guards may read parameters only and have no
/// effects before deciding between returning a parameter and entering the body.
#[derive(Debug, Clone, Copy)]
pub(super) enum Entry {
    General,
    Fold(Fold),
    Tree(tree::Tree),
    Compare(bytes::Compare),
    Guard {
        src: Reg,
        ret: Reg,
        params: Reg,
        kind: Math,
        imm: u32,
        yes: bool,
        body: u32,
        memoize: bool,
    },
}
pub(super) fn entry(m: &Program, i: u32) -> Entry {
    if let Some(fold) = analyze(m, i) {
        return Entry::Fold(fold);
    }
    if let Some(tree) = tree::Tree::analyze(m, i) {
        return Entry::Tree(tree);
    }
    let f = m.functions[i as usize];
    if let Some(cmp) = bytes::Compare::analyze(m, f) {
        return Entry::Compare(cmp);
    }
    let Some([guard, Op::Return(ret), ..]) = m.code.get(f.entry as usize..) else {
        return Entry::General;
    };
    let (src, kind, imm, t, yes) = match *guard {
        Op::Branch(t, _, src, yes) => (src, Math::I64Ne, 0, t, yes),
        Op::TestImm(k, src, imm, t, yes)
            if matches!(
                k,
                Math::I32GeS
                    | Math::I32LtS
                    | Math::I32GeU
                    | Math::I32LtU
                    | Math::I32Eq
                    | Math::I32Ne
            ) =>
        {
            (src, k, imm, t, yes)
        }
        _ => return Entry::General,
    };
    let params = m.signatures[f.signature as usize].params.len() as Reg;
    let t = m.targets[t as usize];
    if src >= params || *ret >= params || t.result.is_some() {
        return Entry::General;
    }
    Entry::Guard {
        src,
        ret: *ret,
        params,
        kind,
        imm,
        yes,
        body: t.pc,
        memoize: repeated_subproblems(m, i),
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Fold {
    stride: usize,
    registers: usize,
    seed: u64,
    delta: u32,
    op: Math,
}

fn analyze(m: &Program, i: u32) -> Option<Fold> {
    use Op::*;
    let f = m.functions[i as usize];
    let sig = &m.signatures[f.signature as usize];
    if sig.params() != [ValType::I32] || f.locals != 1 || f.entry == UNSET {
        return None;
    }
    let code = m.code.get(f.entry as usize..)?;
    // A conditional base case, a tail-position subproblem, and a
    // commutative reduction on return. There must be no other effects.
    let &[
        Branch(t, _, 0, true),
        Const(dst, seed),
        Jump(out, val),
        Add(arg, 0, delta),
        Call(rec, slot),
        combine,
        Return(ret),
    ] = code.first_chunk::<7>()?
    else {
        return None;
    };
    let guard = m.targets[t as usize];
    let exit = m.targets[out as usize];
    if guard.pc != f.entry + 3
        || guard.result.is_some()
        || exit.pc != f.entry + 6
        || rec != i
        || dst != val
        || exit.result.unwrap_or(val) != ret
        || arg != slot
        || slot == 0
    {
        return None;
    }
    let (op, d, a, b) = match combine {
        Plus(d, a, b) => (crate::Math::I32Add, d, a, b),
        Plus64(d, a, b) => (crate::Math::I64Add, d, a, b),
        Xor64(d, a, b) => (crate::Math::I64Xor, d, a, b),
        Or64(d, a, b) => (crate::Math::I64Or, d, a, b),
        Math(k, d, a, b) => (k, d, a, b),
        _ => return None,
    };
    if d != ret || !matches!((a,b),(0,v)|(v,0) if v==slot) {
        return None;
    }
    Some(Fold {
        op,
        stride: slot as usize,
        registers: f.registers,
        seed,
        delta,
    })
}

impl Fold {
    pub(super) fn run(
        &self,
        input: u64,
        slots: usize,
        frames: usize,
        fuel: &mut u64,
    ) -> Option<u64> {
        let first = u32::try_from(input).ok()?;
        let step = self.delta.wrapping_neg();
        if step == 0 || !first.is_multiple_of(step) {
            return None;
        }
        let n = first / step;
        if n as usize >= frames
            || (n as usize)
                .checked_mul(self.stride)?
                .checked_add(self.registers)?
                > slots
        {
            return None;
        }
        // Non-leaf: enter, branch, add, call, combine, return.
        // Leaf: enter, branch, const, jump, return.
        let remaining = fuel.checked_sub(6 * u64::from(n) + 5)?;
        let mut acc = self.seed;
        // Evaluate in the original return order. Do not memoize results.
        macro_rules! fold {
            ($($k:ident),+) => {
                match self.op {
                    $(Math::$k=>for j in 1..=n {
                        acc=Math::$k.eval(acc,u64::from(j*step)).ok()?;
                    },)+
                    _=>return None
                }
            }
        }
        fold!(
            I32Add, I64Add, I32Mul, I64Mul, I32And, I64And, I32Or, I64Or, I32Xor, I64Xor
        );
        *fuel = remaining;
        Some(acc)
    }
}

// Only a self-contained, scalar recurrence can reuse previous results.
// Limit analysis to small bodies and require multiple recursive edges or
// a loop. Caching a simple linear chain would only add work.
fn repeated_subproblems(m: &Program, i: u32) -> bool {
    let f = m.functions[i as usize];
    let sig = &m.signatures[f.signature as usize];
    if sig.params() != [ValType::I32] || sig.results() != [ValType::I32] {
        return false;
    }
    let start = f.entry as usize;
    let end = m
        .functions
        .get(i as usize + 1)
        .map_or(m.code.len(), |next| next.entry as usize);
    if end <= start || end - start > 128 {
        return false;
    }
    let mut calls = 0;
    let mut back_edge = false;
    for (j, op) in m.code[start..end].iter().enumerate() {
        match *op {
            Op::Call(callee, _) if callee == i => calls += 1,
            Op::Jump(label, _)
            | Op::Branch(label, ..)
            | Op::Test(_, _, _, label, _)
            | Op::TestImm(_, _, _, label, _) => {
                back_edge |= m.targets[label as usize].pc as usize <= start + j;
            }
            Op::Const(..)
            | Op::Mov(..)
            | Op::Add(..)
            | Op::Plus(..)
            | Op::Minus(..)
            | Op::And(..)
            | Op::Select(..)
            | Op::Return(..) => {}
            Op::Math(k, ..) | Op::Imm(k, ..)
                if matches!(
                    k,
                    Math::I32Eq
                        | Math::I32Ne
                        | Math::I32Eqz
                        | Math::I32GtU
                        | Math::I32GtS
                        | Math::I32GeU
                        | Math::I32GeS
                        | Math::I32LeS
                        | Math::I32LeU
                        | Math::I32LtS
                        | Math::I32LtU
                        | Math::I32Add
                        | Math::I32Sub
                        | Math::I32Mul
                        | Math::I32Xor
                        | Math::I32Or
                        | Math::I32And
                        | Math::I32Shl
                        | Math::I32ShrU
                        | Math::I32ShrS
                ) => {}
            // Reject memory, globals, imports, indirect or other callees,
            // and all opcodes not explicitly audited above.
            _ => return false,
        }
    }
    calls > 1 || (calls == 1 && back_edge)
}

// One invocation, one pure function, bounded space. A hit at a shallower
// depth and a lower register base has at least the original headroom.
// Re-charge the entire successful subtree, including its logical entry.
#[derive(Clone, Copy, Default)]
struct Call {
    base: usize,
    input: u64,
    fuel: u64,
}
#[derive(Clone, Copy, Default)]
struct Slot {
    active: Option<Call>,
    saved: Option<(Call, usize, u64)>,
}
pub(super) struct Memo {
    function: u32,
    slots: Vec<Slot>,
}

impl Memo {
    const SIZE: usize = 32;
    pub(super) fn new(function: u32) -> Self {
        Self {
            function,
            slots: vec![Slot::default(); Self::SIZE],
        }
    }
    pub(super) fn enter(
        &mut self,
        function: u32,
        input: u64,
        base: usize,
        depth: usize,
        fuel: &mut u64,
    ) -> Option<u64> {
        if function != self.function {
            return None;
        }
        if let Some((prior, height, value)) = self.slots[input as usize % Self::SIZE].saved
            && prior.input == input
            && base <= prior.base
            && depth <= height
            && let Some(left) = fuel.checked_sub(prior.fuel)
        {
            *fuel = left;
            return Some(value);
        }
        if let Some(slot) = self.slots.get_mut(depth) {
            slot.active = Some(Call {
                base,
                input,
                fuel: *fuel,
            });
        }
        None
    }
    pub(super) fn finish(&mut self, depth: usize, fuel: u64, value: u64) {
        if let Some(slot) = self.slots.get_mut(depth)
            && let Some(mut call) = slot.active.take()
        {
            call.fuel -= fuel;
            self.slots[call.input as usize % Self::SIZE].saved = Some((call, depth, value));
        }
    }
}
