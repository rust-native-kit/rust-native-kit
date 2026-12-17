//! Local data flow over the validated, lowered register program. A block
//! never spans a control-flow join, a call window or a side exit.
use super::*;
use Op::*;

fn ends_block(op: Op) -> bool {
    matches!(
        op,
        Jump(..)
            | Branch(..)
            | Switch(..)
            | Test(..)
            | TestImm(..)
            | Call(..)
            | Indirect(..)
            | Tail(..)
            | TailIndirect(..)
            | Return(_)
            | IndexedMemory(..)
            | ReturnMany(..)
            | Trap
    )
}

// Both passes must agree about the operands. Calls read an implicit argument
// range. We keep *all* registers live at their entry and forget aliases on exit.
fn inputs(op: &mut Op, mut visit: impl FnMut(&mut Reg)) {
    match op {
        Mov(_, a)
        | Imm(_, _, a, _)
        | Add(_, a, _)
        | And(_, a, _)
        | Rot64(_, a, _)
        | Read(_, _, a, _)
        | Grow(_, a)
        | Set(_, a)
        | TestImm(_, a, ..)
        | Return(a)
        | Indirect(_, _, a, _)
        | TailIndirect(_, _, a, _)
        | TableGet(_, _, a) => visit(a),
        Math(k, _, a, b) | Test(k, a, b, ..) => {
            visit(a);
            if !k.unary() {
                visit(b)
            }
        }
        Plus(_, a, b)
        | Minus(_, a, b)
        | Plus64(_, a, b)
        | Xor64(_, a, b)
        | Or64(_, a, b)
        | TableSet(_, a, b)
        | TableGrow(_, _, a, b)
        | Write(_, a, b, _) => {
            visit(a);
            visit(b)
        }
        Select(_, a, b, c)
        | Copy(a, b, c)
        | Fill(a, b, c)
        | MemoryInit(a, b, c, _)
        | TableInit(_, _, a, b, c)
        | TableCopy(_, _, a, b, c)
        | TableFill(_, a, b, c) => {
            visit(a);
            visit(b);
            visit(c)
        }
        // A result-less branch may carry an unused placeholder. Both
        // visitors tolerate those indices and keep real payloads live.
        Branch(_, v, c, _) | Switch(_, _, c, v) => {
            visit(c);
            visit(v)
        }
        Jump(_, v) => visit(v),
        IndexedMemory(..) | ReturnMany(..) | Call(..) | Tail(..) | TableSize(..) | ElemDrop(_)
        | Const(..) | Get(..) | Absolute(..) | Size(_) | Trap | DataDrop(_) => {}
    }
}

fn output(op: Op) -> Option<Reg> {
    match op {
        Const(d, _)
        | Mov(d, _)
        | Math(_, d, ..)
        | Imm(_, d, ..)
        | Add(d, ..)
        | Plus(d, ..)
        | Minus(d, ..)
        | And(d, ..)
        | Plus64(d, ..)
        | Xor64(d, ..)
        | Or64(d, ..)
        | Rot64(d, ..)
        | Select(d, ..)
        | Get(d, _)
        | Absolute(_, d, _)
        | Read(_, d, ..)
        | Size(d)
        | TableGrow(_, d, ..)
        | TableSize(_, d)
        | TableGet(_, d, _)
        | Grow(d, _) => Some(d),
        _ => None,
    }
}

fn removable(op: Op) -> bool {
    match op {
        // Keep all potentially trapping arithmetic unless a successful
        // evaluation already replaced it with a constant.
        Math(k, ..) | Imm(k, ..) => k.total(),
        Read(..) | Absolute(..) | Grow(..) | TableGrow(..) | TableGet(..) => false,
        _ => true, // Only called for single-register definitions.
    }
}

#[derive(Clone, Copy, Default)]
struct ValueInfo {
    written: u32,
    source: Option<Reg>,
    known: Option<u64>,
}

