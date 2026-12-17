use super::*;
use wasmparser::{
    BlockType, DataKind, ElementItems, ElementKind, ExternalKind, FunctionBody, Operator as W,
    Parser, Payload, TypeRef, Validator, WasmFeatures,
};

const MODULE_LIMIT: usize = 8 * 1024 * 1024;
fn numeric(ty: &wasmparser::ValType) -> Result<ValType, String> {
    use wasmparser::ValType as Ty;
    Ok(match ty {
        Ty::I32 => ValType::I32,
        Ty::I64 => ValType::I64,
        Ty::F32 => ValType::F32,
        Ty::F64 => ValType::F64,
        Ty::Ref(ty) if *ty == wasmparser::RefType::FUNCREF => ValType::FuncRef,
        Ty::Ref(ty) if *ty == wasmparser::RefType::EXTERNREF => ValType::ExternRef,
        _ => return Err("unsupported value type".into()),
    })
}

// The validator has checked the stack types and allowed constant operators.
fn init(e: wasmparser::ConstExpr<'_>) -> Result<Init, String> {
    use resources::Atom;
    let mut expr = vec![];
    for w in e.get_operators_reader() {
        expr.push(match w.map_err(|e| e.to_string())? {
            W::I32Const { value } => Atom::Constant(value as u32 as u64),
            W::I64Const { value } => Atom::Constant(value as u64),
            W::F32Const { value } => Atom::Constant(value.bits() as u64),
            W::F64Const { value } => Atom::Constant(value.bits()),
            W::RefNull { .. } => Atom::Constant(0),
            W::RefFunc { function_index } => Atom::Constant(u64::from(function_index) + 1),
            W::GlobalGet { global_index } => Atom::Global(global_index),
            W::End => break,
            op => {
                let Some((
                    k @ (Math::I32Add
                    | Math::I32Sub
                    | Math::I32Mul
                    | Math::I64Add
                    | Math::I64Sub
                    | Math::I64Mul),
                    true,
                )) = Math::decode(&op)
                else {
                    return Err("unsupported initializer".into());
                };
                Atom::Binary(k)
            }
        })
    }
    if let [Atom::Constant(v)] = expr[..] {
        return Ok(Init::Bits(v));
    }
    Ok(Init::Expr(expr))
}

fn table(t: wasmparser::TableType, remaining: &mut usize) -> Result<tables::Table, String> {
    if t.table64 {
        return Err("64-bit table indices are unsupported".into());
    }
    let size = usize::try_from(t.initial).map_err(|_| "table limit")?;
    *remaining = remaining.checked_sub(size).ok_or("table limit")?;
    Ok(tables::Table {
        slots: vec![0; size],
        max: t.maximum.unwrap_or(u64::MAX).min(TABLE_LIMIT as u64) as usize,
        external: t.element_type == wasmparser::RefType::EXTERNREF,
    })
}

fn memory(t: wasmparser::MemoryType) -> memory::Decl {
    memory::Decl {
        min: t.initial,
        max: t.maximum,
        wide: t.memory64,
    }
}

