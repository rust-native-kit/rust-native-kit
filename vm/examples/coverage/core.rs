//! Dynamic input is 0..=255. Every probe returns an i64, preserving float
//! bit patterns. A case times the entire function, including its adapters.
pub const PRELUDE: &str = r#"
(type $fn (func (param i32) (result i64)))
(memory (export "memory") 1 2)
(global $cell (mut i32) (i32.const 0))
(func $inc (type $fn) local.get 0 i32.const 1 i32.add i64.extend_i32_u)
(table 2 funcref)
(elem (i32.const 0) $inc)
"#;

pub fn function(name: &str, body: &str) -> String {
    format!("(func (export \"{name}\") (type $fn) (local $i i32) (local $x i64) {body})\n")
}

fn adapt_in(ty: &str) -> &'static str {
    match ty {
        "i32" => "",
        "i64" => "i64.extend_i32_u",
        "f32" => "f32.convert_i32_u f32.const 0.125 f32.add",
        "f64" => "f64.convert_i32_u f64.const 0.125 f64.add",
        _ => panic!("unknown operand {ty}"),
    }
}
fn adapt_out(ty: &str) -> &'static str {
    match ty {
        "i32" => "i64.extend_i32_u",
        "i64" => "",
        "f32" => "i32.reinterpret_f32 i64.extend_i32_u",
        "f64" => "i64.reinterpret_f64",
        _ => panic!("unknown result {ty}"),
    }
}

pub fn scalar(op: &str, binary: bool) -> (&'static str, String) {
    let (ty, action) = op.split_once('.').unwrap();
    let from = action
        .split('_')
        .find(|t| matches!(*t, "i32" | "i64" | "f32" | "f64"))
        .unwrap_or(ty);
    let cmp = matches!(
        action.split('_').next().unwrap(),
        "eq" | "eqz" | "ne" | "lt" | "le" | "gt" | "ge"
    );
    let family = if cmp {
        "comparison"
    } else if from != ty {
        "conversion"
    } else if ty.starts_with('f') {
        "float"
    } else {
        "integer"
    };
    let input = adapt_in(from);
    let out = adapt_out(if cmp { "i32" } else { ty });
    let y = if binary {
        format!("local.get 0 i32.const 1 i32.or {input}")
    } else {
        String::new()
    };
    (family, format!("local.get 0 {input} {y} {op} {out}"))
}

pub fn base(op: &str, binary: bool) -> (&'static str, String) {
    let x = "local.get 0";
    let body = match op {
        "unreachable" => "unreachable",
        "nop" => "nop local.get 0 i64.extend_i32_u",
        "block" | "br" | "end" => "block (result i64) local.get 0 i64.extend_i32_u br 0 end",
        "loop" => {
            "loop local.get $i i32.const 1 i32.add local.tee $i local.get 0 i32.lt_u br_if 0 end local.get $i i64.extend_i32_u"
        }
        "if" | "else" => "local.get 0 if (result i64) i64.const 10 else i64.const 20 end",
        "br_if" => "block local.get 0 br_if 0 i64.const 0 return end i64.const 1",
        "br_table" => {
            "block block local.get 0 br_table 0 1 end i64.const 10 return end i64.const 20"
        }
        "return" => "local.get 0 i64.extend_i32_u return",
        "call" => "local.get 0 call $inc",
        "call_indirect" => "local.get 0 i32.const 0 call_indirect (type $fn)",
        "drop" => "local.get 0 drop i64.const 1",
        "select" => "i64.const 10 i64.const 20 local.get 0 select",
        "local.get" => "local.get 0 i64.extend_i32_u",
        "local.set" => "local.get 0 local.set $i local.get $i i64.extend_i32_u",
        "local.tee" => "local.get 0 local.tee $i local.get $i i32.add i64.extend_i32_u",
        "global.get" | "global.set" => {
            "local.get 0 global.set $cell global.get $cell i64.extend_i32_u"
        }
        "memory.size" => "memory.size i64.extend_i32_u",
        // Growing the memory on each iteration would benchmark different
        // work on different samples. Actual growth is probed separately.
        "memory.grow" => "i32.const 0 memory.grow i64.extend_i32_u",
        "memory.copy" => {
            "i32.const 0 local.get 0 i32.store i32.const 128 i32.const 0 i32.const 64 memory.copy i32.const 128 i64.load32_u"
        }
        "memory.fill" => "i32.const 0 local.get 0 i32.const 64 memory.fill i32.const 0 i64.load",
        _ => {
            let (ty, action) = op.split_once('.').unwrap();
            let out = adapt_out(ty);
            if action == "const" {
                return ("constant", format!("{op} 42 {out}"));
            }
            if action.starts_with("load") {
                return (
                    "load",
                    format!(
                        "i32.const 3 {x} i32.const -257 i32.mul i64.extend_i32_s i64.store i32.const 3 {op} {out}"
                    ),
                );
            }
            if action.starts_with("store") {
                // Clear the whole word before a sub-word store.
                return (
                    "store",
                    format!(
                        "i32.const 3 i64.const 0 i64.store i32.const 3 {x} {} {op} i32.const 3 i64.load",
                        adapt_in(ty)
                    ),
                );
            }
            return scalar(op, binary);
        }
    };
    let family = if op.starts_with("memory.") {
        "memory"
    } else if op.contains('.') {
        "variable"
    } else if op.starts_with("call") {
        "call"
    } else if op == "unreachable" {
        "trap"
    } else {
        "control"
    };
    (family, body.to_owned())
}

