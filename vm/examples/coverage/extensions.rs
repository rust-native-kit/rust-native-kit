//! Most validation-only probes use an unreachable prefix for type-polymorphic
//! operands. A decoded opcode and a valid module are required before an
//! engine rejection can count. These probes never enter the timer.
pub fn name(raw: &str, group: &str) -> String {
    let first = raw.split('_').next().unwrap();
    if matches!(
        raw,
        "call_indirect"
            | "return_call"
            | "return_call_indirect"
            | "call_ref"
            | "return_call_ref"
            | "try_table"
            | "throw_ref"
            | "catch_all"
            | "resume_throw"
            | "resume_throw_ref"
    ) || raw.starts_with("br_")
    {
        return raw.into();
    }
    let name = raw.replacen('_', ".", 1);
    if matches!(group, "threads" | "shared_everything_threads") {
        return name
            .replace("atomic_", "atomic.")
            .replace("rmw_", "rmw.")
            .replace("rmw8_", "rmw8.")
            .replace("rmw16_", "rmw16.")
            .replace("rmw32_", "rmw32.");
    }
    if raw == "typed_select_multi" {
        return "select (invalid result arity)".into();
    }
    if first == "typed" {
        return "select (result i32)".into();
    }
    match name.as_str() {
        "ref.test_non_null" => "ref.test (ref i31)".into(),
        "ref.test_nullable" => "ref.test (ref null i31)".into(),
        "ref.cast_non_null" => "ref.cast (ref i31)".into(),
        "ref.cast_nullable" => "ref.cast (ref null i31)".into(),
        "ref.cast_desc_eq_non_null" => "ref.cast_desc_eq (ref $s)".into(),
        "ref.cast_desc_eq_nullable" => "ref.cast_desc_eq (ref null $s)".into(),
        _ => name,
    }
}

// Reachable witnesses for extended operators that wasmi accepts in its
// default configuration. Every function is expected to return one.
fn witness(op: &str) -> Option<String> {
    let table = "(table 1 2 funcref)";
    let data = "(memory 1) (data \"\\01\")";
    let elem = "(table 1 funcref) (func $f) (elem func $f)";
    let (defs, body) = match op {
        "memory.init" => (
            data,
            "i32.const 0 i32.const 0 i32.const 1 memory.init 0 i32.const 0 i32.load8_u",
        ),
        "data.drop" => (data, "data.drop 0 i32.const 1"),
        "table.init" => (
            elem,
            "i32.const 0 i32.const 0 i32.const 1 table.init 0 i32.const 1",
        ),
        "elem.drop" => (elem, "elem.drop 0 i32.const 1"),
        "table.copy" => (
            table,
            "i32.const 0 i32.const 0 i32.const 1 table.copy i32.const 1",
        ),
        "select (result i32)" => (
            "",
            "i32.const 1 i32.const 0 i32.const 1 select (result i32)",
        ),
        "ref.null" => ("", "ref.null func drop i32.const 1"),
        "ref.func" => (
            "(func $f) (elem declare func $f)",
            "ref.func $f drop i32.const 1",
        ),
        "ref.is_null" => ("", "ref.null func ref.is_null"),
        "table.size" => (table, "table.size"),
        "table.get" => (table, "i32.const 0 table.get ref.is_null"),
        "table.set" => (table, "i32.const 0 ref.null func table.set i32.const 1"),
        "table.grow" => (table, "ref.null func i32.const 1 table.grow"),
        "table.fill" => (
            table,
            "i32.const 0 ref.null func i32.const 1 table.fill i32.const 1",
        ),
        "return_call" => ("(func $f (result i32) i32.const 1)", "return_call $f"),
        "return_call_indirect" => (
            "(type $t (func (result i32))) (func $f (type $t) i32.const 1) (table 1 funcref) (elem (i32.const 0) $f)",
            "i32.const 0 return_call_indirect (type $t)",
        ),
        _ => return None,
    };
    Some(format!(
        "(module {defs} (func (export \"run\") (result i32) {body}))"
    ))
}

