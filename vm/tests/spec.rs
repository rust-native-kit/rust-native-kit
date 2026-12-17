//! Execute whole files from the pinned upstream WebAssembly 1.0 corpus.
//! Both lowering modes must pass, including traps and NaN classes.
use rnkit_vm::{Instance, Limits, Module, Trap, Value};
use wasm_testsuite::{
    data::{self, SpecVersion},
    wast::{
        WastArg, WastDirective as D, WastExecute, WastInvoke, WastRet,
        core::{NanPattern as N, WastArgCore as A, WastRetCore as R},
    },
};

const FILES: &str = "binary-leb128 binary comments const custom func_ptrs inline-module memory skip-stack-guard-page token type unreached-invalid utf8-custom-section-id utf8-import-field utf8-import-module utf8-invalid-encoding address align block br br_if br_table break-drop call call_indirect conversions endianness f32 f32_bitwise f32_cmp f64 f64_bitwise f64_cmp fac float_exprs float_literals float_memory float_misc forward func i32 i64 if int_exprs int_literals labels left-to-right load local_get local_set local_tee loop memory_grow memory_redundancy memory_size memory_trap nop return select stack start store switch traps unreachable unwind";

fn invoke(vm: &mut Instance<'_>, call: &WastInvoke<'_>) -> Result<Option<Value>, Trap> {
    assert!(call.module.is_none());
    let args = call
        .args
        .iter()
        .map(|v| match v {
            WastArg::Core(A::I32(x)) => Value::I32(*x),
            WastArg::Core(A::I64(x)) => Value::I64(*x),
            WastArg::Core(A::F32(x)) => Value::F32(f32::from_bits(x.bits)),
            WastArg::Core(A::F64(x)) => Value::F64(f64::from_bits(x.bits)),
            _ => panic!("non-numeric argument"),
        })
        .collect::<Vec<_>>();
    vm.call(call.name, &args)
}

fn compare(got: Option<Value>, want: &[WastRet<'_>]) -> bool {
    match (got, want) {
        (None, []) => true,
        (Some(Value::I32(a)), [WastRet::Core(R::I32(b))]) => a == *b,
        (Some(Value::I64(a)), [WastRet::Core(R::I64(b))]) => a == *b,
        (Some(Value::F32(a)), [WastRet::Core(R::F32(b))]) => match b {
            N::Value(v) => a.to_bits() == v.bits,
            N::CanonicalNan => a.abs().to_bits() == 0x7fc00000,
            N::ArithmeticNan => a.is_nan() && a.to_bits() & 0x400000 != 0,
        },
        (Some(Value::F64(a)), [WastRet::Core(R::F64(b))]) => match b {
            N::Value(v) => a.to_bits() == v.bits,
            N::CanonicalNan => a.abs().to_bits() == 0x7ff8000000000000,
            N::ArithmeticNan => a.is_nan() && a.to_bits() & 0x8000000000000 != 0,
        },
        _ => false,
    }
}

#[test]
fn numeric_memory_and_control() {
    for optimize in [true, false] {
        let compile = |bytes: &[u8]| Module::compile_v1(bytes, optimize);
        let mut count = 0;
        let mut files = 0;
        for file in data::spec(SpecVersion::V1) {
            if !FILES
                .split_whitespace()
                .any(|name| file.name().strip_suffix(".wast") == Some(name))
            {
                continue;
            }
            files += 1;
            let wast = file.wast().unwrap();
            let mut module;
            let mut vm = None;
            for d in wast.directives().unwrap() {
                let line = d.span().linecol_in(file.raw()).0 + 1;
                let pos = format!("{}:{line}", file.name());
                match d {
                    D::Module(mut src) => {
                        let bytes = src.encode().unwrap();
                        // Check both grammars on every conforming 1.0 guest.
                        let strict = compile(&bytes).unwrap_or_else(|e| panic!("{pos} {e}"));
                        let current = if optimize {
                            Module::compile(&bytes)
                        } else {
                            Module::unoptimized(&bytes)
                        };
                        module = current.unwrap_or_else(|e| panic!("{pos} {e}"));
                        assert_eq!(strict.image().unwrap(), module.image().unwrap(), "{pos}");
                        let bytes = module.image().unwrap_or_else(|e| panic!("{pos}: {e}"));
                        module = Module::load(&bytes).unwrap();
                        let linked = module.link_with(Limits::default(), |namespace, name| {
                            let params: &[rnkit_vm::ValType] = match (namespace, name) {
                                ("spectest", "print") => &[],
                                ("spectest", "print_i32") => &[rnkit_vm::ValType::I32],
                                _ => return None,
                            };
                            Some(rnkit_vm::Host::new(
                                namespace,
                                name,
                                params,
                                None,
                                |_, _| Ok(0),
                            ))
                        });
                        vm = Some(linked.unwrap_or_else(|e| panic!("{pos}: {e:?}")));
                    }
                    D::AssertReturn {
                        exec: WastExecute::Invoke(call),
                        results,
                        ..
                    } => {
                        let actual = invoke(vm.as_mut().unwrap(), &call)
                            .unwrap_or_else(|e| panic!("{pos} {e:?}"));
                        assert!(
                            compare(actual, &results),
                            "{pos} {actual:?} expected {results:?}"
                        );
                    }
                    D::Invoke(call) => {
                        invoke(vm.as_mut().unwrap(), &call).unwrap();
                    }
                    D::AssertExhaustion { call, .. } => assert_eq!(
                        invoke(vm.as_mut().unwrap(), &call),
                        Err(Trap::Stack),
                        "{pos}"
                    ),
                    D::AssertTrap {
                        exec: WastExecute::Invoke(call),
                        message,
                        ..
                    } => {
                        let trap = match message {
                            "integer overflow" => Trap::IntegerOverflow,
                            "integer divide by zero" => Trap::DivisionByZero,
                            "unreachable" => Trap::Unreachable,
                            "invalid conversion to integer" => Trap::InvalidConversion,
                            "indirect call type mismatch" => Trap::IndirectSignature,
                            "undefined element" => Trap::TableBounds,
                            "uninitialized element" => Trap::Uninitialized,
                            "out of bounds memory access" => Trap::Bounds,
                            _ => panic!("{pos} {message}"),
                        };
                        assert_eq!(invoke(vm.as_mut().unwrap(), &call), Err(trap), "{pos}");
                    }
                    D::AssertTrap {
                        exec: WastExecute::Wat(mut src),
                        message: "unreachable",
                        ..
                    } => {
                        let m = compile(&src.encode().unwrap()).unwrap();
                        let m = Module::load(&m.image().unwrap()).unwrap();
                        assert!(
                            matches!(m.instantiate(Limits::default()), Err(Trap::Unreachable)),
                            "{pos}"
                        );
                    }
                    D::AssertInvalid { mut module, .. } => {
                        assert!(compile(&module.encode().unwrap()).is_err(), "{pos}")
                    }
                    D::AssertMalformed { mut module, .. } => {
                        if let Ok(bytes) = module.encode() {
                            assert!(compile(&bytes).is_err(), "{pos}")
                        }
                    }
                    _ => panic!("unexpected directive at {pos}"),
                }
                count += 1;
            }
        }
        assert_eq!(files, FILES.split_whitespace().count());
        assert!(count > 15000);
        println!("{files} spec files, {count} directives");
    }
}
