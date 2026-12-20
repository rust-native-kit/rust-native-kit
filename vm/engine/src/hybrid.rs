//! Opt-in experiment. Only a trusted build can supply native code. A new
//! image supplies data, never a function pointer or Rust source.
//!
//! Compile straight-line integer functions in pieces split at direct calls.
//! The shared VM executes every call and return, so both directions use the
//! current module's function directory and the same logical stack.
use crate::{BYTECODE_VERSION, Module, Op, Program, Signature, ValType};
use std::collections::BTreeMap;

const REGISTERS: usize = 64;
// Fit even the debug dispatch budget. Smaller fuel limits fall back to the VM.
const MAX_BLOCK: usize = 32;
type Run = fn(&mut [u64; REGISTERS]);

/// One entry generated offline by `Module::native_source`. The key describes
/// the *whole* function, including all call sites, not just a prefix of it.
pub struct Compiled {
    pub key: &'static [u8],
    pub blocks: &'static [Run],
}

#[derive(Debug)]
pub(super) struct Block {
    pub pc: usize,
    pub run: Run,
    pub len: usize,
}

#[derive(Default, Debug)]
pub(super) struct Plan {
    pub blocks: Vec<Block>,
    functions: usize,
}

fn integer(sig: &Signature) -> bool {
    sig.params.len() <= 16
        && sig.result.len() == 1
        && sig
            .params
            .iter()
            .chain(&sig.result)
            .all(|t| matches!(t, ValType::I32 | ValType::I64))
}

struct Candidate {
    key: Vec<u8>,
    blocks: Vec<std::ops::Range<usize>>,
}

impl Program {
    fn candidate(&self, i: usize) -> Option<Candidate> {
        let f = self.functions[i];
        let sig = &self.signatures[f.signature as usize];
        let start = f.entry as usize;
        let end = self
            .functions
            .get(i + 1)
            .map_or(self.code.len(), |next| next.entry as usize);
        if !integer(sig) || f.registers > REGISTERS || end - start > 256 {
            return None;
        }
        let body = &self.code[start..end];
        if !matches!(body.last(), Some(Op::Return(_))) {
            return None;
        }
        let mut calls = Vec::new();
        let mut blocks = Vec::new();
        let mut first = start;
        for (offset, &op) in body.iter().enumerate() {
            let pc = start + offset;
            match op {
                Op::Call(index, _) if index as usize >= self.imports.len() => {
                    let target = self.functions[index as usize];
                    let callee = &self.signatures[target.signature as usize];
                    if !integer(callee) {
                        return None;
                    }
                    calls.push(callee);
                }
                Op::Return(_) if pc + 1 == end => {}
                Op::Const(..)
                | Op::Mov(..)
                | Op::Add(..)
                | Op::And(..)
                | Op::Plus(..)
                | Op::Minus(..)
                | Op::Plus64(..)
                | Op::Xor64(..)
                | Op::Or64(..)
                | Op::Rot64(..)
                | Op::Math(..)
                | Op::Imm(..) => continue,
                _ => return None,
            }
            if pc - first > MAX_BLOCK {
                return None;
            }
            if first < pc {
                blocks.push(first..pc);
            }
            first = pc + 1;
        }
        if blocks.is_empty() {
            return None;
        }
        // Only the VM sees the target index, read from the CURRENT image.
        // Compare the call's position, argument window and exact signature.
        // A renumbered or redirected call must never reuse a target address.
        let mut normalized;
        let code = if calls.is_empty() {
            body
        } else {
            normalized = body.to_vec();
            for op in &mut normalized {
                if let Op::Call(index, _) = op {
                    *index = 0;
                }
            }
            &normalized
        };
        let key =
            postcard::to_allocvec(&(BYTECODE_VERSION, sig, f.locals, f.registers, code, calls))
                .ok()?;
        Some(Candidate { key, blocks })
    }
}

impl Module {
    /// Select native code anew for this generation, before creating instances.
    /// No bindings survive image serialization or change an existing instance.
    pub fn with_native(mut self, baseline: &[Compiled]) -> Self {
        let available: BTreeMap<_, _> = baseline.iter().map(|c| (c.key, c.blocks)).collect();
        let mut plan = Plan::default();
        for i in self.0.imports.len()..self.0.functions.len() {
            let Some(candidate) = self.0.candidate(i) else {
                continue;
            };
            let Some(&blocks) = available.get(candidate.key.as_slice()) else {
                continue;
            };
            if blocks.len() != candidate.blocks.len() {
                continue;
            }
            for (range, &run) in candidate.blocks.into_iter().zip(blocks) {
                plan.blocks.push(Block {
                    pc: range.start,
                    run,
                    len: range.len(),
                });
            }
            plan.functions += 1;
        }
        // A previous instance may already have built the dispatch table.
        self.0.linked.take();
        self.0.native = plan;
        self
    }

    /// Matched bodies and total defined bodies (excluding imports).
    pub fn native_coverage(&self) -> (usize, usize) {
        (
            self.0.native.functions,
            self.0.functions.len() - self.0.imports.len(),
        )
    }
}

#[cfg(feature = "compiler")]
mod emit;
