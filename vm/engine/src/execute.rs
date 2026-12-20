use super::*;

type Callback = dyn FnMut(&[u64], &mut [u8]) -> Result<u64, Trap>;

type MultiCallback = dyn FnMut(&[u64], &mut [u8], &mut [u64]) -> Result<(), Trap>;
enum Binding {
    Scalar(Box<Callback>),
    Multi(Box<MultiCallback>, Vec<u64>),
}
/// Imports are linked explicitly by module, name and signature.
/// A trusted callback can borrow linear memory only until it returns.
pub struct Host {
    module: String,
    name: String,
    params: Vec<ValType>,
    result: Vec<ValType>,
    callback: Binding,
}

impl Host {
    pub fn new(
        module: &str,
        name: &str,
        params: &[ValType],
        result: Option<ValType>,
        callback: impl FnMut(&[u64], &mut [u8]) -> Result<u64, Trap> + 'static,
    ) -> Self {
        Self {
            module: module.into(),
            name: name.into(),
            params: params.to_vec(),
            result: result.into_iter().collect(),
            callback: Binding::Scalar(Box::new(callback)),
        }
    }

    /// The callback receives the arguments, memory zero and a scratch
    /// result window in declaration order. No per-call heap allocation.
    pub fn new_multi(
        module: &str,
        name: &str,
        params: &[ValType],
        results: &[ValType],
        callback: impl FnMut(&[u64], &mut [u8], &mut [u64]) -> Result<(), Trap> + 'static,
    ) -> Self {
        Self {
            module: module.into(),
            name: name.into(),
            params: params.to_vec(),
            result: results.to_vec(),
            callback: Binding::Multi(Box::new(callback), vec![0; results.len()]),
        }
    }
}

#[derive(Clone, Copy)]
struct Frame {
    pc: usize,
    base: usize,
}

pub struct Instance<'a> {
    module: &'a Program,
    linked: &'a dispatch::Linked,
    scratch: Vec<batch::Lane>,
    hosts: Vec<Host>,
    memories: memory::Memories,
    // Per-instance views into immutable module data. Dropping a segment
    // only clears this instance's view, including across memory growth.
    segments: Vec<&'a [u8]>,
    globals: Vec<u64>,
    tables: tables::Tables<'a>,
    registers: Vec<u64>,
    frames: Vec<Frame>,
    #[cfg(feature = "hybrid")]
    native_blocks: u64,
    #[cfg(feature = "sampling")]
    pub(super) sampler: sampling::Sampler<'a>,
    limits: Limits,
}

