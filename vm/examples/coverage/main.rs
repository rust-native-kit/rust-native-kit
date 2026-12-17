//! Generates the catalogue and a common performance fixture. No engine
//! derives its expected support from the other engine or a source grep.
mod core;
mod extensions;
use catalog::{Operator, Parser, Payload, Validator, WasmFeatures};
use std::{collections::BTreeMap, fs, path::PathBuf};
type Counts = BTreeMap<&'static str, usize>;
macro_rules! operators {
    ($(@$group:ident $op:ident $({ $($arg:ident:$ty:ty),* })? => $visit:ident ($($ann:tt)*))*) => {
        const LIST:&[(&str,&str,&str,bool)]=&[$(
            (stringify!($op),stringify!($group),stringify!($visit),binary!($($ann)*)),
        )*];
        fn key(op:Operator<'_>)->&'static str {
            match op {
                $(Operator::$op $( { $($arg: _),* } )? => stringify!($op),)*
                _=>unreachable!("operator outside pinned catalogue")
            }
        }
    }
}
macro_rules! binary {
    (arity 2 -> 1) => {
        true
    };
    ($($other:tt)*) => {
        false
    };
}
catalog::for_each_operator!(operators);

fn histogram(wasm: &[u8]) -> Counts {
    let mut out = Counts::new();
    for part in Parser::new(0).parse_all(wasm) {
        if let Payload::CodeSectionEntry(f) = part.unwrap() {
            for op in f.get_operators_reader().unwrap() {
                *out.entry(key(op.unwrap())).or_default() += 1;
            }
        }
    }
    out
}

fn validated(src: &str) -> Result<Vec<u8>, String> {
    let wasm = wat::parse_str(src).map_err(|e| e.to_string())?;
    Validator::new_with_features(WasmFeatures::all())
        .validate_all(&wasm)
        .map_err(|e| e.to_string())?;
    Ok(wasm)
}

fn check(bytes: &[u8], engine: &wasmi::Engine) -> (bool, bool) {
    let kit = rnkit_vm::Module::compile(bytes);
    if let Ok(module) = &kit {
        rnkit_vm::Module::load(&module.image().unwrap()).unwrap();
        rnkit_vm::Module::unoptimized(bytes).unwrap();
    }
    (kit.is_ok(), wasmi::Module::new(engine, bytes).is_ok())
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let dir = PathBuf::from(args.next().expect("output directory"));
    let guests: Vec<_> = args.map(PathBuf::from).collect();
    let data = generate(&guests);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("inventory.tsv"), data.inventory).unwrap();
    fs::write(dir.join("cases.tsv"), data.cases).unwrap();
    fs::write(dir.join("suite.wasm"), data.wasm).unwrap();
    fs::write(dir.join("features.tsv"), data.features).unwrap();
}

struct Fixture {
    inventory: String,
    cases: String,
    wasm: Vec<u8>,
    features: String,
}

