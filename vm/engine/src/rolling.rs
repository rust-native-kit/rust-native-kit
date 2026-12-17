//! Accumulator loops have a true dependency between iterations. Keep
//! the carried state local instead of vectorizing across that dependency.
//! Leave the final iteration to the normal path to produce all temporaries.
use super::*;

#[derive(Debug)]
pub(super) struct Rolling {
    pub start: usize,
    sequence: Sequence,
}

#[derive(Debug)]
enum Sequence {
    Countdown(Countdown),
    Scan(bytes::Scan),
    Accumulate(bytes::Accumulate),
    Smoothing(Box<smoothing::Plan>),
    Remainder { a: Reg, b: Reg, tmp: Reg },
}

#[derive(Debug)]
struct Countdown {
    len: u64,
    counter: Reg,
    step: u32,
    wide: bool,
    carried: Reg,
    op: Math,
    operand: Reg,
    invariant: Option<(Math, u32)>,
    bias: u32,
}

pub(super) fn analyze(m: &Program, pc: usize, op: Op) -> Option<Rolling> {
    use crate::Math as M;
    use Op::*;
    let label = match op {
        Branch(label, ..) | Test(_, _, _, label, _) => label,
        _ => return None,
    };
    let start = m.targets[label as usize].pc as usize;
    if (4..=24).contains(&pc.saturating_sub(start))
        && let Some(scan) = bytes::Scan::analyze(m, start, pc)
    {
        return Some(Rolling {
            start,
            sequence: Sequence::Scan(scan),
        });
    }
    if (7..=32).contains(&pc.saturating_sub(start))
        && let Some(plan) = bytes::Accumulate::analyze(m, start, pc)
    {
        return Some(Rolling {
            start,
            sequence: Sequence::Accumulate(plan),
        });
    }
    let Branch(label, _, cond, yes) = op else {
        return None;
    };
    let t = m.targets[label as usize];
    let start = t.pc as usize;
    if t.result.is_some() || !(2..=48).contains(&pc.checked_sub(start)?) {
        return None;
    }
    let block = &m.code[start..pc];
    if block.len() > 6 {
        if !yes {
            return None;
        }
        return Some(Rolling {
            start,
            sequence: Sequence::Smoothing(Box::new(smoothing::analyze(block, cond)?)),
        });
    }
    // A two-register Euclidean recurrence. The three writes are all
    // overwritten by the final scalar iteration. Reject any aliasing.
    if let [
        Mov(tmp, b),
        Math(M::I32RemU, rem, a, divisor),
        Mov(dst, saved),
    ] = *block
        && yes
        && cond == rem
        && rem == b
        && divisor == b
        && dst == a
        && saved == tmp
        && a != b
        && tmp != a
        && tmp != b
    {
        return Some(Rolling {
            start,
            sequence: Sequence::Remainder { a, b, tmp },
        });
    }
    let (ops, test, flag) = match block {
        [ops @ .., Math(M::I64Eqz | M::I32Eqz, d, c, _)] if !yes && *d == cond => {
            (ops, *c, Some(*d))
        }
        _ if yes => (block, cond, None),
        _ => return None,
    };
    let (body, step, wide) = match ops {
        [body @ .., Imm(M::I64Sub, d, a, k)] if *d == test && d == a => (body, *k, true),
        [body @ .., Add(d, a, k)] if *d == test && d == a => (body, k.wrapping_neg(), false),
        _ => return None,
    };
    if step == 0 || flag == Some(test) {
        return None;
    }
    if flag.is_some() && matches!(block.last(), Some(Math(M::I64Eqz, ..))) != wide {
        return None;
    }
    let (body, add) = match body {
        [b @ .., Add(d, a, k)] => (b, Some((*d, *a, *k))),
        _ => (body, None),
    };
    let (&main, prefix) = body.split_last()?;
    let (k, tmp, x, y) = match main {
        Plus(d, x, y) => (M::I32Add, d, x, y),
        Minus(d, x, y) => (M::I32Sub, d, x, y),
        Math(k, d, x, y)
            if matches!(
                k,
                M::I32Mul
                    | M::I32DivU
                    | M::I32RemU
                    | M::I32Xor
                    | M::I32And
                    | M::I32Or
                    | M::I32Rotl
                    | M::I32Rotr
                    | M::I32Shl
                    | M::I32ShrU
            ) =>
        {
            (k, d, x, y)
        }
        _ => return None,
    };
    let (dst, from, bias) = add.unwrap_or((tmp, tmp, 0));
    if dst != x || from != tmp || [tmp, x].contains(&test) || flag == Some(x) || x == y {
        return None;
    }
    let (operand, invariant) = match prefix {
        [] => (y, None),
        [Imm(k, d, a, n)] if *d == y => (*a, Some((*k, *n))),
        [And(d, a, n)] if *d == y => (*a, Some((M::I32And, *n))),
        [Add(d, a, n)] if *d == y => (*a, Some((M::I32Add, *n))),
        _ => return None,
    };
    // Only the accumulator and counter may change among inputs.
    if [test, tmp, x].contains(&operand)
        || flag == Some(operand)
        || (invariant.is_some() && (operand == y || y == test))
    {
        return None;
    }
    Some(Rolling {
        start,
        sequence: Sequence::Countdown(Countdown {
            len: (pc + 1 - start) as u64,
            counter: test,
            step,
            wide,
            carried: x,
            op: k,
            operand,
            invariant,
            bias,
        }),
    })
}
impl Rolling {
    pub(super) fn run(&self, r: &mut [u64], fuel: &mut u64, memory: &mut [u8]) -> Option<usize> {
        match self.sequence {
            Sequence::Accumulate(ref plan) => plan.run(r, memory, fuel),
            Sequence::Scan(ref scan) => scan.run(r, memory, fuel),
            Sequence::Smoothing(ref filter) => filter.run(r, fuel),
            Sequence::Countdown(ref countdown) => {
                countdown.run(r, fuel);
            }
            Sequence::Remainder { a, b, tmp } => {
                let mut x = r[a as usize] as u32;
                let mut y = r[b as usize] as u32;
                // The initial move is already charged. Publish the saved
                // divisor, both results and the fallthrough PC together.
                while y != 0 && *fuel >= 3 {
                    let next = x % y;
                    if next == 0 {
                        *fuel -= 3;
                        r[tmp as usize] = y.into();
                        r[a as usize] = y.into();
                        r[b as usize] = 0;
                        return Some(self.start + 4);
                    }
                    if *fuel < 4 {
                        break;
                    }
                    x = y;
                    y = next;
                    *fuel -= 4;
                }
                r[a as usize] = x.into();
                r[b as usize] = y.into();
            }
        }
        None
    }
}
impl Countdown {
    fn run(&self, r: &mut [u64], fuel: &mut u64) -> bool {
        let counter = r[self.counter as usize];
        let step = self.step as u64;
        if (!self.wide && counter > u32::MAX.into()) || !counter.is_multiple_of(step) {
            return false;
        }
        let n = counter / step;
        if n < 2 || n - 1 > *fuel / self.len {
            return false;
        }
        let mut y = r[self.operand as usize];
        if let Some((k, b)) = self.invariant {
            let Ok(val) = k.eval(y, b.into()) else {
                return false;
            };
            y = val;
        }
        let mut x = r[self.carried as usize];
        macro_rules! roll{
            ($($op:ident),*)=>{match self.op{
                $(Math::$op=>for _ in 1..n {
                    let Ok(val)=Math::$op.eval(x,y) else{return false};
                    x=(val as u32).wrapping_add(self.bias) as u64;
                },)*
                _=>unreachable!(),
            }}
        }
        roll!(
            I32Add, I32Sub, I32Mul, I32DivU, I32RemU, I32Xor, I32And, I32Or, I32Rotl, I32Rotr,
            I32Shl, I32ShrU
        );
        r[self.carried as usize] = x;
        r[self.counter as usize] = step;
        *fuel -= (n - 1) * self.len;
        true
    }
}