// Reuse the scalar or memory body with a changing argument on every trip.
// Include a checksum so the result of each iteration stays observable.
pub fn repeated(body: &str) -> String {
    let varying = body.replace("local.get 0", "local.get 0 local.get $i i32.add");
    format!(
        "loop {varying} local.get $x i64.add local.set $x
         local.get $i i32.const 1 i32.add local.tee $i i32.const 64 i32.lt_u br_if 0
         end local.get $x"
    )
}

// Additional boundary and mixed cases. All timed cases reset any mutated
// state they read, so prior cases and calibration cannot affect results.
pub fn workloads() -> Vec<(&'static str, &'static str, String)> {
    let mut rows = Vec::new();
    for (name, n) in [("copy_4k", 4096), ("copy_16k", 16384), ("copy_32k", 32768)] {
        rows.push((name,"bulk",format!("i32.const 0 local.get 0 i32.store i32.const 32768 i32.const 0 i32.const {n} memory.copy i32.const 32768 i64.load32_u")));
    }
    for (name, n) in [("fill_4k", 4096), ("fill_32k", 32768)] {
        rows.push((
            name,
            "bulk",
            format!("i32.const 0 local.get 0 i32.const {n} memory.fill i32.const 0 i64.load"),
        ));
    }
    for (name, op) in [
        ("direct_64", "call $inc"),
        ("indirect_64", "i32.const 0 call_indirect (type $fn)"),
    ] {
        rows.push((name,"calls",format!("loop local.get $i local.get 0 i32.add {op} local.get $x i64.add local.set $x local.get $i i32.const 1 i32.add local.tee $i i32.const 64 i32.lt_u br_if 0 end local.get $x")));
    }
    for (name, op) in [
        ("sum_64", "i32.add"),
        ("rotate_64", "i32.rotl"),
        ("divide_64", "i32.div_u"),
        ("xor_64", "i32.xor"),
    ] {
        rows.push((name,"loop",format!("local.get 0 local.set $i i64.const 64 local.set $x loop local.get $i local.get 0 i32.const 3 i32.or {op} i32.const 7919 i32.add local.set $i local.get $x i64.const 1 i64.sub local.tee $x i64.eqz i32.eqz br_if 0 end local.get $i i64.extend_i32_u")));
    }
    rows.push((
        "wide_locals",
        "registers",
        format!(
            "(local {}) local.get 0 local.set 280 local.get 280 i64.extend_i32_u",
            "i32 ".repeat(280)
        ),
    ));
    rows.push((
        "table_miss",
        "trap",
        "local.get 0 i32.const 1 call_indirect (type $fn)".into(),
    ));
    // Still out of bounds after the growth check expands memory to two pages.
    rows.push(("bounds", "trap", "i32.const 131071 i64.load".into()));
    rows.push((
        "div_zero",
        "trap",
        "local.get 0 i32.const 0 i32.div_u i64.extend_i32_u".into(),
    ));
    rows.push((
        "int_overflow",
        "trap",
        "i32.const -2147483648 i32.const -1 i32.div_s i64.extend_i32_u".into(),
    ));
    rows.push((
        "float_invalid",
        "trap",
        "f32.const nan i64.trunc_f32_s".into(),
    ));
    rows.push((
        "host_once",
        "host",
        "local.get 0 call $host i64.extend_i32_u".into(),
    ));
    rows.push(("host_64","host","loop local.get 0 call $host local.set 0 local.get $i i32.const 1 i32.add local.tee $i i32.const 64 i32.lt_u br_if 0 end local.get 0 i64.extend_i32_u".into()));
    rows.push((
        "recurse_32",
        "calls",
        "i32.const 32 call $recur local.get 0 i64.extend_i32_u i64.add".into(),
    ));
    rows.push(("byte_scan_256","loop","i32.const 0 local.get 0 i32.const 256 memory.fill
        loop local.get $i i64.load8_u local.get $x i64.add local.set $x
        local.get $i i32.const 1 i32.add local.tee $i i32.const 256 i32.lt_u br_if 0 end local.get $x".into()));
    rows.push(("conditional_64","loop","loop local.get $i local.get 0 i32.xor i32.const 4 i32.and
        if local.get $x i64.const 3 i64.add local.set $x else local.get $x i64.const 1 i64.sub local.set $x end
        local.get $i i32.const 1 i32.add local.tee $i i32.const 64 i32.lt_u br_if 0 end local.get $x".into()));
    rows.push((
        "identity",
        "baseline",
        "local.get 0 i64.extend_i32_u".into(),
    ));
    rows
}
