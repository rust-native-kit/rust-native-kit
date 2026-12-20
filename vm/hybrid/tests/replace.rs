use rnkit_vm_engine::{
    Limits, Module, Trap, Value,
    screen::{Error, Screen},
};
use rnkit_vm_hybrid::BASELINE;

const ORIGINAL: &str = include_str!("../baseline.wat");
const STEP: &str = "local.get 0 i32.const 3 i32.mul i32.const 1 i32.add";
const CALLER: &str = "i32.const 7 i32.add";

fn image(wat: &str) -> Vec<u8> {
    let wasm = wat::parse_str(wat).unwrap();
    Module::compile(&wasm).unwrap().image().unwrap()
}

fn invoke(module: &Module, limits: Limits, input: i32) -> (Result<Option<Value>, Trap>, u64) {
    let mut vm = module.instantiate(limits).unwrap();
    let result = vm.call("score", &[Value::I32(input)]);
    (result, vm.native_blocks())
}

#[test]
fn calls_cross_in_both_directions_and_can_return_to_the_baseline() {
    for (add, factor, blocks) in [(7, 3, 3), (7, 5, 2), (9, 3, 1), (9, 5, 0), (7, 3, 3)] {
        let source = ORIGINAL
            .replace(CALLER, &format!("i32.const {add} i32.add"))
            .replace(
                "i32.const 3 i32.mul",
                &format!("i32.const {factor} i32.mul"),
            );
        let bytes = image(&source);
        let plain = Module::load(&bytes).unwrap();
        let mixed = Module::load(&bytes).unwrap().with_native(BASELINE);
        assert_eq!(mixed.image().unwrap(), bytes);
        assert_eq!(plain.native_coverage().0, 0);
        for x in [0, 1, -7, i32::MIN, i32::MAX] {
            let expected = x
                .wrapping_add(add)
                .wrapping_mul(factor)
                .wrapping_add(1)
                .wrapping_mul(2);
            let result = invoke(&mixed, Limits::default(), x);
            assert_eq!(result, (Ok(Some(Value::I32(expected))), blocks));
            assert_eq!(result.0, invoke(&plain, Limits::default(), x).0);
        }
    }
}

#[test]
fn fuel_frames_and_register_boundaries_match_the_vm() {
    for src in [
        ORIGINAL.to_owned(),
        ORIGINAL.replace(STEP, "local.get 0 call $score"),
    ] {
        let bytes = image(&src);
        let vm = Module::load(&bytes).unwrap();
        let mixed = Module::load(&bytes).unwrap().with_native(BASELINE);
        for fuel in 0..20 {
            for frames in 0..4 {
                for registers in 0..8 {
                    let limits = Limits {
                        fuel,
                        frames,
                        registers,
                        ..Limits::default()
                    };
                    assert_eq!(invoke(&mixed, limits, -1).0, invoke(&vm, limits, -1).0);
                }
            }
        }
    }
}

#[test]
fn trapping_callee_unwinds_and_next_call_uses_the_current_module() {
    let bytes = image(&ORIGINAL.replace(STEP, "i32.const -2147483648 local.get 0 i32.div_s"));
    let mixed = Module::load(&bytes).unwrap().with_native(BASELINE);
    let mut vm = mixed.instantiate(Limits::default()).unwrap();
    assert_eq!(
        vm.call("score", &[Value::I32(-7)]),
        Err(Trap::DivisionByZero)
    );
    assert_eq!(vm.native_blocks(), 1); // Only the prefix before the call.
    assert_eq!(
        vm.call("score", &[Value::I32(-8)]),
        Err(Trap::IntegerOverflow)
    );
    assert_eq!(
        vm.call("score", &[Value::I32(-5)]),
        Ok(Some(Value::I32(i32::MIN)))
    );
    assert_eq!(vm.native_blocks(), 4);
}

#[test]
fn unsupported_body_reads_fresh_instance_memory() {
    let bytes = image(&ORIGINAL.replace(STEP, "local.get 0 i32.load"));
    let mixed = Module::load(&bytes).unwrap().with_native(BASELINE);
    for amount in [3_i32, 42] {
        let mut vm = mixed.instantiate(Limits::default()).unwrap();
        vm.memory_mut()[7..11].copy_from_slice(&amount.to_le_bytes());
        assert_eq!(
            vm.call("score", &[Value::I32(0)]),
            Ok(Some(Value::I32(2 * amount)))
        );
        assert_eq!(vm.native_blocks(), 2);
        assert_eq!(vm.call("step", &[Value::I32(-1)]), Err(Trap::Bounds));
        assert_eq!(vm.native_blocks(), 2);
    }
}

