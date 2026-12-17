//! Owned bindings for a single instance. A host lends no pointers to guest code.
use super::*;

#[derive(Debug)]
pub enum Resource {
    Memory {
        bytes: Vec<u8>,
        maximum: Option<u64>,
        memory64: bool,
    },
    Table {
        element: ValType,
        values: Vec<Value>,
        maximum: Option<u32>,
    },
    Global {
        value: Value,
        mutable: bool,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) enum Required {
    Memory(u32),
    Table(u32, Option<u32>),
    Global(u32, ValType, bool),
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) enum Atom {
    Constant(u64),
    Global(u32),
    Binary(Math),
}
#[derive(Debug, Serialize, Deserialize)]
pub(super) enum Init {
    Bits(u64),
    Expr(Vec<Atom>),
}
impl Init {
    pub fn read(&self, globals: &[u64]) -> Result<u64, Trap> {
        let ops = match self {
            Self::Bits(v) => return Ok(*v),
            Self::Expr(ops) => ops,
        };
        let mut stack = vec![];
        for op in ops {
            let v = match *op {
                Atom::Constant(v) => v,
                Atom::Global(i) => *globals.get(i as usize).ok_or(Trap::Import)?,
                Atom::Binary(k) => {
                    let b = stack.pop().ok_or(Trap::Import)?;
                    let a = stack.pop().ok_or(Trap::Import)?;
                    k.eval(a, b)?
                }
            };
            stack.push(v)
        }
        if stack.len() != 1 {
            return Err(Trap::Import);
        }
        Ok(stack[0])
    }
}

#[derive(Default)]
pub(super) struct Bindings {
    pub memories: Vec<(Vec<u8>, Option<u64>)>,
    pub tables: Vec<(Vec<u64>, usize)>,
    pub globals: Vec<u64>,
}

fn fits<T: Ord>(expected: Option<T>, provided: Option<T>) -> bool {
    expected.is_none_or(|x| provided.is_some_and(|y| y <= x))
}
fn raw(m: &Program, v: Value, ty: ValType) -> Result<u64, Trap> {
    let bits = v.raw(ty).map_err(|_| Trap::Import)?;
    if ty == ValType::FuncRef && bits > m.functions.len() as u64 {
        return Err(Trap::Import);
    }
    Ok(bits)
}

impl Bindings {
    pub fn resolve(
        m: &Program,
        mut resolve: impl FnMut(&str, &str) -> Option<Resource>,
    ) -> Result<Self, Trap> {
        let mut result = Self::default();
        for (namespace, name, need) in &m.resources {
            let supplied = resolve(namespace, name).ok_or(Trap::Import)?;
            match (need, supplied) {
                (Required::Global(i, ty, mutability), Resource::Global { value, mutable })
                    if *i as usize == result.globals.len() && mutable == *mutability =>
                {
                    result.globals.push(raw(m, value, *ty)?);
                }
                (
                    Required::Memory(i),
                    Resource::Memory {
                        bytes,
                        maximum,
                        memory64,
                    },
                ) if *i as usize == result.memories.len() => {
                    let decl = m.memories.get(*i as usize).ok_or(Trap::Import)?;
                    let size = (bytes.len() / PAGE) as u64;
                    if !bytes.len().is_multiple_of(PAGE)
                        || memory64 != decl.wide
                        || size < decl.min
                        || !fits(decl.max, maximum)
                        || maximum.is_some_and(|cap| cap < size || cap > decl.limit())
                    {
                        return Err(Trap::Import);
                    }
                    result.memories.push((bytes, maximum));
                }
                (
                    Required::Table(i, max),
                    Resource::Table {
                        element,
                        values,
                        maximum,
                    },
                ) if *i as usize == result.tables.len() => {
                    let t = m.tables.get(*i as usize).ok_or(Trap::Import)?;
                    let ty = if t.external {
                        ValType::ExternRef
                    } else {
                        ValType::FuncRef
                    };
                    if ty != element
                        || values.len() < t.slots.len()
                        || values.len() > TABLE_LIMIT
                        || !fits(*max, maximum)
                        || maximum.is_some_and(|cap| (cap as usize) < values.len())
                    {
                        return Err(Trap::Import);
                    }
                    let bits = values
                        .into_iter()
                        .map(|v| raw(m, v, ty))
                        .collect::<Result<Vec<_>, _>>()?;
                    result.tables.push((
                        bits,
                        maximum.map_or(TABLE_LIMIT, |v| v as usize).min(TABLE_LIMIT),
                    ));
                }
                _ => return Err(Trap::Import),
            }
        }
        for g in &m.globals[result.globals.len()..] {
            result.globals.push(g.read(&result.globals)?);
        }
        Ok(result)
    }
}
