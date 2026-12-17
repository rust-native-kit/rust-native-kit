//! Small, link-time data-flow graph for straight-line arithmetic.
//! Input values have stable IDs. Every later definition gets a fresh ID
//! so aliases and reused scratch registers cannot change an earlier edge.
//! Unsupported effects and potentially trapping instructions stop analysis.
use super::*;
const REGS: usize = 32;
const NODES: usize = 96;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Id(u8);
impl Id {
    pub fn input(self) -> Option<Reg> {
        ((self.0 as usize) < REGS).then_some(self.0 as Reg)
    }
}
#[derive(Clone, Copy)]
enum Node {
    Input,
    Const(u64),
    Apply(Math, Id, Id),
    Child,
}

pub(super) struct Flow {
    nodes: [Node; NODES],
    next: usize,
    values: [Id; REGS],
    reads: u32,
}

impl Flow {
    pub fn new() -> Self {
        Self {
            nodes: [Node::Input; NODES],
            next: REGS,
            values: std::array::from_fn(|i| Id(i as u8)),
            reads: 0,
        }
    }
    pub fn value(&self, r: Reg) -> Option<Id> {
        self.values
            .get(r as usize)
            .copied()
            .filter(|v| v.0 != u8::MAX)
    }
    fn read(&mut self, r: Reg) -> Option<Id> {
        let v = self.value(r)?;
        if let Some(source) = v.input() {
            self.reads |= 1 << source;
        }
        Some(v)
    }
    fn node(&mut self, v: Node) -> Option<Id> {
        let id = Id(self.next as u8);
        *self.nodes.get_mut(self.next)? = v;
        self.next += 1;
        Some(id)
    }
    pub fn constant(&self, v: Id) -> Option<u64> {
        if let Node::Const(n) = self.nodes[v.0 as usize] {
            Some(n)
        } else {
            None
        }
    }
    pub fn expr(&self, v: Id) -> Option<(Math, Id, Id)> {
        if let Node::Apply(op, x, y) = self.nodes[v.0 as usize] {
            Some((op, x, y))
        } else {
            None
        }
    }
    pub fn operands(&self, v: Id, k: Math) -> Option<(Id, Id)> {
        let (op, x, y) = self.expr(v)?;
        (k == op).then_some((x, y))
    }
    // Only registers read before their first write carry information from
    // one trip to the next. All other values are rematerialized on exit.
    pub fn carried(&self) -> impl Iterator<Item = Reg> + '_ {
        (0..REGS as Reg)
            .filter(|&r| self.reads & (1 << r) != 0 && self.values[r as usize].input() != Some(r))
    }
    pub fn invariant(&self, v: Id) -> Option<Operand> {
        if let Some(n) = self.constant(v) {
            return Some(Operand::Literal(n));
        }
        let r = v.input()?;
        (self.value(r)? == v).then_some(Operand::Register(r))
    }
    pub fn trace(&mut self, ops: &[Op]) -> Option<()> {
        for &op in ops {
            use Math as M;
            let (k, d, a, b, imm) = match op {
                Op::Mov(d, a) => {
                    let v = self.read(a)?;
                    *self.values.get_mut(d as usize)? = v;
                    continue;
                }
                Op::Const(d, n) => {
                    let v = self.node(Node::Const(n))?;
                    *self.values.get_mut(d as usize)? = v;
                    continue;
                }
                Op::Math(k, d, a, b) => (k, d, a, b, None),
                Op::Imm(k, d, a, n) => (k, d, a, 0, Some(n)),
                Op::Add(d, a, n) => (M::I32Add, d, a, 0, Some(n)),
                Op::And(d, a, n) => (M::I32And, d, a, 0, Some(n)),
                Op::Plus(d, a, b) => (M::I32Add, d, a, b, None),
                Op::Minus(d, a, b) => (M::I32Sub, d, a, b, None),
                _ => return None,
            };
            if !k.total() {
                return None;
            }
            let x = self.read(a)?;
            let y = if k.unary() {
                x
            } else if let Some(n) = imm {
                self.node(Node::Const(n.into()))?
            } else {
                self.read(b)?
            };
            let v = self.node(Node::Apply(k, x, y))?;
            *self.values.get_mut(d as usize)? = v;
        }
        Some(())
    }
    // Used only for a validated call to the same pure binary function.
    // The callee owns every slot from its argument base to the high-water
    // mark. Invalidate that suffix instead of retaining old aliases.
    pub fn child(&mut self, base: Reg) -> Option<(Id, Id, Id)> {
        let x = self.read(base)?;
        let y = self.read(base.checked_add(1)?)?;
        let result = self.node(Node::Child)?;
        self.values[base as usize..].fill(Id(u8::MAX));
        self.values[base as usize] = result;
        Some((x, y, result))
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Operand {
    Literal(u64),
    Register(Reg),
}
impl Operand {
    pub fn get(self, r: &[u64]) -> u64 {
        match self {
            Self::Literal(v) => v,
            Self::Register(i) => r[i as usize],
        }
    }
}
