use rnkit_vm::{Host, Limits, Module, Trap, ValType, Value::*};

fn compile(text: &str) -> Module {
    Module::compile(&wat::parse_str(text).unwrap()).unwrap()
}
#[test]
fn budget_and_recursion_limit_are_per_call() {
    let m = compile(
        r#"(module
       (func (export "loop") (loop br 0))
       (func $deep (export "deep") call $deep)
       (func (export "ok") (result i32) i32.const 1))"#,
    );
    let mut i = m
        .instantiate(Limits {
            frames: 8,
            fuel: 100,
            ..Limits::default()
        })
        .unwrap();
    assert_eq!(i.call("loop", &[]), Err(Trap::Fuel));
    assert_eq!(i.call("deep", &[]), Err(Trap::Stack));
    assert_eq!(i.call("ok", &[I32(0)]), Err(Trap::Signature));
    assert_eq!(i.call("missing", &[]), Err(Trap::UnknownExport));
    assert_eq!(i.call("ok", &[]), Ok(Some(I32(1))));
}
#[test]
fn linear_memory_obeys_both_limits_and_never_wraps() {
    let m = compile(
        r#"(module
        (memory 1 3) (data (i32.const 0) "1234")
        (func (export "grow") (param i32) (result i32) local.get 0 memory.grow)
        (func (export "bad") (result i32) i32.const -1 i32.load offset=1)
        (func (export "copy") i32.const 1 i32.const 0 i32.const 4 memory.copy)
        (func (export "fill") i32.const 65535 i32.const 77 i32.const 2 memory.fill))"#,
    );
    assert!(matches!(
        m.instantiate(Limits {
            pages: 0,
            ..Limits::default()
        }),
        Err(Trap::Bounds)
    ));
    for cap in [2, 4] {
        let mut i = m
            .instantiate(Limits {
                pages: cap,
                ..Limits::default()
            })
            .unwrap();
        assert_eq!(i.call("bad", &[]), Err(Trap::Bounds));
        assert_eq!(i.call("copy", &[]), Ok(None));
        assert_eq!(&i.memory()[..5], b"11234");
        assert_eq!(i.call("fill", &[]), Err(Trap::Bounds));
        assert_eq!(i.memory()[65535], 0);
        assert_eq!(i.call("grow", &[I32(-1)]), Ok(Some(I32(-1))));
        assert_eq!(
            i.call("grow", &[I32(cap.min(3) as i32 - 1)]),
            Ok(Some(I32(1)))
        );
        assert_eq!(i.call("grow", &[I32(1)]), Ok(Some(I32(-1))));
    }
    let m = compile(r#"(module (memory 1) (data (i32.const 65535) "xx"))"#);
    assert!(matches!(
        m.instantiate(Limits::default()),
        Err(Trap::Bounds)
    ));
}
#[test]
fn only_explicit_imports_with_matching_signatures_are_called() {
    let module = compile(
        r#"(module
        (import "rnkit" "tap" (func $tap (param i32) (result i32)))
        (import "rnkit" "empty" (func $empty))
        (memory 1)
        (func (export "press") (param i32) (result i32)
            local.get 0 local.get 0 local.get 0 call $empty drop drop call $tap))"#,
    );
    let empty = || Host::new("rnkit", "empty", &[], None, |_, _| Ok(0));
    assert!(matches!(
        module.instantiate(Limits::default()),
        Err(Trap::Import)
    ));
    for wrong in [
        Host::new("rnkit", "tap", &[], None, |_, _| Ok(0)),
        Host::new(
            "other",
            "tap",
            &[ValType::I32],
            Some(ValType::I32),
            |_, _| Ok(0),
        ),
    ] {
        assert!(matches!(
            module.link(Limits::default(), vec![wrong, empty()]),
            Err(Trap::Import)
        ));
    }
    let tap = Host::new(
        "rnkit",
        "tap",
        &[ValType::I32],
        Some(ValType::I32),
        |args, mem| {
            let v = mem.get_mut(args[0] as usize).ok_or(Trap::Host)?;
            *v = 42;
            Ok(u64::MAX)
        },
    );
    let mut i = module.link(Limits::default(), vec![tap, empty()]).unwrap();
    assert_eq!(i.call("press", &[I64(5)]), Err(Trap::Signature));
    assert_eq!(i.call("press", &[I32(5)]), Ok(Some(I32(-1))));
    assert_eq!(i.memory()[5], 42);
    assert_eq!(i.call("press", &[I32(-1)]), Err(Trap::Host));
}
#[test]
fn optimization_preserves_aliases_and_side_effects() {
    let wasm = wat::parse_str(
        r#"(module
        (func (export "update") (param i32) (result i32)
          local.get 0 i32.const 3 local.tee 0 i32.mul local.get 0 i32.add)
        (func (export "clamp") (param f64) (result i32) local.get 0 i32.trunc_sat_f64_s)
        (func (export "sign") (param i64) (result i64) local.get 0 i64.extend8_s)
        (func (export "edge") (param i32) (result i32) local.get 0 br 0))"#,
    )
    .unwrap();
    let plain = Module::unoptimized(&wasm).unwrap();
    let opt = Module::compile(&wasm).unwrap();
    assert!(opt.instruction_count() < plain.instruction_count());
    for module in [&plain, &opt] {
        let mut vm = module.instantiate(Limits::default()).unwrap();
        for x in [i32::MIN, -128, -1, 0, 3, 17, i32::MAX] {
            assert_eq!(
                vm.call("update", &[I32(x)]),
                Ok(Some(I32(x.wrapping_mul(3).wrapping_add(3))))
            );
            assert_eq!(
                vm.call("sign", &[I64(i64::from(x))]),
                Ok(Some(I64(x as i8 as i64)))
            );
            assert_eq!(vm.call("edge", &[I32(x)]), Ok(Some(I32(x))));
        }
        for x in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN, -0., 3.95] {
            assert_eq!(vm.call("clamp", &[F64(x)]), Ok(Some(I32(x as i32))));
        }
    }
}
#[test]
fn reject_unsupported_modules_and_malformed_inputs_before_execution() {
    for wat in [
        r#"(module (func (result i32 i64) i32.const 0))"#,
        "(module (func $f (param i32)) (start $f))",
        "(module (memory 2 1))",
        "(module (memory 1 2 shared))",
        "(module (table 100000 funcref))",
    ] {
        assert!(Module::compile(&wat::parse_str(wat).unwrap()).is_err());
    }
    let source = wat::parse_str("(module (memory 1) (func (result i64) i64.const 42))").unwrap();
    for i in 0..source.len() {
        for bit in 0..8 {
            let mut bytes = source.clone();
            bytes[i] ^= 1 << bit;
            if let Ok(m) = Module::compile(&bytes) {
                let _ = m.instantiate(Limits {
                    pages: 2,
                    ..Limits::default()
                });
            }
        }
    }
}