pub(super) fn read(bytes: &[u8], optimize: bool, strict_v1: bool) -> Result<Module, String> {
    if bytes.len() > MODULE_LIMIT {
        return Err("module size limit".into());
    }
    let features = WasmFeatures::WASM1
        | WasmFeatures::SIGN_EXTENSION
        | WasmFeatures::SATURATING_FLOAT_TO_INT
        | WasmFeatures::BULK_MEMORY
        | WasmFeatures::REFERENCE_TYPES
        | WasmFeatures::TAIL_CALL
        | WasmFeatures::EXTENDED_CONST
        | WasmFeatures::MULTI_VALUE
        | WasmFeatures::MULTI_MEMORY
        | WasmFeatures::MEMORY64;
    let features = if strict_v1 {
        WasmFeatures::WASM1
    } else {
        features
    };
    let mut validator = Validator::new_with_features(features);
    let mut parser = Parser::new(0);
    parser.set_features(features);
    let mut allocations = wasmparser::FuncValidatorAllocations::default();
    let mut m = Program::default();
    let mut defined = 0;
    let mut remaining_tables = TABLE_LIMIT;
    let err = |e: wasmparser::BinaryReaderError| e.to_string();
    for p in parser.parse_all(bytes) {
        let p = p.map_err(err)?;
        // Check every section before consuming its indices. Function bodies
        // use the same decoded operator for validation and lowering.
        let validated = validator.payload(&p).map_err(err)?;
        match p {
            Payload::TypeSection(ts) => {
                for t in ts.into_iter_err_on_gc_types() {
                    let t = t.map_err(err)?;
                    m.signatures.push(Signature {
                        params: t
                            .params()
                            .iter()
                            .map(numeric)
                            .collect::<Result<Vec<_>, _>>()?,
                        result: t
                            .results()
                            .iter()
                            .map(numeric)
                            .collect::<Result<Vec<_>, _>>()?,
                    })
                }
            }
            Payload::ImportSection(is) => {
                for i in is.into_imports() {
                    let i = i.map_err(err)?;
                    let resource = match i.ty {
                        TypeRef::Func(sig) => {
                            m.imports.push((i.module.into(), i.name.into()));
                            m.add_function(sig)?;
                            continue;
                        }
                        TypeRef::Memory(mem) => {
                            let n = m.memories.len() as u32;
                            m.memories.push(memory(mem));
                            Required::Memory(n)
                        }
                        TypeRef::Global(g) => {
                            let n = m.globals.len() as u32;
                            m.globals.push(Init::Bits(0));
                            Required::Global(n, numeric(&g.content_type)?, g.mutable)
                        }
                        TypeRef::Table(t) => {
                            let n = m.tables.len() as u32;
                            m.tables.push(table(t, &mut remaining_tables)?);
                            Required::Table(n, t.maximum.map(|v| v as u32))
                        }
                        _ => return Err("unsupported import".into()),
                    };
                    m.resources.push((i.module.into(), i.name.into(), resource));
                }
            }
            Payload::FunctionSection(fs) => {
                for f in fs {
                    m.add_function(f.map_err(err)?)?
                }
            }
            Payload::TableSection(ts) => {
                for t in ts {
                    let t = t.map_err(err)?;
                    if !matches!(t.init, wasmparser::TableInit::RefNull) {
                        return Err("unsupported table initializer".into());
                    }
                    m.tables.push(table(t.ty, &mut remaining_tables)?);
                }
            }
            Payload::MemorySection(ms) => {
                for mem in ms {
                    m.memories.push(memory(mem.map_err(err)?));
                }
            }
            Payload::GlobalSection(gs) => {
                for g in gs {
                    m.globals.push(init(g.map_err(err)?.init_expr)?)
                }
            }
            Payload::ExportSection(es) => {
                for e in es {
                    let e = e.map_err(err)?;
                    if e.kind == ExternalKind::Func {
                        m.exports.insert(e.name.into(), e.index);
                    }
                }
            }
            Payload::ElementSection(es) => {
                for e in es {
                    let e = e.map_err(err)?;
                    let items = match e.items {
                        ElementItems::Functions(fs) => fs
                            .into_iter()
                            .map(|i| i.map(|x| u64::from(x) + 1).map_err(err))
                            .collect::<Result<Vec<_>, _>>()?,
                        ElementItems::Expressions(_, xs) => xs
                            .into_iter()
                            .map(|e| {
                                init(e.map_err(err)?)?
                                    .read(&[])
                                    .map_err(|_| "dynamic element reference".to_string())
                            })
                            .collect::<Result<Vec<_>, _>>()?,
                    };
                    // Keep element indices stable. An active range fault occurs
                    // during instantiation, before start, not during validation.
                    m.elements.push(match e.kind {
                        ElementKind::Passive => items,
                        ElementKind::Declared => vec![],
                        ElementKind::Active {
                            table_index,
                            offset_expr,
                        } => {
                            let id = table_index.unwrap_or(0);
                            let offset = init(offset_expr)?;
                            if m.resources.is_empty() {
                                let at = offset.read(&[]).map_err(|_| "invalid element offset")?
                                    as usize;
                                let tab = &mut m.tables[id as usize].slots;
                                if let Some(dst) =
                                    tab.get_mut(at..).and_then(|s| s.get_mut(..items.len()))
                                {
                                    dst.copy_from_slice(&items);
                                } else {
                                    m.element_oob = true;
                                }
                            } else {
                                m.table_initializers.push((id, offset, items));
                            }
                            vec![]
                        }
                    });
                }
            }
            Payload::DataSection(ds) => {
                for d in ds {
                    let d = d.map_err(err)?;
                    let offset = match d.kind {
                        DataKind::Active {
                            offset_expr,
                            memory_index,
                        } => Some((memory_index, init(offset_expr)?)),
                        DataKind::Passive => None,
                    };
                    m.data.push(DataSegment {
                        target: offset,
                        bytes: d.data.to_vec(),
                    });
                }
            }
            Payload::CodeSectionEntry(body) => {
                let index = m.imports.len() + defined;
                let wasmparser::ValidPayload::Func(func, _) = validated else {
                    return Err("expected function validator".into());
                };
                let mut check = func.into_validator(allocations);
                let f = lower(&mut m, index, body, optimize, &mut check)
                    .map_err(|e| format!("function {index}: {e}"))?;
                allocations = check.into_allocations();
                m.functions[index] = f;
                defined += 1;
            }
            Payload::StartSection { func, .. } => m.start = Some(func),
            Payload::DataCountSection { .. }
            | Payload::Version { .. }
            | Payload::CodeSectionStart { .. }
            | Payload::End(_)
            | Payload::CustomSection(_) => {}
            _ => return Err("unsupported module section".into()),
        }
    }
    if m.targets.iter().any(|t| t.pc == UNSET) {
        return Err("unresolved branch target".into());
    }
    if optimize {
        crate::optimize::run(&mut m);
    }
    m.verify()?;
    Ok(Module(m))
}