pub fn module(group: &str, op: &str) -> Option<String> {
    let mut decl = "";
    let mut code = op.to_owned();
    match group {
        "bulk_memory" | "reference_types" | "tail_call" => return witness(op),
        "simd" | "relaxed_simd" => {
            if op.starts_with("v128.load") || op.starts_with("v128.store") {
                decl = "(memory 1)"
            }
            if op == "v128.const" {
                code += " i32x4 1 2 3 4"
            }
            if op.ends_with("_lane") || op.contains("_lane_") {
                code += " 0"
            }
            if op == "i8x16.shuffle" {
                code += " 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15"
            }
        }
        "threads" => decl = "(memory 1 1 shared)",
        "exceptions" => match op {
            "try_table" => code += " end",
            "throw" => {
                decl = "(tag $e)";
                code += " $e"
            }
            _ => {}
        },
        "function_references" => match op {
            "call_ref" | "return_call_ref" => {
                decl = "(type $t (func))";
                code += " $t"
            }
            "br_on_null" => code += " 0",
            "br_on_non_null" => {
                code = "block (result funcref) unreachable br_on_non_null 0 unreachable end".into()
            }
            _ => {}
        },
        "gc" => {
            decl = "(type $s (struct (field (mut i32)))) (type $p (struct (field i8)))
                (type $a (array (mut i32))) (type $b (array i8)) (type $r (array (mut funcref)))
                (data \"x\") (elem func)";
            match op {
                "struct.new" | "struct.new_default" => code += " $s",
                "struct.get" | "struct.set" => code += " $s 0",
                "struct.get_s" | "struct.get_u" => code += " $p 0",
                "array.get_s" | "array.get_u" => code += " $b",
                "array.new_fixed" => code += " $a 1",
                "array.new_data" | "array.init_data" => code += " $a 0",
                "array.new_elem" | "array.init_elem" => code += " $r 0",
                "array.copy" => code += " $a $a",
                "array.len" => {}
                _ if op.starts_with("array.") => code += " $a",
                "br_on_cast" | "br_on_cast_fail" => {
                    code = format!(
                        "block (result anyref) unreachable {op} 0 (ref null any) (ref i31) unreachable end"
                    )
                }
                _ => {}
            }
        }
        "legacy_exceptions" => {
            decl = "(tag $e)";
            code = match op {
                "try" => "try catch_all end",
                "catch" => "try catch $e end",
                "rethrow" => "try catch_all rethrow 0 end",
                "delegate" => "try delegate 0",
                "catch_all" => "try catch_all end",
                _ => return None,
            }
            .into();
        }
        "stack_switching" => {
            decl = "(type $f (func)) (type $c (cont $f)) (tag $e)";
            match op {
                "cont.new" | "resume" | "resume_throw_ref" => code += " $c",
                "suspend" => code += " $e",
                "cont.bind" => code += " $c $c",
                "resume_throw" => code += " $c $e",
                "switch" => {
                    decl = "(type $f (func)) (type $c (cont $f)) (type $next (func (param (ref $c)))) (type $dest (cont $next)) (tag $e)";
                    code += " $dest $e";
                }
                _ => return None,
            }
        }
        "custom_descriptors" => {
            decl = "(rec (type $s (descriptor $d) (struct)) (type $d (describes $s) (struct)))";
            match op {
                "struct.new_desc" | "struct.new_default_desc" | "ref.get_desc" => code += " $s",
                _ if op.starts_with("ref.cast_desc_eq ") => {}
                _ => {
                    code = format!(
                        "block (result anyref) unreachable {op} 0 (ref null any) (ref $s) unreachable end"
                    )
                }
            }
        }
        "shared_everything_threads" => {
            let packed = op.ends_with("get_s") || op.ends_with("get_u");
            if op.starts_with("global.") {
                decl = "(global (shared mut i32) (i32.const 0))";
                code += " seqcst 0";
            } else if op.starts_with("table.") {
                decl = "(table 1 1 (ref null (shared eq)))";
                code += " seqcst 0";
            } else if op.starts_with("array.") {
                decl = if packed {
                    "(type $a (shared (array (mut i8))))"
                } else {
                    "(type $a (shared (array (mut i32))))"
                };
                code += " seqcst $a";
            } else if op.starts_with("struct.") {
                decl = if packed {
                    "(type $s (shared (struct (field (mut i8)))))"
                } else {
                    "(type $s (shared (struct (field (mut i32)))))"
                };
                code += " seqcst $s 0";
            }
        }

        "wide_arithmetic" | "acquire_release_atomics" => {}
        "memory_control" => decl = "(memory 1)",
        _ => return None,
    }
    Some(format!(
        "(module {decl} (func unreachable {code} unreachable))"
    ))
}

// Features that change module shape or operands without adding an opcode.
pub const FEATURES: &[(&str, &str)] = &[
    (
        "multiple_results",
        "(func (result i32 i32) i32.const 1 i32.const 2)",
    ),
    (
        "block_parameters",
        "(type $b (func (param i32))) (func i32.const 1 block (type $b) drop end)",
    ),
    (
        "extended_const",
        "(global i32 (i32.add (i32.const 1) (i32.const 2)))",
    ),
    (
        "multi_memory",
        "(memory 1) (memory 1) (func i32.const 0 i32.load 1 drop)",
    ),
    (
        "memory64",
        "(memory i64 1) (func i64.const 0 i32.load drop)",
    ),
    ("custom_page", "(memory 1 (pagesize 1))"),
    ("shared_memory", "(memory 1 2 shared)"),
    ("passive_data", "(memory 1) (data \"x\")"),
    ("passive_elements", "(table 1 funcref) (elem func)"),
    ("active_data", "(memory 1) (data (i32.const 0) \"x\")"),
    (
        "active_elements",
        "(table 1 funcref) (func) (elem (i32.const 0) func 0)",
    ),
    ("externref_param", "(func (param externref))"),
    (
        "mutable_global",
        "(global (export \"v\") (mut i32) (i32.const 0))",
    ),
    ("start", "(func $start) (start $start)"),
    (
        "import_function",
        "(import \"app\" \"fn\" (func (param i32) (result i32)))",
    ),
    ("import_memory", "(import \"app\" \"m\" (memory 1))"),
    ("import_global", "(import \"app\" \"g\" (global i32))"),
    ("import_table", "(import \"app\" \"t\" (table 1 funcref))"),
    ("multiple_tables", "(table 1 funcref) (table 1 funcref)"),
    ("custom_section", "(@custom \"app\" \"ok\")"),
];
