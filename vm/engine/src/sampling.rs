//! Approximate VM attribution for the lab. The runner publishes just one
//! relaxed atomic word. Lookups and aggregation run on the observer thread.
use crate::{Op, Program};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering::Relaxed},
};

#[derive(Clone)]
pub struct Sampler<'a> {
    program: &'a Program,
    cursor: Arc<AtomicUsize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    Dispatch,
    DirectCall,
    IndirectCall,
    Return,
    Other,
}

impl<'a> Sampler<'a> {
    pub(super) fn new(program: &'a Program) -> Self {
        Self {
            program,
            cursor: Arc::default(),
        }
    }

    pub(super) fn enter(&self) -> Position {
        Position(self.cursor.clone())
    }

    /// Original Wasm function index and current interpreter phase. Linked
    /// groups count towards their starting instruction. Synchronous host
    /// calls and optimized callees that run inline count towards the caller.
    pub fn sample(&self) -> Option<(u32, Phase)> {
        let word = self.cursor.load(Relaxed).checked_sub(1)?;
        let pc = word >> 1;
        let p = self.program;
        let index = p.imports.len()
            + p.functions[p.imports.len()..].partition_point(|f| f.entry as usize <= pc)
            - 1;
        let phase = if word & 1 == 0 {
            Phase::Dispatch
        } else {
            match p.code[pc] {
                Op::Call(..) | Op::Tail(..) => Phase::DirectCall,
                Op::Indirect(..) | Op::TailIndirect(..) => Phase::IndirectCall,
                Op::Return(..) | Op::ReturnMany(..) => Phase::Return,
                _ => Phase::Other,
            }
        };
        Some((index as u32, phase))
    }
}

pub(super) struct Position(Arc<AtomicUsize>);

impl Position {
    #[inline(always)]
    pub fn dispatch(&self, pc: usize) {
        self.0.store(2 * pc + 1, Relaxed);
    }

    #[inline(always)]
    pub fn single(&self, pc: usize) {
        self.0.store(2 * pc + 2, Relaxed);
    }
}

impl Drop for Position {
    fn drop(&mut self) {
        self.0.store(0, Relaxed);
    }
}

#[cfg(all(test, feature = "compiler"))]
mod tests {
    use super::*;
    use crate::{Limits, Module, Trap};

    #[test]
    fn samples_keep_import_offsets_and_clear_on_success_or_trap() {
        let wasm = wat::parse_str(
            r#"(module
            (import "test" "f" (func))
            (func $g nop)
            (func (export "ok") call $g)
            (func (export "bad") unreachable))"#,
        )
        .unwrap();
        let module = Module::compile(&wasm).unwrap();
        let host = crate::Host::new("test", "f", &[], None, |_, _| Ok(0));
        let mut vm = module.link(Limits::default(), vec![host]).unwrap();
        let probe = vm.sampler.clone();
        assert_eq!(probe.sample(), None);
        {
            let position = vm.sampler.enter();
            let pc = module.0.functions[2].entry as usize;
            position.dispatch(pc);
            assert_eq!(probe.sample(), Some((2, Phase::Dispatch)));
            position.single(pc);
            assert_eq!(probe.sample(), Some((2, Phase::DirectCall)));
            position.single(module.0.functions[1].entry as usize);
            assert_eq!(probe.sample(), Some((1, Phase::Return)));
        }
        assert_eq!(probe.sample(), None);
        assert_eq!(vm.call("ok", &[]), Ok(None));
        assert_eq!(probe.sample(), None);
        assert_eq!(vm.call("bad", &[]), Err(Trap::Unreachable));
        assert_eq!(probe.sample(), None);
    }
}