impl Module {
    /// Resolve each function import by module and field, in guest declaration
    /// order. A rebuild can reorder imports without changing the host registry.
    /// Resolve only known functions with host-defined signatures. Missing or
    /// mismatched functions reject the whole instance before start can run.
    pub fn link_with(
        &self,
        limits: Limits,
        mut resolve: impl FnMut(&str, &str) -> Option<Host>,
    ) -> Result<Instance<'_>, Trap> {
        let bindings = self
            .0
            .imports
            .iter()
            .map(|(module, name)| resolve(module, name).ok_or(Trap::Import))
            .collect::<Result<Vec<_>, _>>()?;
        self.link(limits, bindings)
    }

    /// Validate every binding and initialize memory before calling start.
    /// A failed start returns no instance. Host effects cannot be rolled back.
    pub fn link(&self, limits: Limits, hosts: Vec<Host>) -> Result<Instance<'_>, Trap> {
        self.link_resources(limits, hosts, |_, _| None)
    }

    /// Link functions in declaration order and take ownership of the supplied
    /// memory, global and table bindings for this instance.
    pub fn link_resources(
        &self,
        limits: Limits,
        hosts: Vec<Host>,
        resolve: impl FnMut(&str, &str) -> Option<Resource>,
    ) -> Result<Instance<'_>, Trap> {
        if hosts.len() != self.0.imports.len() {
            return Err(Trap::Import);
        }
        for (i, (h, (module, name))) in hosts.iter().zip(&self.0.imports).enumerate() {
            let t = &self.0.signatures[self.0.functions[i].signature as usize];
            if &h.module != module
                || &h.name != name
                || h.params != t.params()
                || h.result.as_slice() != t.results()
            {
                return Err(Trap::Import);
            }
        }
        let bindings = resources::Bindings::resolve(&self.0, resolve)?;
        let globals = bindings.globals;
        let tables = tables::Tables::new(&self.0, bindings.tables, &globals)?;
        let mut memories = memory::Memories::new(&self.0, limits.pages, bindings.memories)?;
        let mut segments = Vec::with_capacity(self.0.data.len());
        for data in &self.0.data {
            if let Some((i, offset)) = &data.target {
                let start = usize::try_from(offset.read(&globals)?).map_err(|_| Trap::Bounds)?;
                memories.bytes[*i as usize]
                    .get_mut(start..)
                    .and_then(|s| s.get_mut(..data.bytes.len()))
                    .ok_or(Trap::Bounds)?
                    .copy_from_slice(&data.bytes);
                segments.push(&[][..]);
            } else {
                segments.push(data.bytes.as_slice());
            }
        }
        let mut instance = Instance {
            tables,
            segments,
            module: &self.0,
            linked: self.0.linked.get_or_init(|| dispatch::link(&self.0)),
            hosts,
            limits,
            memories,
            globals,
            registers: vec![],
            frames: vec![],
            #[cfg(feature = "hybrid")]
            native_blocks: 0,
            #[cfg(feature = "sampling")]
            sampler: sampling::Sampler::new(&self.0),
            scratch: vec![],
        };
        if let Some(i) = self.0.start {
            instance.invoke_index(i, &[])?;
        }
        Ok(instance)
    }
}

fn charge(fuel: &mut u64, cost: u64) -> Result<(), Trap> {
    *fuel = fuel.checked_sub(cost).ok_or(Trap::Fuel)?;
    Ok(())
}

