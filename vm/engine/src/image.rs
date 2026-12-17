//! Private, versioned build artifact. Authenticate its origin before loading.
//! The checksum detects damaged files. It provides no authentication.
use super::*;

const MAGIC: &[u8; 4] = b"RNKB";
// Includes variant order in Op, Math, Load and ValType, field order, and semantics.
pub const BYTECODE_VERSION: u32 = 3;
const HEADER: usize = 16;
const MAX_IMAGE: usize = 32 << 20;

impl Module {
    pub fn image(&self) -> Result<Vec<u8>, String> {
        let payload = postcard::to_allocvec(&self.0).map_err(|e| e.to_string())?;
        if payload.len() > MAX_IMAGE {
            return Err("bytecode length limit".into());
        }
        let mut out = Vec::with_capacity(payload.len() + HEADER);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&BYTECODE_VERSION.to_le_bytes());
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&crc32fast::hash(&payload).to_le_bytes());
        out.extend_from_slice(&payload);
        Ok(out)
    }

    /// Load a local compiler artifact. The structural checks below cannot
    /// establish that code came from an authorized publisher.
    pub fn load(bytes: &[u8]) -> Result<Self, String> {
        let payload = bytes.get(HEADER..).ok_or("missing bytecode header")?;
        if &bytes[..4] == MAGIC && bytes[4..8] != BYTECODE_VERSION.to_le_bytes() {
            return Err("incompatible RNKB version, rebuild the image with rnkit-vmc".into());
        }
        if payload.len() > MAX_IMAGE
            || &bytes[..4] != MAGIC
            || bytes[8..12] != (payload.len() as u32).to_le_bytes()
            || bytes[12..16] != crc32fast::hash(payload).to_le_bytes()
        {
            return Err("invalid bytecode header, size, version or checksum".into());
        }
        let (program, extra) =
            postcard::take_from_bytes::<Program>(payload).map_err(|e| e.to_string())?;
        if !extra.is_empty() {
            return Err("trailing bytecode".into());
        }
        program.verify()?;
        Ok(Module(program))
    }
}