#[test]
fn a_replaced_guest_cannot_reuse_a_previously_bound_handler() {
    let code =
        r#"(module (func (export "event") (param i32) (result i64) local.get 0 i64.extend_i32_u))"#;
    let a = compile(code);
    let b = Module::load(&a.image().unwrap()).unwrap();
    let handler = a.unary::<i32, i64>("event").unwrap();
    assert!(matches!(a.unary::<i64, i32>("event"), Err(Trap::Signature)));
    let mut vm = a.instantiate(Limits::default()).unwrap();
    assert_eq!(handler.call(&mut vm, -1), Ok(u32::MAX as i64));
    let mut new = b.instantiate(Limits::default()).unwrap();
    assert_eq!(handler.call(&mut new, 1), Err(Trap::UnknownExport));
}

#[test]
fn wide_registers_cannot_alias_the_narrow_window() {
    let locals = "i32 ".repeat(257);
    let module = compile(&format!(
        r#"(module
        (func (export "wide") (param i32) (result i32) (local {locals})
            local.get 0 i32.const 7 i32.add local.set 256
            local.get 0 local.get 256 i32.add)
        (func (export "small") (result i32) i32.const 9))"#
    ));
    let mut vm = module.instantiate(Limits::default()).unwrap();
    assert_eq!(vm.call("wide", &[I32(19)]), Ok(Some(I32(45))));
    let mut tiny = module
        .instantiate(Limits {
            registers: 1,
            ..Limits::default()
        })
        .unwrap();
    assert_eq!(tiny.call("wide", &[I32(19)]), Err(Trap::Stack));
    assert_eq!(tiny.call("small", &[]), Ok(Some(I32(9))));
}

#[test]
fn long_control_flow_resumes_across_dispatch_budgets() {
    let module = compile(
        r#"(module
        (func (export "run") (param i32) (result i32)
            (loop local.get 0 i32.const -1 i32.add local.tee 0 br_if 0)
            local.get 0))"#,
    );
    let mut vm = module.instantiate(Limits::default()).unwrap();
    assert_eq!(vm.call("run", &[I32(100_000)]), Ok(Some(I32(0))));
}

#[test]
fn streaming_validation_precedes_lowering_and_requires_complete_bodies() {
    for text in [
        "(module (func i32.add drop))",
        "(module (func call 9))",
        "(module (func local.get 1 drop))",
        "(module (func unreachable local.get 9 drop))",
        "(module (func (result i32) f64.const 0))",
        "(module (func (result i32) i32.const 1) (func (result i32) i32.const 2 i32.const 3))",
        "(module (func i32.const 1 br_if 1))",
    ] {
        let bytes = wat::parse_str(text).unwrap();
        assert!(Module::compile(&bytes).is_err(), "{text}");
        assert!(Module::unoptimized(&bytes).is_err(), "{text}");
    }
    // Keep the section and body lengths intact. The final end is missing,
    // or a second end follows an already closed function.
    let wasm = wat::parse_str("(module (func nop))").unwrap();
    assert_eq!(&wasm[wasm.len() - 2..], &[1, 11]);
    for (idx, byte) in [(1, 1), (2, 11)] {
        let mut invalid = wasm.clone();
        invalid[wasm.len() - idx] = byte;
        assert!(Module::compile(&invalid).is_err());
        assert!(Module::unoptimized(&invalid).is_err());
    }
}