impl Instance<'_> {
    /// Number of precompiled arithmetic blocks actually entered by this instance.
    #[cfg(feature = "hybrid")]
    pub fn native_blocks(&self) -> u64 {
        self.native_blocks
    }

    pub(super) fn program(&self) -> &Program {
        self.module
    }
    #[inline]
    pub(super) fn invoke_scalar(&mut self, f: Function, i: u32, bits: u64) -> Result<u64, Trap> {
        self.frames.clear();
        let mut fuel = self.limits.fuel;
        // After copy propagation an adapter with many declared locals
        // may return its parameter (or a zero local) immediately. Preserve
        // the logical frame and fuel checks without materializing the frame.
        if let Some(Op::Return(r)) = self.module.code.get(f.entry as usize) {
            self.check_frame(0, 0, f.layout(1), &mut fuel)?;
            charge(&mut fuel, 1)?;
            return Ok(if *r == 0 { bits } else { 0 });
        }
        self.enter(0, f, &mut fuel)?;
        self.registers[0] = bits;
        if i < self.hosts.len() as u32 {
            self.host(i, 0)
        } else {
            self.run(f.entry, fuel)
        }
    }
    pub fn memory_at(&self, index: usize) -> Option<&[u8]> {
        self.module.memories.get(index)?;
        Some(&self.memories.bytes[index])
    }
    pub fn memory_at_mut(&mut self, index: usize) -> Option<&mut [u8]> {
        self.module.memories.get(index)?;
        Some(&mut self.memories.bytes[index])
    }
    pub fn memory(&self) -> &[u8] {
        &self.memories.bytes[0]
    }
    pub fn memory_mut(&mut self) -> &mut [u8] {
        &mut self.memories.bytes[0]
    }
    pub fn call(&mut self, name: &str, args: &[Value]) -> Result<Option<Value>, Trap> {
        let i = *self.module.exports.get(name).ok_or(Trap::UnknownExport)?;
        if self.module.signatures[self.module.functions[i as usize].signature as usize]
            .results()
            .len()
            > 1
        {
            return Err(Trap::Signature);
        }
        self.invoke_index(i, args)
    }

    /// Use this entry point for exports with zero, one or several results.
    pub fn call_multi(&mut self, name: &str, args: &[Value]) -> Result<Vec<Value>, Trap> {
        let i = *self.module.exports.get(name).ok_or(Trap::UnknownExport)?;
        let types =
            self.module.signatures[self.module.functions[i as usize].signature as usize].results();
        let first = self.invoke_index(i, args)?;
        Ok(first
            .into_iter()
            .chain(
                types
                    .iter()
                    .enumerate()
                    .skip(1)
                    .map(|(i, ty)| Value::typed(self.registers[i], *ty)),
            )
            .collect())
    }

    fn invoke_index(&mut self, i: u32, args: &[Value]) -> Result<Option<Value>, Trap> {
        let f = self.module.functions[i as usize];
        let sig = &self.module.signatures[f.signature as usize];
        if args.len() != sig.params().len() {
            return Err(Trap::Signature);
        }
        self.frames.clear();
        let mut fuel = self.limits.fuel;
        self.enter(0, f, &mut fuel)?;
        for ((slot, arg), ty) in self.registers.iter_mut().zip(args).zip(sig.params()) {
            *slot = arg.raw(*ty)?;
            if *ty == ValType::FuncRef && *slot > self.module.functions.len() as u64 {
                return Err(Trap::Signature);
            }
        }
        let bits = if i < self.hosts.len() as u32 {
            self.host(i, 0)?
        } else {
            self.run(f.entry, fuel)?
        };
        Ok(sig.results().first().map(|ty| Value::typed(bits, *ty)))
    }

    // Includes the entry charge even for frames elided by a guard.
    #[inline(always)]
    fn check_frame(
        &self,
        base: usize,
        depth: usize,
        f: FrameLayout,
        fuel: &mut u64,
    ) -> Result<usize, Trap> {
        let end = base.checked_add(f.registers).ok_or(Trap::Stack)?;
        if end > self.limits.registers || depth >= self.limits.frames {
            return Err(Trap::Stack);
        }
        charge(fuel, 1 + ((f.locals - f.params) / 8) as u64)?;
        Ok(end)
    }

    #[inline(always)]
    fn enter(&mut self, base: usize, f: Function, fuel: &mut u64) -> Result<(), Trap> {
        let n = self.module.signatures[f.signature as usize].params().len();
        self.enter_frame(base, f.layout(n), fuel)
    }

    #[inline(always)]
    fn enter_frame(&mut self, base: usize, f: FrameLayout, fuel: &mut u64) -> Result<(), Trap> {
        let end = self.check_frame(base, self.frames.len(), f, fuel)?;
        // Up to WINDOW - 1 physical padding slots are inaccessible to the
        // guest. Logical register/stack limits are enforced above.
        let end = end.max(base.checked_add(dispatch::WINDOW).ok_or(Trap::Stack)?);
        if self.registers.len() < end {
            self.registers.resize(end, 0)
        }
        // Most guest helpers have only a handful of locals. Avoid calling
        // memset for empty and very short slices on every nested call.
        match &mut self.registers[base + f.params..base + f.locals] {
            [] => {}
            [a] => *a = 0,
            [a, b] => {
                *a = 0;
                *b = 0;
            }
            [a, b, c] => {
                *a = 0;
                *b = 0;
                *c = 0;
            }
            locals => locals.fill(0),
        }
        Ok(())
    }

    fn host(&mut self, i: u32, base: usize) -> Result<u64, Trap> {
        let h = &mut self.hosts[i as usize];
        let args = &self.registers[base..base + h.params.len()];
        let memory = &mut self.memories.bytes[0];
        let normalize = |ty: ValType, value: u64| match ty {
            ValType::I32 | ValType::F32 => Ok(value as u32 as u64),
            ValType::FuncRef if value > self.module.functions.len() as u64 => Err(Trap::Host),
            _ => Ok(value),
        };
        match &mut h.callback {
            Binding::Scalar(callback) => {
                let value = callback(args, memory)?;
                h.result.first().map_or(Ok(0), |ty| normalize(*ty, value))
            }
            Binding::Multi(callback, results) => {
                results.fill(0);
                callback(args, memory, results)?;
                for (v, ty) in results.iter_mut().zip(&h.result) {
                    *v = normalize(*ty, *v)?;
                }
                self.registers[base..base + results.len()].copy_from_slice(results);
                Ok(results.first().copied().unwrap_or(0))
            }
        }
    }

    fn run(&mut self, entry: u32, mut fuel: u64) -> Result<u64, Trap> {
        let m = self.module;
        let mut memo = None::<recursion::Memo>;
        let mut pc = entry as usize;
        let mut base = 0;
        #[cfg(feature = "sampling")]
        let position = self.sampler.enter();
        loop {
            #[cfg(feature = "sampling")]
            position.dispatch(pc);
            if dispatch::execute(
                &self.linked.steps,
                &mut self.registers[base..],
                &mut dispatch::Data {
                    #[cfg(feature = "hybrid")]
                    native_blocks: &mut self.native_blocks,
                    program: m,
                    memory: &mut self.memories.bytes[0],
                    globals: &mut self.globals,
                },
                &mut pc,
                &mut fuel,
            ) {
                continue;
            }
            #[cfg(feature = "sampling")]
            position.single(pc);
            charge(&mut fuel, 1)?;
            let op = m.code[pc];
            pc += 1;
            match op {
                Op::Tail(_, offset) | Op::TailIndirect(_, offset, ..) => {
                    let index = match op {
                        Op::Tail(i, _) => i,
                        Op::TailIndirect(sig, _, selector, t) => self.tables.resolve(
                            m,
                            t,
                            self.registers[base + selector as usize],
                            sig,
                        )?,
                        _ => unreachable!(),
                    };
                    let f = m.functions[index as usize];
                    let n = m.signatures[f.signature as usize].params.len();
                    // Reuse the current frame, preserving the caller's return
                    // address. Parameters and destinations can overlap.
                    let src = base + offset as usize;
                    self.registers.copy_within(src..src + n, base);
                    self.enter(base, f, &mut fuel)?;
                    if index >= self.hosts.len() as u32 {
                        pc = f.entry as usize;
                        continue;
                    }
                    let value = self.host(index, base)?;
                    let Some(parent) = self.frames.pop() else {
                        return Ok(value);
                    };
                    if let Some(memo) = &mut memo {
                        memo.finish(self.frames.len(), fuel, value);
                    }
                    self.registers[base] = value;
                    pc = parent.pc;
                    base = parent.base;
                }
                Op::Call(_, offset) | Op::Indirect(_, offset, ..) => {
                    if let Op::Call(..) = op
                        && let Some((entry, layout)) = self.linked.direct(pc - 1)
                    {
                        self.frames.push(Frame { pc, base });
                        base += offset as usize;
                        self.enter_frame(base, layout, &mut fuel)?;
                        pc = entry;
                        continue;
                    }
                    let index = match op {
                        Op::Call(index, _) => index,
                        Op::Indirect(sig, _, selector, table) => self.tables.resolve(
                            m,
                            table,
                            self.registers[base + selector as usize],
                            sig,
                        )?,
                        _ => unreachable!(),
                    };
                    let f = m.functions[index as usize];
                    let next = base + offset as usize;
                    if index < self.hosts.len() as u32 {
                        let value = self.host(index, next)?;
                        if !m.signatures[f.signature as usize].results().is_empty() {
                            self.registers[next] = value
                        }
                    } else {
                        let mut entry = f.entry;
                        match self.linked.entries[index as usize] {
                            recursion::Entry::General => {}
                            recursion::Entry::Compare(cmp) => {
                                // Commit both entry and body charges only on success.
                                let mut remaining = fuel;
                                self.check_frame(
                                    next,
                                    self.frames.len() + 1,
                                    f.layout(3),
                                    &mut remaining,
                                )?;
                                if let Some(value) = cmp.run(
                                    &self.registers[next..],
                                    &self.memories.bytes[0],
                                    &mut remaining,
                                ) {
                                    fuel = remaining;
                                    self.registers[next] = value;
                                    continue;
                                }
                            }
                            recursion::Entry::Tree(tree) => {
                                if let Some(result) = tree.run(
                                    &self.registers[next..],
                                    self.limits.registers.saturating_sub(next),
                                    self.limits.frames - self.frames.len() - 1,
                                    &mut fuel,
                                ) {
                                    self.registers[next] = result;
                                    continue;
                                }
                            }
                            recursion::Entry::Fold(fold) => {
                                if let Some(result) = fold.run(
                                    self.registers[next],
                                    self.limits.registers.saturating_sub(next),
                                    self.limits.frames - self.frames.len() - 1,
                                    &mut fuel,
                                ) {
                                    self.registers[next] = result;
                                    continue;
                                }
                            }
                            recursion::Entry::Guard {
                                src,
                                ret,
                                kind,
                                imm,
                                yes,
                                params,
                                body,
                                memoize,
                            } => {
                                let x = self.registers[next + src as usize];
                                let taken = match kind {
                                    Math::I64Ne => x != 0,
                                    Math::I32GeS => (x as i32) >= imm as i32,
                                    Math::I32LtS => (x as i32) < imm as i32,
                                    Math::I32GeU => x as u32 >= imm,
                                    Math::I32LtU => (x as u32) < imm,
                                    Math::I32Eq => x as u32 == imm,
                                    Math::I32Ne => x as u32 != imm,
                                    _ => unreachable!(),
                                };
                                if taken != yes {
                                    self.check_frame(
                                        next,
                                        self.frames.len() + 1,
                                        f.layout(params as usize),
                                        &mut fuel,
                                    )?;
                                    charge(&mut fuel, 2)?;
                                    self.registers[next] = self.registers[next + ret as usize];
                                    continue;
                                }
                                if memoize
                                    && let Some(value) = memo
                                        .get_or_insert_with(|| recursion::Memo::new(index))
                                        .enter(
                                            index,
                                            self.registers[next],
                                            next,
                                            self.frames.len(),
                                            &mut fuel,
                                        )
                                {
                                    self.registers[next] = value;
                                    continue;
                                }
                                entry = body;
                            }
                        }
                        // Parameters already occupy the bottom of the callee's register window.
                        self.frames.push(Frame { pc, base });
                        self.enter(next, f, &mut fuel)?;
                        if entry != f.entry {
                            charge(&mut fuel, 1)?;
                        }
                        base = next;
                        pc = entry as usize;
                    }
                }
                Op::Return(r) | Op::ReturnMany(r, _) => {
                    let value = self.registers[base + r as usize];
                    if let Op::ReturnMany(_, n) = op {
                        let start = base + r as usize;
                        charge(&mut fuel, u64::from(n) / 8)?;
                        self.registers.copy_within(start..start + n as usize, base);
                    }
                    let Some(parent) = self.frames.pop() else {
                        return Ok(value);
                    };
                    if let Some(memo) = &mut memo {
                        memo.finish(self.frames.len(), fuel, value);
                    }
                    self.registers[base] = value;
                    pc = parent.pc;
                    base = parent.base;
                }
                _ => {
                    if let Some(plan) = self.linked.batch(pc - 1) {
                        let available = if self.frames.len() + 1 < self.limits.frames {
                            (self.limits.registers - base).min(self.registers.len() - base)
                        } else {
                            0
                        };
                        fuel += 1;
                        if let Some(next) = plan.run(
                            &mut self.registers[base..],
                            &mut self.scratch,
                            &mut fuel,
                            &mut self.memories.bytes[0],
                            available,
                        ) {
                            pc = next;
                            continue;
                        }
                        fuel -= 1;
                    } else if let Some(roll) = self.linked.rolling(pc - 1) {
                        // The first instruction of the scalar tail is
                        // already charged, including after a successful fold.
                        if let Some(next) = roll.run(
                            &mut self.registers[base..],
                            &mut fuel,
                            &mut self.memories.bytes[0],
                        ) {
                            pc = next;
                            continue;
                        }
                    }
                    self.step(op, base, &mut pc, &mut fuel)?
                }
            }
        }
    }

    #[inline(never)]
    fn step(&mut self, op: Op, base: usize, pc: &mut usize, fuel: &mut u64) -> Result<(), Trap> {
        let m = self.module;
        macro_rules! reg {
            ($r:expr) => {
                self.registers[base + $r as usize]
            };
        }
        macro_rules! jump {
            ($label:expr,$v:expr) => {{
                let target = m.targets[$label as usize];
                if let Some(dst) = target.result {
                    if target.count == 1 {
                        reg!(dst) = reg!($v);
                    } else {
                        let src = base + $v as usize;
                        charge(fuel, u64::from(target.count) / 8)?;
                        self.registers
                            .copy_within(src..src + target.count as usize, base + dst as usize);
                    }
                }
                *pc = target.pc as usize;
            }};
        }
        match op {
            Op::Trap => return Err(Trap::Unreachable),
            Op::Const(d, x) => reg!(d) = x,
            Op::Mov(d, r) => reg!(d) = reg!(r),
            Op::Select(d, a, b, c) => reg!(d) = reg!(if reg!(c) != 0 { a } else { b }),
            Op::Plus(d, a, b) => reg!(d) = (reg!(a) as u32).wrapping_add(reg!(b) as u32) as u64,
            Op::Add(d, a, n) => reg!(d) = (reg!(a) as u32).wrapping_add(n) as u64,
            Op::Minus(d, a, b) => reg!(d) = (reg!(a) as u32).wrapping_sub(reg!(b) as u32) as u64,
            Op::And(d, a, n) => reg!(d) = reg!(a) & n as u64,
            Op::Plus64(d, a, b) => reg!(d) = reg!(a).wrapping_add(reg!(b)),
            Op::Or64(d, a, b) => reg!(d) = reg!(a) | reg!(b),
            Op::Xor64(d, a, b) => reg!(d) = reg!(a) ^ reg!(b),
            Op::Rot64(d, a, n) => reg!(d) = reg!(a).rotate_left(n),
            Op::Absolute(k, d, at) => reg!(d) = read(&self.memories.bytes[0], at as usize, k)?,
            Op::Test(k, a, b, label, yes) => {
                if (k.eval(reg!(a), reg!(b))? != 0) == yes {
                    *pc = m.targets[label as usize].pc as usize
                }
            }
            Op::TestImm(k, a, n, label, yes) => {
                if (k.eval(reg!(a), n as u64)? != 0) == yes {
                    *pc = m.targets[label as usize].pc as usize
                }
            }
            Op::Math(k, d, a, b) => reg!(d) = k.eval(reg!(a), reg!(b))?,
            Op::Imm(k, d, a, n) => reg!(d) = k.eval(reg!(a), n as u64)?,
            Op::Get(d, i) => reg!(d) = self.globals[i as usize],
            Op::Set(i, v) => self.globals[i as usize] = reg!(v),
            Op::Read(k, d, r, off) => {
                let at = address(reg!(r), off)?;
                reg!(d) = read(&self.memories.bytes[0], at, k)?;
            }
            Op::Write(size, r, v, off) => {
                let at = address(reg!(r), off)?;
                let n = size as usize;
                let buf = self.memories.bytes[0]
                    .get_mut(at..)
                    .and_then(|b| b.get_mut(..n))
                    .ok_or(Trap::Bounds)?;
                buf.copy_from_slice(&reg!(v).to_le_bytes()[..n]);
            }
            Op::Size(d) => reg!(d) = (self.memories.bytes[0].len() / PAGE) as u64,
            Op::Grow(d, r) => reg!(d) = self.memories.grow(0, reg!(r), false, fuel)?,
            Op::IndexedMemory(i) => self.memories.execute(
                m,
                m.indexed[i as usize],
                &self.segments,
                &mut self.registers[base..],
                fuel,
            )?,
            Op::DataDrop(i) => self.segments[i as usize] = &[],
            Op::MemoryInit(dst, src, len, i) => {
                let (d, s, n) = (reg!(dst) as usize, reg!(src) as usize, reg!(len) as usize);
                let data = self.segments[i as usize]
                    .get(s..)
                    .and_then(|b| b.get(..n))
                    .ok_or(Trap::Bounds)?;
                let out = self.memories.bytes[0]
                    .get_mut(d..)
                    .and_then(|b| b.get_mut(..n))
                    .ok_or(Trap::Bounds)?;
                charge(fuel, (n / 64) as u64)?;
                out.copy_from_slice(data);
            }
            Op::Fill(dst, src, len) | Op::Copy(dst, src, len) => {
                let n = reg!(len) as usize;
                let d = reg!(dst) as usize;
                let s = reg!(src) as usize;
                let end = d
                    .checked_add(n)
                    .filter(|v| *v <= self.memories.bytes[0].len())
                    .ok_or(Trap::Bounds)?;
                charge(fuel, (n / 64) as u64)?;
                if matches!(op, Op::Fill(..)) {
                    self.memories.bytes[0][d..end].fill(s as u8)
                } else {
                    let last = s
                        .checked_add(n)
                        .filter(|v| *v <= self.memories.bytes[0].len())
                        .ok_or(Trap::Bounds)?;
                    self.memories.bytes[0].copy_within(s..last, d);
                }
            }
            Op::Jump(label, val) => jump!(label, val),
            Op::Branch(label, val, cond, yes) => {
                if (reg!(cond) != 0) == yes {
                    jump!(label, val)
                }
            }
            Op::Switch(start, count, index, val) => jump!(
                m.switches[(start + (reg!(index) as u32).min(count)) as usize],
                val
            ),
            Op::TableSize(..)
            | Op::TableGrow(..)
            | Op::TableGet(..)
            | Op::TableSet(..)
            | Op::TableCopy(..)
            | Op::TableInit(..)
            | Op::TableFill(..)
            | Op::ElemDrop(..) => self
                .tables
                .execute(m, op, &mut self.registers[base..], fuel)?,
            Op::Call(..)
            | Op::Indirect(..)
            | Op::Tail(..)
            | Op::TailIndirect(..)
            | Op::ReturnMany(..)
            | Op::Return(..) => unreachable!(),
        }
        Ok(())
    }
}

#[inline]
fn address(reg: u64, offset: u32) -> Result<usize, Trap> {
    (reg as u32)
        .checked_add(offset)
        .map(|v| v as usize)
        .ok_or(Trap::Bounds)
}

#[inline]
pub(super) fn read(memory: &[u8], at: usize, kind: Load) -> Result<u64, Trap> {
    let s = memory.get(at..).ok_or(Trap::Bounds)?;
    macro_rules! bits {
        ($ty:ty) => {
            <$ty>::from_le_bytes(*s.first_chunk().ok_or(Trap::Bounds)?)
        };
    }
    Ok(match kind {
        Load::Double => bits!(u64),
        Load::Word => bits!(u32) as u64,
        Load::Byte => bits!(u8) as u64,
        Load::Half => bits!(u16) as u64,
        Load::ByteS => bits!(i8) as u32 as u64,
        Load::HalfS => bits!(i16) as u32 as u64,
        Load::LongByteS => bits!(i8) as u64,
        Load::LongHalfS => bits!(i16) as u64,
        Load::LongWordS => bits!(i32) as u64,
    })
}