impl Program {
    // Check every index used by the dispatcher before accepting a decoded
    // image, including branch table destinations and implicit argument windows.
    pub(super) fn verify(&self) -> Result<(), String> {
        let n = self.functions.len();
        if n > FUNC_LIMIT
            || self.imports.len() > n
            || !tables::valid(self)
            || self.code.len() > CODE_LIMIT
            || self.targets.len() > CODE_LIMIT
            || self.switches.len() > CODE_LIMIT
            || self.memories.iter().any(|decl| !decl.valid())
            || self.data.iter().any(|s| {
                s.target
                    .as_ref()
                    .is_some_and(|(i, _)| *i as usize >= self.memories.len())
            })
            || self.table_initializers.iter().any(|(i, _, v)| {
                *i as usize >= self.tables.len() || v.iter().any(|&x| x > n as u64)
            })
            || self.resources.iter().any(|(_, _, r)| match *r {
                Required::Memory(i) => i as usize >= self.memories.len(),
                Required::Table(i, _) => i as usize >= self.tables.len(),
                Required::Global(i, ..) => i as usize >= self.globals.len(),
            })
            || self.exports.values().any(|&i| i as usize >= n)
            || self.targets.iter().any(|t| t.pc as usize > self.code.len())
            || self
                .switches
                .iter()
                .any(|&i| i as usize >= self.targets.len())
            || self
                .signatures
                .iter()
                .any(|s| s.params.len() >= Reg::MAX as usize || s.result.len() >= Reg::MAX as usize)
            || self.start.is_some_and(|i| {
                self.functions
                    .get(i as usize)
                    .and_then(|f| self.signatures.get(f.signature as usize))
                    .is_none_or(|s| !s.params.is_empty() || !s.result.is_empty())
            })
        {
            return Err("invalid bytecode directory".into());
        }
        let mut next = 0;
        let mut switch_count = 0usize;
        for (i, f) in self.functions.iter().enumerate() {
            let sig = self
                .signatures
                .get(f.signature as usize)
                .ok_or("missing signature")?;
            if f.locals < sig.params.len()
                || f.registers < f.locals.max(1)
                || f.registers > Reg::MAX as usize
            {
                return Err("invalid frame size".into());
            }
            if i < self.imports.len() {
                if f.entry != UNSET || f.registers < sig.result.len() {
                    return Err("import points into code".into());
                }
                continue;
            }
            let start = f.entry as usize;
            let end = self
                .functions
                .get(i + 1)
                .map_or(self.code.len(), |f| f.entry as usize);
            if start != next
                || start >= end
                || end > self.code.len()
                || !matches!(
                    self.code[end - 1],
                    Op::Return(_)
                        | Op::ReturnMany(..)
                        | Op::Trap
                        | Op::Jump(..)
                        | Op::Switch(..)
                        | Op::Tail(..)
                        | Op::TailIndirect(..)
                )
            {
                return Err(format!("invalid function range {i}"));
            }
            next = end;
            let reg = |r: Reg| (r as usize) < f.registers;
            let table = |i: u32| (i as usize) < self.tables.len();
            let element = |i: u32| (i as usize) < self.elements.len();
            let function_table = |i: u32| table(i) && !self.tables[i as usize].external;
            let branch = |label: u32, val: Option<Reg>| {
                self.targets.get(label as usize).is_some_and(|t| {
                    (start..end).contains(&(t.pc as usize))
                        && match t.result {
                            None => t.count == 0,
                            Some(d) => {
                                t.count > 0
                                    && d as usize + t.count as usize <= f.registers
                                    && val.is_some_and(|v| {
                                        v as usize + t.count as usize <= f.registers
                                    })
                            }
                        }
                })
            };
            let args = |idx: u32, base: Reg| {
                self.signatures.get(idx as usize).is_some_and(|s| {
                    base as usize + s.params.len().max(s.result.len()) <= f.registers
                })
            };
            for (at, &op) in self.code[start..end].iter().enumerate() {
                let ok = match op {
                    Op::Trap => true,
                    Op::IndexedMemory(i) => self
                        .indexed
                        .get(i as usize)
                        .is_some_and(|op| op.valid(self, f.registers)),
                    Op::Grow(..) if self.memories.is_empty() => false,
                    Op::DataDrop(index) => (index as usize) < self.data.len(),
                    Op::MemoryInit(d, s, n, index) => {
                        reg(d) && reg(s) && reg(n) && (index as usize) < self.data.len()
                    }
                    Op::ReturnMany(d, n) => {
                        n > 1
                            && n as usize == sig.result.len()
                            && d as usize + n as usize <= f.registers
                    }
                    Op::Return(d) => sig.result.len() <= 1 && reg(d),
                    Op::Const(d, _) | Op::Absolute(_, d, _) | Op::Size(d) => reg(d),
                    Op::Get(r, g) | Op::Set(g, r) => reg(r) && (g as usize) < self.globals.len(),
                    Op::Mov(d, a)
                    | Op::Imm(_, d, a, _)
                    | Op::Add(d, a, _)
                    | Op::And(d, a, _)
                    | Op::Rot64(d, a, _)
                    | Op::Read(_, d, a, _)
                    | Op::Grow(d, a) => reg(d) && reg(a),
                    Op::Math(_, d, a, b)
                    | Op::Plus(d, a, b)
                    | Op::Minus(d, a, b)
                    | Op::Plus64(d, a, b)
                    | Op::Xor64(d, a, b)
                    | Op::Or64(d, a, b)
                    | Op::Copy(d, a, b)
                    | Op::Fill(d, a, b) => reg(d) && reg(a) && reg(b),
                    Op::Select(d, a, b, c) => reg(d) && reg(a) && reg(b) && reg(c),
                    Op::Write(size, a, b, _) => matches!(size, 1 | 2 | 4 | 8) && reg(a) && reg(b),
                    Op::Test(_, a, b, label, _) => reg(a) && reg(b) && branch(label, None),
                    Op::TestImm(_, a, _, label, _) => reg(a) && branch(label, None),
                    Op::Branch(label, v, c, _) => reg(c) && branch(label, Some(v)),
                    Op::Jump(label, v) => branch(label, Some(v)),
                    Op::Switch(offset, count, r, v) => {
                        // Each switch owns a disjoint slice. Checking them is linear.
                        let len = (count as usize).checked_add(1).ok_or("excessive switch")?;
                        let start = switch_count;
                        switch_count = start.checked_add(len).ok_or("switch overflow")?;
                        offset as usize == start
                            && reg(r)
                            && self
                                .switches
                                .get(start..switch_count)
                                .is_some_and(|s| s.iter().all(|&j| branch(j, Some(v))))
                    }
                    Op::Call(idx, base) => self
                        .functions
                        .get(idx as usize)
                        .is_some_and(|callee| args(callee.signature, base)),
                    Op::Indirect(ty, base, r, t) => function_table(t) && reg(r) && args(ty, base),
                    Op::Tail(idx, base) => self.functions.get(idx as usize).is_some_and(|callee| {
                        args(callee.signature, base)
                            && self.signatures[callee.signature as usize].results() == sig.results()
                    }),
                    Op::TailIndirect(ty, base, r, t) => {
                        function_table(t)
                            && reg(r)
                            && args(ty, base)
                            && self.signatures[ty as usize].results() == sig.results()
                    }
                    Op::TableInit(t, e, a, b, c) => {
                        table(t) && element(e) && reg(a) && reg(b) && reg(c)
                    }
                    Op::TableCopy(t, s, a, b, c) => {
                        table(t)
                            && table(s)
                            && self.tables[t as usize].external == self.tables[s as usize].external
                            && reg(a)
                            && reg(b)
                            && reg(c)
                    }
                    Op::TableGet(t, a, b) | Op::TableSet(t, a, b) => table(t) && reg(a) && reg(b),
                    Op::TableFill(t, a, b, c) | Op::TableGrow(t, a, b, c) => {
                        table(t) && reg(a) && reg(b) && reg(c)
                    }
                    Op::TableSize(t, a) => table(t) && reg(a),
                    Op::ElemDrop(e) => element(e),
                };
                if !ok {
                    return Err(format!("bad operand in function {i} at instruction {at}"));
                }
            }
        }
        if next != self.code.len() || switch_count != self.switches.len() {
            return Err("unclaimed code".into());
        }
        Ok(())
    }
}

