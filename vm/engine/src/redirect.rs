//! Send every call of one function of a module to another function of it,
//! before the module is translated.
//!
//! The standard library has no clock on the target that the screens of an app
//! are compiled for: `SystemTime::now()` and `Instant::now()` stop the
//! program there. The module brings two functions of its own that ask the
//! host for the time. Here the bodies of the two from the library are
//! replaced by a call to those, so that the code of an app needs no change.
use wasmparser::{ExternalKind, KnownCustom, Name, Parser, Payload, TypeRef};

fn leb(mut value: u32, to: &mut Vec<u8>) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            return to.push(byte);
        }
        to.push(byte | 0x80);
    }
}

/// Whether a symbol is the function at a path such as `time::Instant::now` of
/// the standard library. The library has private modules of the same name
/// around it, so the path may start anywhere. Rust 1.100 changed how a symbol
/// is written, from `_ZN3std4time7Instant3now17h0123456789abcdefE` to
/// `_RNvMNtCsdbbrUESbhuj_3std4timeNtB2_7Instant3now`.
fn is_std(symbol: &str, path: &str) -> bool {
    let parts: Vec<_> = path
        .split("::")
        .map(|part| format!("{}{part}", part.len()))
        .collect();
    let (module, item) = parts.split_at(parts.len().saturating_sub(2));
    let (module, item) = (module.concat(), item.concat());
    if !symbol.starts_with("_R") {
        return symbol.contains(&format!("{module}{item}17h"));
    }
    let symbol = symbol.split(['$', '.']).next().unwrap_or_default();
    symbol.contains("_3std") && symbol.contains(&module) && symbol.ends_with(&item)
}