impl Program {
    fn add_function(&mut self, signature: u32) -> Result<(), String> {
        if self.functions.len() >= FUNC_LIMIT {
            return Err("function limit".into());
        }
        let params = self.signatures[signature as usize].params().len();
        self.functions.push(Function {
            signature,
            entry: UNSET,
            locals: params,
            registers: params
                .max(self.signatures[signature as usize].results().len())
                .max(1),
        });
        Ok(())
    }
}

// Branches target loop parameters or block results. Both occupy a
// contiguous range above the outer operand stack.
struct Block {
    height: usize,
    params: usize,
    result: usize,
    label: u32,
    alternate: Option<u32>,
    back_edge: bool,
    branched: bool,
}
struct Lower<'a> {
    m: &'a mut Program,
    f: Function,
    stack: Vec<Reg>,
    blocks: Vec<Block>,
    dead: bool,
    skip: usize,
    optimize: bool,
    barrier: usize,
    work: usize,
}

fn lower(
    m: &mut Program,
    index: usize,
    body: FunctionBody<'_>,
    optimize: bool,
    check: &mut wasmparser::FuncValidator<wasmparser::ValidatorResources>,
) -> Result<Function, String> {
    let mut f = m.functions[index];
    let result = m.signatures[f.signature as usize].results().len();
    f.entry = m.code.len() as u32;
    let mut reader = body.get_binary_reader();
    check.read_locals(&mut reader).map_err(|e| e.to_string())?;
    f.locals = check.len_locals() as usize;
    if f.locals >= Reg::MAX as usize {
        return Err("too many locals".into());
    }
    f.registers = f.locals.max(1);
    let barrier = m.code.len();
    let mut l = Lower {
        m,
        f,
        stack: vec![],
        blocks: vec![],
        dead: false,
        skip: 0,
        optimize,
        barrier,
        work: 0,
    };
    l.enter(false, 0, result, None);
    let mut ops = wasmparser::OperatorsReader::new(reader);
    while !ops.eof() {
        let at = ops.original_position();
        let w = ops.read().map_err(|e| e.to_string())?;
        check.op(at, &w).map_err(|e| e.to_string())?;
        l.op(w).map_err(|e| format!("at byte {at}: {e}"))?;
        if l.f.locals + l.stack.len() >= Reg::MAX as usize
            || l.f.registers > Reg::MAX as usize
            || l.m.code.len() > CODE_LIMIT
            || l.m.targets.len() > CODE_LIMIT
            || l.work > CODE_LIMIT * 2
        {
            return Err("translation limit".into());
        }
    }
    ops.finish().map_err(|e| e.to_string())?;
    Ok(l.f)
}