#[cfg(all(test, feature = "compiler"))]
mod tests {
    use super::*;
    #[test]
    fn start_requires_an_existing_zero_arity_function_and_current_image_version() {
        let mut m = Module::compile(
            &wat::parse_str("(module (func (param i32)) (func (result i32) i32.const 0))").unwrap(),
        )
        .unwrap();
        let mut old = m.image().unwrap();
        old[4..8].copy_from_slice(&1u32.to_le_bytes());
        assert!(Module::load(&old).unwrap_err().contains("rebuild"));
        for i in [0, 1, 2, u32::MAX] {
            m.0.start = Some(i);
            assert!(Module::load(&m.image().unwrap()).is_err());
        }
    }

    #[test]
    fn corrupt_operands_are_rejected_even_with_a_recomputed_checksum() {
        let mut m = Module::compile(
            &wat::parse_str("(module (func (export \"f\") (result i32) i32.const 1))").unwrap(),
        )
        .unwrap();
        let valid = m.image().unwrap();
        let mut changed = valid.clone();
        for i in 0..valid.len() {
            changed[i] ^= 1;
            assert!(Module::load(&changed).is_err());
            changed[i] ^= 1;
        }
        for bad in [
            Op::Return(65000),
            Op::Jump(100, 0),
            Op::Call(77, 0),
            Op::Write(9, 0, 0, 0),
            Op::MemoryInit(0, 0, 0, 0),
            Op::DataDrop(u32::MAX),
            Op::Switch(0, u32::MAX, 0, 0),
        ] {
            m.0.code[0] = bad;
            let buf = postcard::to_allocvec(&m.0).unwrap();
            let mut file = valid[..HEADER].to_vec();
            file[8..12].copy_from_slice(&(buf.len() as u32).to_le_bytes());
            file[12..16].copy_from_slice(&crc32fast::hash(&buf).to_le_bytes());
            file.extend(buf);
            assert!(Module::load(&file).is_err());
        }
    }
}