fn generate(guests: &[PathBuf]) -> Fixture {
    let engine = wasmi::Engine::default();
    let mut table = String::from("operator\tproposal\tinstruction\trnkit_compile\twasmi_compile");
    let mut profiles = Vec::new();
    for p in guests {
        let data = fs::read(p).unwrap();
        table.push_str(&format!("\t{}", p.file_name().unwrap().to_str().unwrap()));
        profiles.push(histogram(&data));
        println!("{} {:?} (RNKit, wasmi)", p.display(), check(&data, &engine));
    }
    table.push('\n');
    let mut suite = format!(
        r#"(module
      (import "app" "next" (func $host (param i32) (result i32)))
      {}
      (func $recur (param i32) (result i64)
        local.get 0 i32.eqz if (result i64) i64.const 1 else
        local.get 0 i32.const 1 i32.sub call $recur local.get 0 i64.extend_i32_u i64.add end)
      (func (export "grow") (param i32) (result i64)
        local.get 0 memory.grow i64.extend_i32_s)
    "#,
        core::PRELUDE
    );
    let mut cases = String::from("index\tname\tcategory\n");
    let mut count = 0;
    let mut include = |name: &str, category: &str, body: &str| {
        cases.push_str(&format!("{count}\t{name}\t{category}\n"));
        suite += &core::function(&format!("op{count}"), body);
        count += 1;
    };
    let mut repeated = Vec::new();
    let mut invalid = 0;
    for &(id, group, raw, binary) in LIST {
        let op = extensions::name(raw.strip_prefix("visit_").unwrap(), group);
        let timed = matches!(group, "mvp" | "sign_extension" | "saturating_float_to_int")
            || matches!(id, "MemoryCopy" | "MemoryFill");
        let mut src = None;
        if timed {
            let (category, body) = core::base(&op, binary);
            include(&op, category, &body);
            if matches!(
                category,
                "integer" | "comparison" | "conversion" | "float" | "load" | "store"
            ) {
                repeated.push((format!("repeat_64/{op}"), category, core::repeated(&body)));
            }
            src = Some(format!(
                "(module {} {})",
                core::PRELUDE,
                core::function("run", &body)
            ));
        } else if id != "TypedSelectMulti" {
            src = extensions::module(group, &op);
        }
        table.push_str(&format!("{id}\t{group}\t{op}"));
        if let Some(src) = src {
            let bytes = validated(&src).and_then(|bytes| {
                if histogram(&bytes).contains_key(id) {
                    Ok(bytes)
                } else {
                    Err(format!("wrong operator {:?}", histogram(&bytes)))
                }
            });
            match bytes {
                Err(e) => {
                    invalid += 1;
                    eprintln!("invalid {id}: {e}");
                    table.push_str("\tinvalid\tinvalid");
                }
                Ok(bytes) => {
                    let (a, b) = check(&bytes, &engine);
                    table.push_str(&format!("\t{a}\t{b}"));
                    if !timed && (a || b) {
                        // A newly accepted extension must have a reachable witness.
                        if b {
                            let m = wasmi::Module::new(&engine, &bytes[..]).unwrap();
                            let mut store = wasmi::Store::new(&engine, ());
                            let instance = wasmi::Linker::new(&engine)
                                .instantiate_and_start(&mut store, &m)
                                .unwrap();
                            let f = instance.get_typed_func::<(), i32>(&store, "run").unwrap();
                            assert_eq!(f.call(&mut store, ()).unwrap(), 1, "wasmi {id}");
                        }
                        if a {
                            let m = rnkit_vm::Module::compile(&bytes).unwrap();
                            let mut vm = m.instantiate(rnkit_vm::Limits::default()).unwrap();
                            assert_eq!(
                                vm.call("run", &[]),
                                Ok(Some(rnkit_vm::Value::I32(1))),
                                "RNKit {id}"
                            );
                        }
                    }
                    assert!(!timed || a && b, "shared case rejected: {op} ({a}, {b})");
                }
            }
        } else {
            assert_eq!(id, "TypedSelectMulti", "missing probe for {id}");
            table.push_str("\tna\tna")
        }
        for h in &profiles {
            table.push_str(&format!("\t{}", h.get(id).unwrap_or(&0)))
        }
        table.push('\n');
    }
    for (name, family, body) in core::workloads() {
        include(name, family, &body)
    }
    include(
        "repeat_64/identity",
        "baseline",
        &core::repeated("local.get 0 i64.extend_i32_u"),
    );
    for (name, category, body) in repeated {
        include(&name, category, &body)
    }
    suite += ")";
    let wasm = validated(&suite).unwrap();
    let mut features = String::from("feature\trnkit_compile\twasmi_compile\n");
    for (name, text) in extensions::FEATURES {
        let bytes =
            validated(&format!("(module {text})")).unwrap_or_else(|e| panic!("{name}: {e}"));
        let (a, b) = check(&bytes, &engine);
        features.push_str(&format!("{name}\t{a}\t{b}\n"));
    }
    println!(
        "{} catalogue rows, {count} common cases, {invalid} invalid inputs",
        LIST.len()
    );
    assert_eq!(
        invalid, 0,
        "invalid inputs cannot be counted as engine failures"
    );
    Fixture {
        inventory: table,
        cases,
        wasm,
        features,
    }
}

#[cfg(test)]
#[path = "../support/operations.rs"]
mod operations;

#[test]
fn generated_catalogue_and_execution_agree() {
    let data = generate(&[]);
    // Track the pinned reference engine as the compatibility floor. New
    // operator witnesses must also execute correctly in generate().
    for (report, column) in [(&data.inventory, 3), (&data.features, 1)] {
        for line in report.lines().skip(1) {
            let fields = line.split('\t').collect::<Vec<_>>();
            if fields[column + 1] == "true" {
                assert_eq!(fields[column], "true", "missing reference feature: {line}");
            }
        }
    }
    let mut suite = operations::Operations::prepare(&data.wasm);
    assert_eq!(suite.len(), data.cases.lines().count() - 1);
    assert_eq!(data.inventory.lines().count(), LIST.len() + 1);
    assert_eq!(
        data.features.lines().count(),
        extensions::FEATURES.len() + 1
    );
    for (i, row) in data.cases.lines().skip(1).enumerate() {
        let mut fields = row.split('\t');
        assert_eq!(fields.next().unwrap().parse::<usize>().unwrap(), i);
        let name = fields.next().unwrap();
        suite.check_after_growth(i, name);
        for side in [false, true] {
            suite.run(i, side, 256);
        }
    }
}