impl Lower<'_> {
    fn emit(&mut self, op: Op) {
        self.m.code.push(op)
    }
    fn slot(&self) -> Reg {
        (self.f.locals + self.stack.len()) as Reg
    }
    fn push(&mut self) -> Reg {
        let reg = self.slot();
        self.f.registers = self.f.registers.max(reg as usize + 1);
        self.stack.push(reg);
        reg
    }
    fn pop(&mut self) -> Reg {
        self.stack.pop().expect("validated operand")
    }
    fn label(&mut self, height: usize, count: usize) -> u32 {
        let label = self.m.targets.len() as u32;
        let first = self.f.locals + height;
        if count != 0 {
            self.f.registers = self.f.registers.max(first + count);
        }
        self.m.targets.push(Target {
            pc: UNSET,
            result: (count > 0).then_some(first as Reg),
            count: count as Reg,
        });
        label
    }
    fn bind(&mut self, i: u32) {
        self.barrier = self.m.code.len();
        self.m.targets[i as usize].pc = self.barrier as u32;
    }
    fn enter(&mut self, back_edge: bool, params: usize, result: usize, alternate: Option<u32>) {
        let height = self.stack.len() - params;
        let label = self.label(height, if back_edge { params } else { result });
        if back_edge {
            self.bind(label)
        }
        self.blocks.push(Block {
            height,
            params,
            result,
            label,
            alternate,
            back_edge,
            branched: false,
        });
    }
    fn values(&mut self, n: usize) -> Reg {
        match n {
            0 => 0,
            1 => *self.stack.last().unwrap(),
            _ => {
                let first = self.stack.len() - n;
                self.spill(first, None);
                self.stack[first]
            }
        }
    }
    fn emit_return(&mut self, n: usize) {
        let first = self.values(n);
        self.emit(if n <= 1 {
            Op::Return(first)
        } else {
            Op::ReturnMany(first, n as Reg)
        });
    }
    fn target(&mut self, depth: u32) -> u32 {
        let i = self.blocks.len() - 1 - depth as usize;
        let b = &mut self.blocks[i];
        b.branched = true;
        b.label
    }
    // A local can be read in place until a write or a control-flow join.
    fn spill(&mut self, start: usize, only: Option<Reg>) {
        self.work += self.stack.len() - start;
        for i in start..self.stack.len() {
            let reg = self.stack[i];
            if (reg as usize) < self.f.locals && only.is_none_or(|l| l == reg) {
                let dest = (self.f.locals + i) as Reg;
                self.emit(Op::Mov(dest, reg));
                self.stack[i] = dest;
                self.f.registers = self.f.registers.max(dest as usize + 1);
            }
        }
    }
    fn end(&mut self, is_else: bool) {
        let b = self.blocks.pop().unwrap();
        if is_else {
            if !self.dead {
                let value = self.values(b.result);
                self.emit(Op::Jump(b.label, value))
            }
            self.stack.truncate(b.height);
            self.bind(b.alternate.unwrap());
            for _ in 0..b.params {
                self.push();
            }
            self.blocks.push(Block {
                alternate: None,
                branched: b.branched || !self.dead,
                ..b
            });
            self.dead = false;
            return;
        }
        if !self.dead && b.result > 0 {
            self.spill(b.height, None);
        }
        self.stack.truncate(b.height);
        if let Some(a) = b.alternate {
            self.bind(a);
            self.dead = false;
        }
        if !b.back_edge {
            self.bind(b.label);
            if b.branched {
                self.dead = false;
            }
        }
        if !self.dead {
            for _ in 0..b.result {
                self.push();
            }
            if self.blocks.is_empty() {
                self.emit_return(b.result);
            }
        }
    }
    fn local_set(&mut self, l: Reg, tee: bool) {
        let value = self.pop();
        self.spill(0, Some(l));
        let mut moved = false;
        if self.optimize && self.m.code.len() > self.barrier && value == self.slot() {
            match self.m.code.last_mut().unwrap() {
                Op::Add(dst, ..)
                | Op::Plus(dst, ..)
                | Op::Minus(dst, ..)
                | Op::And(dst, ..)
                | Op::Plus64(dst, ..)
                | Op::Xor64(dst, ..)
                | Op::Or64(dst, ..)
                | Op::Rot64(dst, ..)
                | Op::Select(dst, ..)
                | Op::Absolute(_, dst, ..)
                | Op::Math(_, dst, ..)
                | Op::Imm(_, dst, ..)
                | Op::Const(dst, _)
                | Op::Read(_, dst, ..)
                | Op::Get(dst, _)
                    if *dst == value =>
                {
                    *dst = l;
                    moved = true;
                }
                _ => {}
            }
        }
        if !moved && value != l {
            self.emit(Op::Mov(l, value))
        }
        if tee {
            self.stack.push(l)
        }
    }
    fn call(&mut self, sig: u32, func: Option<u32>, table: u32, tail: bool) {
        let t = &self.m.signatures[sig as usize];
        let (n, out) = (t.params().len(), t.results().len());
        let selector = if func.is_none() { self.pop() } else { 0 };
        let base = self.stack.len() - n;
        self.spill(base, None);
        self.stack.truncate(base);
        let dest = self.slot();
        // Even a zero-argument import borrows an empty slice at this offset.
        // Lazy local aliases may leave slots above the highest physical register.
        self.f.registers = self.f.registers.max(dest as usize);
        self.emit(match (func, tail) {
            (Some(i), false) => Op::Call(i, dest),
            (None, false) => Op::Indirect(sig, dest, selector, table),
            (Some(i), true) => Op::Tail(i, dest),
            (None, true) => Op::TailIndirect(sig, dest, selector, table),
        });
        for _ in 0..out {
            self.push();
        }
        if tail {
            self.dead = true;
        }
    }
    // Fuse only a disposable expression result. A local can outlive the
    // branch and a join point can have predecessors other than the last op.
    fn previous(&self, reg: Reg) -> Option<Op> {
        if self.optimize && reg as usize >= self.f.locals && self.m.code.len() > self.barrier {
            self.m.code.last().copied()
        } else {
            None
        }
    }
    fn branch(&mut self, label: u32, value: Reg, c: Reg, yes: bool) {
        if self.m.targets[label as usize].result.is_none() {
            let fused = match self.previous(c) {
                Some(Op::Math(Math::I32Eqz | Math::I64Eqz, d, a, _)) if d == c => {
                    Some(Op::Branch(label, 0, a, !yes))
                }
                Some(Op::Math(k, d, a, b)) if d == c => Some(Op::Test(k, a, b, label, yes)),
                Some(Op::Imm(k, d, a, v)) if d == c => Some(Op::TestImm(k, a, v, label, yes)),
                _ => None,
            };
            if let Some(op) = fused {
                *self.m.code.last_mut().unwrap() = op;
                return;
            }
        }
        self.emit(Op::Branch(label, value, c, yes))
    }
    fn math(&mut self, k: Math, binary: bool) {
        // All 32-bit register writes clear the high bits.
        if self.optimize
            && matches!(
                k,
                Math::I64ExtendI32U
                    | Math::I32ReinterpretF32
                    | Math::F32ReinterpretI32
                    | Math::I64ReinterpretF64
                    | Math::F64ReinterpretI64
            )
        {
            return;
        }
        let b = if binary { self.pop() } else { 0 };
        let a = self.pop();
        let dst = self.push();
        if !self.optimize {
            self.emit(Op::Math(k, dst, a, b));
            return;
        }
        if binary
            && let Some(Op::Const(reg, n)) = self.previous(b)
            && reg == b
            && n <= u32::MAX as u64
        {
            let imm = n as u32;
            *self.m.code.last_mut().unwrap() = match k {
                Math::I32Add => Op::Add(dst, a, imm),
                Math::I32Sub => Op::Add(dst, a, imm.wrapping_neg()),
                Math::I32And => Op::And(dst, a, imm),
                Math::I64Rotl => Op::Rot64(dst, a, imm),
                _ => Op::Imm(k, dst, a, imm),
            };
            return;
        }
        self.emit(match k {
            Math::I32Add => Op::Plus(dst, a, b),
            Math::I32Sub => Op::Minus(dst, a, b),
            Math::I64Add => Op::Plus64(dst, a, b),
            Math::I64Xor => Op::Xor64(dst, a, b),
            Math::I64Or => Op::Or64(dst, a, b),
            _ => Op::Math(k, dst, a, b),
        })
    }
    fn op(&mut self, w: W<'_>) -> Result<(), String> {
        if self.dead {
            match w {
                W::Block { .. } | W::Loop { .. } | W::If { .. } => self.skip += 1,
                W::End if self.skip > 0 => self.skip -= 1,
                W::End => self.end(false),
                W::Else if self.skip == 0 => self.end(true),
                _ => {}
            }
            return Ok(());
        }
        match w {
            W::Nop => {}
            W::Unreachable => {
                self.emit(Op::Trap);
                self.dead = true
            }
            W::Block { blockty } | W::Loop { blockty } | W::If { blockty } => {
                let cond = matches!(w, W::If { .. }).then(|| self.pop());
                self.spill(0, None);
                let alternate = cond.map(|c| {
                    let a = self.label(0, 0);
                    self.branch(a, 0, c, false);
                    a
                });
                let (params, results) = match blockty {
                    BlockType::Empty => (0, 0),
                    BlockType::Type(_) => (0, 1),
                    BlockType::FuncType(i) => {
                        let t = &self.m.signatures[i as usize];
                        (t.params.len(), t.result.len())
                    }
                };
                self.enter(matches!(w, W::Loop { .. }), params, results, alternate);
            }
            W::Else => self.end(true),
            W::End => self.end(false),
            W::Br { relative_depth } | W::BrIf { relative_depth } => {
                let cond = matches!(w, W::BrIf { .. }).then(|| self.pop());
                let label = self.target(relative_depth);
                let value = self.values(self.m.targets[label as usize].count as usize);
                if let Some(c) = cond {
                    self.branch(label, value, c, true)
                } else {
                    self.emit(Op::Jump(label, value));
                    self.dead = true
                }
            }
            W::BrTable { targets } => {
                let reg = self.pop();
                let start = self.m.switches.len() as u32;
                for depth in targets.targets() {
                    let label = self.target(depth.map_err(|e| e.to_string())?);
                    self.m.switches.push(label);
                }
                let default = self.target(targets.default());
                self.m.switches.push(default);
                let val = self.values(self.m.targets[default as usize].count as usize);
                self.emit(Op::Switch(start, targets.len(), reg, val));
                self.dead = true;
            }
            W::Return => {
                self.emit_return(self.m.signatures[self.f.signature as usize].result.len());
                self.dead = true
            }
            W::Call { function_index: i } | W::ReturnCall { function_index: i } => self.call(
                self.m.functions[i as usize].signature,
                Some(i),
                0,
                matches!(w, W::ReturnCall { .. }),
            ),
            W::CallIndirect {
                type_index,
                table_index,
            }
            | W::ReturnCallIndirect {
                type_index,
                table_index,
            } => self.call(
                type_index,
                None,
                table_index,
                matches!(w, W::ReturnCallIndirect { .. }),
            ),
            W::Drop => {
                self.pop();
            }
            W::Select | W::TypedSelect { .. } => {
                let c = self.pop();
                let b = self.pop();
                let a = self.pop();
                let dst = self.push();
                // Only consume a transient zero test. Local writes, labels and
                // non-zero immediates must stay observable.
                let swap = match self.previous(c) {
                    Some(Op::Math(Math::I32Eqz | Math::I64Eqz, d, x, _)) if d == c => {
                        Some((x, true))
                    }
                    Some(Op::Imm(
                        k @ (Math::I32Eq | Math::I64Eq | Math::I32Ne | Math::I64Ne),
                        d,
                        x,
                        0,
                    )) if d == c => Some((x, matches!(k, Math::I32Eq | Math::I64Eq))),
                    _ => None,
                };
                if let Some((x, invert)) = swap {
                    *self.m.code.last_mut().unwrap() = if invert {
                        Op::Select(dst, b, a, x)
                    } else {
                        Op::Select(dst, a, b, x)
                    };
                } else {
                    self.emit(Op::Select(dst, a, b, c))
                }
            }
            W::LocalGet { local_index: i } => {
                if self.optimize {
                    self.stack.push(i as Reg)
                } else {
                    let dst = self.push();
                    self.emit(Op::Mov(dst, i as Reg))
                }
            }
            W::LocalSet { local_index: i } => self.local_set(i as Reg, false),
            W::LocalTee { local_index: i } => self.local_set(i as Reg, true),
            W::GlobalGet { global_index: i } => {
                let dst = self.push();
                self.emit(Op::Get(dst, i))
            }
            W::GlobalSet { global_index: i } => {
                let v = self.pop();
                self.emit(Op::Set(i, v))
            }
            W::I32Const { value } => self.constant(value as u32 as u64),
            W::I64Const { value } => self.constant(value as u64),
            W::F32Const { value } => self.constant(value.bits() as u64),
            W::F64Const { value } => self.constant(value.bits()),
            W::RefNull { .. } => self.constant(0),
            W::RefFunc { function_index } => self.constant(u64::from(function_index) + 1),
            W::RefIsNull => self.math(Math::I64Eqz, false),
            W::ElemDrop { elem_index } => self.emit(Op::ElemDrop(elem_index)),
            W::TableSize { table } => {
                let d = self.push();
                self.emit(Op::TableSize(table, d));
            }
            W::TableGet { table } => {
                let a = self.pop();
                let d = self.push();
                self.emit(Op::TableGet(table, d, a));
            }
            W::TableSet { table } => {
                let b = self.pop();
                let a = self.pop();
                self.emit(Op::TableSet(table, a, b));
            }
            W::TableGrow { table } => {
                let b = self.pop();
                let a = self.pop();
                let d = self.push();
                self.emit(Op::TableGrow(table, d, a, b));
            }
            W::TableInit { .. } | W::TableFill { .. } | W::TableCopy { .. } => {
                let n = self.pop();
                let b = self.pop();
                let a = self.pop();
                self.emit(match w {
                    W::TableInit { table, elem_index } => Op::TableInit(table, elem_index, a, b, n),
                    W::TableFill { table } => Op::TableFill(table, a, b, n),
                    W::TableCopy {
                        dst_table,
                        src_table,
                    } => Op::TableCopy(dst_table, src_table, a, b, n),
                    _ => unreachable!(),
                });
            }
            W::DataDrop { data_index } => self.emit(Op::DataDrop(data_index)),
            W::MemoryInit { data_index, mem } => {
                let n = self.pop();
                let src = self.pop();
                let dst = self.pop();
                if self.indexed(mem) {
                    self.access(memory::Access::Init(mem, data_index, dst, src, n));
                } else {
                    self.emit(Op::MemoryInit(dst, src, n, data_index));
                }
            }
            W::MemoryCopy { .. } | W::MemoryFill { .. } => {
                let n = self.pop();
                let s = self.pop();
                let d = self.pop();
                match w {
                    W::MemoryCopy { dst_mem, src_mem }
                        if self.indexed(dst_mem) || self.indexed(src_mem) =>
                    {
                        self.access(memory::Access::Copy(dst_mem, src_mem, d, s, n))
                    }
                    W::MemoryFill { mem } if self.indexed(mem) => {
                        self.access(memory::Access::Fill(mem, d, s, n))
                    }
                    W::MemoryCopy { .. } => self.emit(Op::Copy(d, s, n)),
                    _ => self.emit(Op::Fill(d, s, n)),
                }
            }
            W::MemoryGrow { mem } => {
                let n = self.pop();
                let d = self.push();
                if self.indexed(mem) {
                    self.access(memory::Access::Grow(mem, d, n));
                } else {
                    self.emit(Op::Grow(d, n));
                }
            }
            W::MemorySize { mem } => {
                let d = self.push();
                if self.indexed(mem) {
                    self.access(memory::Access::Size(mem, d));
                } else {
                    self.emit(Op::Size(d));
                }
            }
            W::I32Load { memarg: m } | W::F32Load { memarg: m } | W::I64Load32U { memarg: m } => {
                self.load(Load::Word, m)
            }
            W::I64Load { memarg: m } | W::F64Load { memarg: m } => self.load(Load::Double, m),
            W::I32Load8U { memarg: m } | W::I64Load8U { memarg: m } => self.load(Load::Byte, m),
            W::I32Load16U { memarg: m } | W::I64Load16U { memarg: m } => self.load(Load::Half, m),
            W::I32Load8S { memarg: m } => self.load(Load::ByteS, m),
            W::I32Load16S { memarg: m } => self.load(Load::HalfS, m),
            W::I64Load8S { memarg: m } => self.load(Load::LongByteS, m),
            W::I64Load16S { memarg: m } => self.load(Load::LongHalfS, m),
            W::I64Load32S { memarg: m } => self.load(Load::LongWordS, m),
            W::I32Store8 { memarg: m } | W::I64Store8 { memarg: m } => self.store(1, m),
            W::I32Store16 { memarg: m } | W::I64Store16 { memarg: m } => self.store(2, m),
            W::I32Store { memarg: m } | W::I64Store32 { memarg: m } | W::F32Store { memarg: m } => {
                self.store(4, m)
            }
            W::I64Store { memarg: m } | W::F64Store { memarg: m } => self.store(8, m),
            _ => {
                let Some((math, binary)) = Math::decode(&w) else {
                    return Err(format!("unsupported operator {w:?}"));
                };
                self.math(math, binary)
            }
        }
        Ok(())
    }
    fn indexed(&self, i: u32) -> bool {
        i != 0 || self.m.memories[0].wide
    }
    fn access(&mut self, op: memory::Access) {
        let i = self.m.indexed.len() as u32;
        self.m.indexed.push(op);
        self.emit(Op::IndexedMemory(i))
    }
    fn load(&mut self, k: Load, m: wasmparser::MemArg) {
        let r = self.pop();
        let d = self.push();
        if self.indexed(m.memory) {
            self.access(memory::Access::Read(m.memory, k, d, r, m.offset));
            return;
        }
        if let Some(Op::Const(dst, n)) = self.previous(r)
            && dst == r
            && n + m.offset <= u32::MAX as u64
        {
            *self.m.code.last_mut().unwrap() = Op::Absolute(k, d, (n + m.offset) as u32);
        } else {
            self.emit(Op::Read(k, d, r, m.offset as u32))
        }
    }
    fn store(&mut self, n: u8, m: wasmparser::MemArg) {
        let v = self.pop();
        let r = self.pop();
        if self.indexed(m.memory) {
            self.access(memory::Access::Write(m.memory, n, r, v, m.offset));
        } else {
            self.emit(Op::Write(n, r, v, m.offset as u32))
        }
    }
    fn constant(&mut self, value: u64) {
        let dst = self.push();
        self.emit(Op::Const(dst, value))
    }
}