#[test]
fn equal_register_operations_with_a_different_type_do_not_bind() {
    let bytes = image(r#"(module (func (export "zero") (param i64) (result i32) i32.const 0))"#);
    let module = Module::load(&bytes).unwrap().with_native(BASELINE);
    assert_eq!(module.native_coverage(), (0, 1));
}

#[test]
fn snapshot_crosses_a_reload_but_old_callbacks_do_not() {
    let old = Module::load(&image(ORIGINAL))
        .unwrap()
        .with_native(BASELINE);
    let edit = ORIGINAL.replace("i32.const 3 i32.mul", "i32.const 5 i32.mul");
    let new = Module::load(&image(&edit)).unwrap().with_native(BASELINE);
    let plain = Module::load(&image(&edit)).unwrap();
    let mut screen = Screen::open(&old, Limits::default(), |_| true).unwrap();
    let stale = screen.attachment();
    assert_eq!(screen.press(&stale, 1).unwrap(), &44_u32.to_le_bytes());
    let saved = screen.snapshot().unwrap();
    assert!(matches!(
        Screen::resume(&new, Limits::default(), &saved, |_| false),
        Err(Error::InvalidBatch)
    ));
    assert_eq!(screen.commands().unwrap(), saved);
    let mut resumed = Screen::resume(&new, Limits::default(), &saved, |_| true).unwrap();
    let mut reference = Screen::resume(&plain, Limits::default(), &saved, |_| true).unwrap();
    assert_eq!(resumed.commands().unwrap(), reference.commands().unwrap());
    assert_eq!(resumed.press(&stale, 1), Err(Error::StaleAttachment));
    let fresh = resumed.attachment();
    let plain_id = reference.attachment();
    let before = resumed.native_blocks();
    for _ in 0..20 {
        assert_eq!(resumed.press(&fresh, 1), reference.press(&plain_id, 1));
    }
    assert_eq!(resumed.native_blocks() - before, 40);
    assert_eq!(resumed.snapshot(), reference.snapshot());
    assert_eq!(screen.press(&stale, 1).unwrap(), &308_u32.to_le_bytes());
}

#[test]
fn redirected_calls_resolve_the_new_target_even_if_the_old_function_survives() {
    // Both targets exist. Accidentally running the old target gives 44.
    let edited = ORIGINAL
        .replace(
            "(func $score",
            "(func $other (param i32) (result i32) local.get 0 i32.const 17 i32.add) (func $score",
        )
        .replace("call $step", "call $other");
    let mixed = Module::load(&image(&edited)).unwrap().with_native(BASELINE);
    assert_eq!(
        invoke(&mixed, Limits::default(), 0),
        (Ok(Some(Value::I32(48))), 2)
    );
}

#[test]
fn reattaching_to_a_previously_used_module_relinks_dispatch() {
    let bytes = image(ORIGINAL);
    let plain = Module::load(&bytes).unwrap();
    let (expected, count) = invoke(&plain, Limits::default(), 3);
    assert_eq!(count, 0);
    let mixed = plain.with_native(BASELINE);
    assert_eq!(invoke(&mixed, Limits::default(), 3), (expected, 3));
    let unbound = mixed.with_native(&[]);
    assert_eq!(invoke(&unbound, Limits::default(), 3), (expected, 0));
    assert_eq!(unbound.image().unwrap(), bytes);
}

#[test]
fn wrapping_i64_and_short_instruction_budgets_match() {
    let bytes = image(ORIGINAL);
    let plain = Module::load(&bytes).unwrap();
    let mixed = Module::load(&bytes).unwrap().with_native(BASELINE);
    for fuel in 0..32 {
        let limits = Limits {
            fuel,
            ..Limits::default()
        };
        let mut a = plain.instantiate(limits).unwrap();
        let mut b = mixed.instantiate(limits).unwrap();
        for x in [0, -1, 47, i64::MIN, i64::MAX] {
            let args = [Value::I64(x)];
            assert_eq!(a.call("curve", &args), b.call("curve", &args));
        }
        if fuel == 31 {
            assert_eq!(b.native_blocks(), 5);
        }
    }
}

#[test]
fn indirect_call_stays_in_vm_and_can_enter_a_native_callee() {
    let edited = ORIGINAL
        .replace(
            "(func $score",
            r#"
        (type $unary (func (param i32) (result i32)))
        (table 1 funcref)
        (elem (i32.const 0) $step)
        (func $score"#,
        )
        .replace("call $step", "i32.const 0 call_indirect (type $unary)");
    let mixed = Module::load(&image(&edited)).unwrap().with_native(BASELINE);
    assert_eq!(
        invoke(&mixed, Limits::default(), 0),
        (Ok(Some(Value::I32(44))), 1)
    );
}

#[test]
fn untrusted_or_unsupported_operations_never_supply_source() {
    for wat in [
        r#"(module (func (export "score") (param i32) (result i32)
              local.get 0 i32.const 7 i32.add local.get 0 i32.div_s))"#,
        r#"(module (memory 1) (func (param i32) (result i32)
              local.get 0 i32.const 7 i32.add i32.load))"#,
        r#"(module (import "host" "callback" (func $external (param i32) (result i32)))
              (func (param i32) (result i32)
              local.get 0 i32.const 7 i32.add call $external i32.const 2 i32.mul))"#,
    ] {
        let module = Module::load(&image(wat)).unwrap();
        assert_eq!(
            module.native_source(),
            Module::load(&image("(module)")).unwrap().native_source()
        );
        assert_eq!(module.with_native(BASELINE).native_coverage(), (0, 1));
    }
}

#[test]
fn changing_the_callee_signature_cannot_reuse_a_call_site() {
    let edited = ORIGINAL
        .replace(
            "(func $step (export \"step\") (param i32)",
            "(func $step (export \"step\") (param i64)",
        )
        .replace(STEP, "local.get 0 i32.wrap_i64 i32.const 5 i32.mul")
        .replace("call $step", "i64.extend_i32_u call $step");
    let mixed = Module::load(&image(&edited)).unwrap().with_native(BASELINE);
    assert_eq!(
        invoke(&mixed, Limits::default(), 0),
        (Ok(Some(Value::I32(70))), 0)
    );
}