fn fold(op: Op, value: impl Fn(Reg) -> Option<u64>) -> Op {
    use crate::Math as M;
    // A propagated literal can occur on either side. Retain operand order
    // for traps, floating-point NaNs and noncommutative operations.
    let commutative = |k: M, d, a, b| {
        let (r, v) = match (value(a), value(b)) {
            (Some(x), Some(y)) => return k.eval(x, y).map_or(op, |v| Const(d, v)),
            (Some(n), None) => (b, n),
            (None, Some(n)) => (a, n),
            _ => return op,
        };
        let Ok(n) = u32::try_from(v) else {
            return op;
        };
        match k {
            M::I32Add => Add(d, r, n),
            M::I32And => And(d, r, n),
            _ => Imm(k, d, r, n),
        }
    };
    let eval = |k: M, d, a, b| {
        value(a)
            .zip(b)
            .and_then(|(x, y)| k.eval(x, y).ok())
            .map_or(op, |n| Const(d, n))
    };
    match op {
        Add(d, a, 0)
        | Rot64(d, a, 0)
        | And(d, a, u32::MAX)
        | Imm(M::I32Mul | M::I64Mul | M::I32DivU | M::I64DivU, d, a, 1)
        | Imm(M::I32Or | M::I32Xor | M::I64Or | M::I64Xor, d, a, 0) => Mov(d, a),
        Add(d, a, n) => eval(M::I32Add, d, a, Some(n.into())),
        And(d, a, n) => eval(M::I32And, d, a, Some(n.into())),
        Rot64(d, a, n) => eval(M::I64Rotl, d, a, Some(n.into())),
        Plus(d, a, b) => commutative(M::I32Add, d, a, b),
        Minus(d, a, b) => eval(M::I32Sub, d, a, value(b)),
        Plus64(d, a, b) => commutative(M::I64Add, d, a, b),
        Xor64(d, a, b) => commutative(M::I64Xor, d, a, b),
        Or64(d, a, b) => commutative(M::I64Or, d, a, b),
        Math(
            k @ (M::I32Mul
            | M::I32Xor
            | M::I32Or
            | M::I32And
            | M::I32Eq
            | M::I32Ne
            | M::I64Mul
            | M::I64And
            | M::I64Eq
            | M::I64Ne),
            d,
            a,
            b,
        ) => commutative(k, d, a, b),
        Imm(k, d, a, n) => eval(k, d, a, Some(n.into())),
        Math(k, d, a, b) => eval(k, d, a, if k.unary() { Some(0) } else { value(b) }),
        Select(d, a, b, c) => match value(c) {
            Some(0) => Mov(d, b),
            Some(_) => Mov(d, a),
            None if a == b => Mov(d, a),
            _ => op,
        },
        // Wasm adds memarg offsets without wrapping. Only fold addresses
        // whose full sum fits. Overflow must still trap at execution.
        Read(k, d, a, n) => value(a)
            .and_then(|x| u32::try_from(x).ok()?.checked_add(n))
            .map_or(op, |addr| Absolute(k, d, addr)),
        _ => op,
    }
}

pub(super) fn run(m: &mut Program) {
    let len = m.code.len();
    let mut leaders = vec![false; len + 1];
    // Structured blocks allocate labels even when no edge uses them.
    // Only real predecessors invalidate the fall-through register facts.
    let mut mark = |label: u32| leaders[m.targets[label as usize].pc as usize] = true;
    for &op in &m.code {
        match op {
            Jump(l, _) | Branch(l, ..) | Test(_, _, _, l, _) | TestImm(_, _, _, l, _) => mark(l),
            _ => {}
        }
    }
    for &label in &m.switches {
        mark(label);
    }
    for f in &m.functions[m.imports.len()..] {
        leaders[f.entry as usize] = true;
    }
    let slots = m.functions.iter().map(|f| f.registers).max().unwrap_or(0);
    let mut facts = vec![ValueInfo::default(); slots];
    let mut last = vec![(0usize, false); slots];
    let mut remap = vec![0u32; len + 1];
    let mut start = 0;
    let mut out = 0;
    while start < len {
        let mut end = start;
        loop {
            let mut op = m.code[end];
            let info = |r: Reg| facts.get(r as usize).filter(|v| v.written > start as u32);
            let span = match op {
                Jump(l, _) | Branch(l, ..) => m.targets[l as usize].count > 1,
                Switch(first, ..) => m.targets[m.switches[first as usize] as usize].count > 1,
                _ => false,
            };
            inputs(&mut op, |r| {
                if span {
                    return;
                }
                if let Some(v) = info(*r)
                    && let Some(a) = v.source
                    && facts[a as usize].written < v.written
                {
                    *r = a;
                }
            });
            op = fold(op, |r| info(r)?.known);
            if let Some(d) = output(op) {
                let (source, known) = match op {
                    Mov(_, a) if a != d => (Some(a), info(a).and_then(|v| v.known)),
                    Const(_, n) => (None, Some(n)),
                    _ => (None, None),
                };
                facts[d as usize] = ValueInfo {
                    written: end as u32 + 1,
                    source,
                    known,
                };
            }
            m.code[end] = op;
            end += 1;
            if end == len || leaders[end] || ends_block(op) {
                break;
            }
        }
        // Stamps avoid clearing a full register file per block, even for
        // large functions with many incoming edges. Unless the block ends
        // in a return or trap, assume its successors need all registers.
        let exits = matches!(m.code[end - 1], Return(_) | Trap);
        for pc in (start..end).rev() {
            let mut op = m.code[pc];
            if let Some(d) = output(op) {
                let (stamp, dead) = last[d as usize];
                if matches!(op, Mov(_, a) if a == d)
                    || (if stamp > start { dead } else { exits }) && removable(op)
                {
                    remap[pc] = UNSET;
                    continue;
                }
                last[d as usize] = (end, true);
            }
            inputs(&mut op, |r| {
                if let Some(slot) = last.get_mut(*r as usize) {
                    *slot = (end, false)
                }
            });
        }
        for (pc, map) in remap.iter_mut().enumerate().take(end).skip(start) {
            let keep = *map != UNSET;
            *map = out as u32;
            if keep {
                m.code[out] = m.code[pc];
                out += 1;
            }
        }
        start = end;
    }
    remap[len] = out as u32;
    m.code.truncate(out);
    for f in &mut m.functions[m.imports.len()..] {
        f.entry = remap[f.entry as usize];
    }
    for t in &mut m.targets {
        t.pc = remap[t.pc as usize];
    }
}