/// For each pair, every function at the first path of the library gets a body
/// that only calls the function exported under the second. The library
/// calls its clock from several places of its own, under more than one name.
/// A function is left alone when the module has no such export, or when the
/// two do not take and give the same values.
pub fn redirect(wasm: &[u8], pairs: &[(&str, &str)]) -> Result<Vec<u8>, String> {
    let err = |e: wasmparser::BinaryReaderError| e.to_string();
    let mut types = Vec::new();
    let mut functions = Vec::new();
    let mut imported = 0;
    let mut exports = Vec::new();
    let mut names = Vec::new();
    let mut bodies = Vec::new();
    let mut code = None;
    for payload in Parser::new(0).parse_all(wasm) {
        match payload.map_err(err)? {
            Payload::TypeSection(section) => {
                for ty in section.into_iter_err_on_gc_types() {
                    let ty = ty.map_err(err)?;
                    types.push((ty.params().to_vec(), ty.results().to_vec()));
                }
            }
            Payload::ImportSection(section) => {
                for import in section.into_imports() {
                    if let TypeRef::Func(ty) = import.map_err(err)?.ty {
                        functions.push(ty);
                        imported += 1;
                    }
                }
            }
            Payload::FunctionSection(section) => {
                for ty in section {
                    functions.push(ty.map_err(err)?);
                }
            }
            Payload::ExportSection(section) => {
                for export in section {
                    let export = export.map_err(err)?;
                    if export.kind == ExternalKind::Func {
                        exports.push((export.name, export.index));
                    }
                }
            }
            Payload::CodeSectionStart { range, .. } => code = Some(range),
            Payload::CodeSectionEntry(body) => bodies.push(body.range()),
            Payload::CustomSection(section) => {
                if let KnownCustom::Name(section) = section.as_known() {
                    for part in section {
                        if let Name::Function(map) = part.map_err(err)? {
                            for naming in map {
                                let naming = naming.map_err(err)?;
                                names.push((naming.name, naming.index));
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let Some(code) = code else {
        return Ok(wasm.to_vec());
    };
    // The body of a function, by the place of the function among the bodies.
    let mut replaced = std::collections::BTreeMap::new();
    let shape = |index: u32| {
        functions
            .get(index as usize)
            .and_then(|ty| types.get(*ty as usize))
    };
    for (path, to) in pairs {
        let Some((_, to)) = exports.iter().find(|(name, _)| name == to) else {
            continue;
        };
        for (_, from) in names.iter().filter(|(name, _)| is_std(name, path)) {
            let (Some(taken), true, Some(place)) = (
                shape(*from),
                from != to && shape(*from).is_some() && shape(*from) == shape(*to),
                (*from as usize).checked_sub(imported),
            ) else {
                continue;
            };
            // No locals, every argument, the call, the end.
            let mut body = vec![0];
            for argument in 0..taken.0.len() as u32 {
                body.push(0x20);
                leb(argument, &mut body);
            }
            body.push(0x10);
            leb(*to, &mut body);
            body.push(0x0b);
            replaced.insert(place, body);
        }
    }
    if replaced.is_empty() {
        return Ok(wasm.to_vec());
    }
    let mut content = Vec::with_capacity(code.len());
    leb(bodies.len() as u32, &mut content);
    for (place, range) in bodies.into_iter().enumerate() {
        let body = match replaced.get(&place) {
            Some(body) => body.as_slice(),
            None => &wasm[range],
        };
        leb(body.len() as u32, &mut content);
        content.extend_from_slice(body);
    }
    // The section starts with its number and its length, which may be
    // written longer than needed. Find where that begins.
    let mut at = 8;
    let start = loop {
        let Some(&id) = wasm.get(at) else {
            return Err("the module has no code section".into());
        };
        let (mut size, mut shift, mut next) = (0usize, 0, at + 1);
        loop {
            let byte = *wasm.get(next).ok_or("the module ends early")?;
            next += 1;
            size |= ((byte & 0x7f) as usize) << shift;
            shift += 7;
            if byte & 0x80 == 0 {
                break;
            }
        }
        if id == 10 && next == code.start {
            break at;
        }
        at = next + size;
    };
    let mut out = wasm[..start].to_vec();
    out.push(10);
    leb(content.len() as u32, &mut out);
    out.extend(content);
    out.extend_from_slice(&wasm[code.end..]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Limits, Module, Value};

    fn answer(wasm: &[u8]) -> Result<Option<Value>, crate::Trap> {
        let module = Module::compile(wasm).unwrap();
        module
            .instantiate(Limits::default())?
            .call("go", &[Value::I64(2)])
    }

    #[test]
    fn both_ways_to_write_a_symbol_are_known() {
        for symbol in [
            "_ZN3std4time7Instant3now17hef007602cba9b173E",
            "_ZN3std3sys3pal4wasm4time7Instant3now17h02f1247ac377aa8fE",
            "_RNvMNtCsdbbrUESbhuj_3std4timeNtB2_7Instant3now",
            "_RNvMNtNtNtCsdbbrUESbhuj_3std3sys4time11unsupportedNtB2_7Instant3now",
            "_RNvMNtCsdbbrUESbhuj_3std4timeNtB2_7Instant3now$1",
        ] {
            assert!(is_std(symbol, "time::Instant::now"), "{symbol}");
            assert!(!is_std(symbol, "time::SystemTime::now"), "{symbol}");
            assert!(!is_std(symbol, "std::time::Instant::elapsed"), "{symbol}");
        }
        assert!(is_std(
            "_RNvMNtCsdbbrUESbhuj_3std4timeNtB2_7Instant7elapsed",
            "std::time::Instant::elapsed"
        ));
        // The clock of another package, and a function that only mentions one.
        for symbol in [
            "_RNvMNtNtCsa1_5tokio4time7instantNtB2_7Instant3now",
            "_RNvMNtCsdbbrUESbhuj_3std4timeNtB2_7Instant3nowNtB2_4other",
        ] {
            assert!(!is_std(symbol, "time::Instant::now"), "{symbol}");
        }
    }

    #[test]
    fn calls_of_a_function_without_a_body_of_use_go_to_the_one_that_has() {
        let wasm = wat::parse_str(
            r#"(module
            (func $_ZN3std4time7Instant3now17h0123456789abcdefE (param i64) (result i64) unreachable)
            (func $_ZN3std3sys3pal4wasm4time7Instant3now17hfedcba9876543210E (param i64) (result i64) unreachable)
            (func $other (param i64) (result i64)
                (call $_ZN3std3sys3pal4wasm4time7Instant3now17hfedcba9876543210E (local.get 0)))
            (func (export "inner") (param i64) (result i64) (call $other (local.get 0)))
            (func (export "__rnkit_instant_now") (param i64) (result i64)
                (i64.add (local.get 0) (i64.const 40)))
            (func (export "__rnkit_wrong_shape") (result i64) i64.const 1)
            (func (export "go") (param i64) (result i64)
                (call $_ZN3std4time7Instant3now17h0123456789abcdefE (call $other (local.get 0))))
        )"#,
        )
        .unwrap();
        assert!(answer(&wasm).is_err());
        let fixed = redirect(&wasm, &[("time::Instant::now", "__rnkit_instant_now")]).unwrap();
        // Through the name that an app calls and through the one inside.
        assert_eq!(answer(&fixed).unwrap(), Some(Value::I64(82)));
        let module = Module::compile(&fixed).unwrap();
        let mut run = module.instantiate(Limits::default()).unwrap();
        assert_eq!(
            run.call("inner", &[Value::I64(2)]).unwrap(),
            Some(Value::I64(42))
        );
        // Nothing to send, nowhere to send it, or another shape: no change.
        for pair in [
            ("time::SystemTime::now", "__rnkit_instant_now"),
            ("time::Instant::now", "__rnkit_missing"),
            ("time::Instant::now", "__rnkit_wrong_shape"),
        ] {
            assert_eq!(redirect(&wasm, &[pair]).unwrap(), wasm);
        }
    }
}
