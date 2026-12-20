//! Emit only checked numeric operands and fixed Rust expressions. Guest
//! strings, paths and symbol names are never interpolated into source.
use crate::{Math, Module, Op, Reg};
use std::{collections::BTreeMap, fmt::Write};

fn math(kind: Math, a: Reg, b: String) -> Option<String> {
    let a = format!("r[{a}]");
    Some(match kind {
        Math::I32Mul => format!("({a} as u32).wrapping_mul({b} as u32) as u64"),
        Math::I32Rotl => format!("({a} as u32).rotate_left({b} as u32) as u64"),
        Math::I32Xor | Math::I64Xor => format!("{a} ^ {b}"),
        Math::I32And | Math::I64And => format!("{a} & {b}"),
        Math::I32Or | Math::I64Or => format!("{a} | {b}"),
        Math::I64Add => format!("{a}.wrapping_add({b})"),
        Math::I64Sub => format!("{a}.wrapping_sub({b})"),
        Math::I64Mul => format!("{a}.wrapping_mul({b})"),
        Math::I64Rotl => format!("{a}.rotate_left({b} as u32)"),
        _ => return None,
    })
}

fn block(code: &[Op]) -> Option<String> {
    let mut out = String::from("|r| {\n");
    for &op in code {
        let (d, expr) = match op {
            Op::Mov(d, a) => (d, format!("r[{a}]")),
            Op::Const(d, n) => (d, format!("{n}u64")),
            Op::Plus(d, a, b) => (
                d,
                format!("(r[{a}] as u32).wrapping_add(r[{b}] as u32) as u64"),
            ),
            Op::Minus(d, a, b) => (
                d,
                format!("(r[{a}] as u32).wrapping_sub(r[{b}] as u32) as u64"),
            ),
            Op::Add(d, a, n) => (d, format!("(r[{a}] as u32).wrapping_add({n}) as u64")),
            Op::And(d, a, n) => (d, format!("r[{a}] & {n}u64")),
            Op::Plus64(d, a, b) => (d, format!("r[{a}].wrapping_add(r[{b}])")),
            Op::Xor64(d, a, b) => (d, format!("r[{a}] ^ r[{b}]")),
            Op::Or64(d, a, b) => (d, format!("r[{a}] | r[{b}]")),
            Op::Rot64(d, a, n) => (d, format!("r[{a}].rotate_left({n})")),
            Op::Math(kind, d, a, b) => (d, math(kind, a, format!("r[{b}]"))?),
            Op::Imm(kind, d, a, n) => (d, math(kind, a, format!("{n}u64"))?),
            _ => return None,
        };
        writeln!(out, "r[{d}] = {expr};").unwrap();
    }
    out.push('}');
    Some(out)
}

impl Module {
    /// Generate an expression of type `&[Compiled]` for inclusion in a local
    /// host at build time. Unsupported functions stay entirely interpreted.
    pub fn native_source(&self) -> String {
        let mut unique = BTreeMap::new();
        for i in self.0.imports.len()..self.0.functions.len() {
            let Some(candidate) = self.0.candidate(i) else {
                continue;
            };
            let Some(parts) = candidate
                .blocks
                .into_iter()
                .map(|range| block(&self.0.code[range]))
                .collect::<Option<Vec<_>>>()
            else {
                continue;
            };
            unique.insert(candidate.key, parts.join(",\n"));
        }
        let mut source = String::from("&[\n");
        for (key, parts) in unique {
            writeln!(source, "Compiled {{ key: &{key:?}, blocks: &[{parts}] }},").unwrap();
        }
        source.push(']');
        source
    }
}
