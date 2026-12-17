use rnkit_vm::{Limits, Module, Trap, Value, Value::I32};

fn variants(wat: &str) -> [Module; 3] {
    let bytes = wat::parse_str(wat).unwrap();
    let optimized = Module::compile(&bytes).unwrap();
    let replay = Module::load(&optimized.image().unwrap()).unwrap();
    [Module::unoptimized(&bytes).unwrap(), optimized, replay]
}

#[test]
fn constant_chain_and_dead_stores_collapse_to_a_single_result() {
    let programs = variants(
        r#"(module
        (func (export "run") (result i32) (local i32)
            i32.const 123 local.set 0
            i32.const -1 i32.const 5 i32.add local.set 0
            local.get 0 i32.const 10 i32.mul i32.const 2 i32.add))"#,
    );
    assert_eq!(programs[1].instruction_count(), 2);
    for program in programs {
        let mut vm = program.instantiate(Limits::default()).unwrap();
        assert_eq!(vm.call("run", &[]), Ok(Some(I32(42))));
    }
}

#[test]
fn aliases_stop_at_writes_calls_loops_and_branch_joins() {
    let programs = variants(
        r#"(module
        (func $inc (param i32) (result i32) local.get 0 i32.const 1 i32.add)
        (func (export "run") (param i32) (result i32) (local i32 i32)
            local.get 0 local.set 1
            i32.const 5 local.set 0
            local.get 1
            if (result i32)
                local.get 0 call $inc
            else
                i32.const 12
            end
            local.set 2
            loop
                local.get 2 i32.const 1 i32.sub local.tee 2
                br_if 0
            end
            local.get 1 local.get 0 i32.add local.get 2 i32.add)
        (func (export "choose") (param i32) (result i32)
            block (result i32)
                block (result i32)
                    i32.const 41 local.get 0 br_table 0 1
                end
                i32.const 1 i32.add
            end))"#,
    );
    for program in programs {
        let mut vm = program.instantiate(Limits::default()).unwrap();
        for x in [0, 1, 12, -1, i32::MAX] {
            assert_eq!(vm.call("run", &[I32(x)]), Ok(Some(I32(x.wrapping_add(5)))));
            assert_eq!(
                vm.call("choose", &[I32(x)]),
                Ok(Some(I32(if x == 0 { 42 } else { 41 })))
            );
        }
    }
}

#[test]
fn dead_values_can_trap_and_memory_offsets_do_not_wrap() {
    for program in variants(
        r#"(module (memory 1)
        (func (export "zero") (result i32)
            i32.const 0 i32.const 7 i32.store8
            i32.const 2 i32.const 0 i32.div_u drop
            i32.const 0 i32.const 8 i32.store8 i32.const 1)
        (func (export "overflow")
            i32.const -2147483648 i32.const -1 i32.div_s drop)
        (func (export "nan") f64.const nan i32.trunc_f64_s drop)
        (func (export "load") (local i32)
            i32.const -1 local.set 0 local.get 0 i32.load8_u offset=1 drop)
        (func (export "wrapped") (result i32)
            i32.const -1 i32.const 1 i32.add i32.load8_u)
        (func (export "grow") (result i32)
            i32.const 1 memory.grow drop memory.size))"#,
    ) {
        let mut vm = program.instantiate(Limits::default()).unwrap();
        assert_eq!(vm.call("zero", &[]), Err(Trap::DivisionByZero));
        assert_eq!(vm.call("overflow", &[]), Err(Trap::IntegerOverflow));
        assert_eq!(vm.call("nan", &[]), Err(Trap::InvalidConversion));
        assert_eq!(vm.call("load", &[]), Err(Trap::Bounds));
        assert_eq!(vm.call("wrapped", &[]), Ok(Some(I32(7))));
        assert_eq!(vm.call("grow", &[]), Ok(Some(I32(2))));
    }
}

#[test]
fn fast_guard_respects_recursion_stack_and_fuel_limits() {
    let programs = variants(
        r#"(module
        (func $leaf (param i32) (result i32)
            local.get 0 i32.const 2 i32.lt_s if local.get 0 return end
            local.get 0 i32.const 1 i32.sub call $leaf)
        (func (export "run") (param i32) (result i32) local.get 0 call $leaf))"#,
    );
    for program in &programs[1..] {
        let call = |limits: Limits, x: i32| -> Result<Option<Value>, Trap> {
            program.instantiate(limits).unwrap().call("run", &[I32(x)])
        };
        let normal = Limits::default();
        assert_eq!(call(normal, 5), Ok(Some(I32(1))));
        assert_eq!(
            call(
                Limits {
                    frames: 1,
                    ..normal
                },
                1
            ),
            Err(Trap::Stack)
        );
        assert_eq!(
            call(
                Limits {
                    frames: 2,
                    ..normal
                },
                1
            ),
            Ok(Some(I32(1)))
        );
        assert_eq!(
            call(
                Limits {
                    frames: 2,
                    ..normal
                },
                2
            ),
            Err(Trap::Stack)
        );
        assert_eq!(
            call(
                Limits {
                    registers: 2,
                    ..normal
                },
                1
            ),
            Err(Trap::Stack)
        );
        let required = (1..40)
            .find(|&fuel| call(Limits { fuel, ..normal }, 1).is_ok())
            .unwrap();
        assert_eq!(
            call(
                Limits {
                    fuel: required - 1,
                    ..normal
                },
                1
            ),
            Err(Trap::Fuel)
        );
    }
}

#[test]
fn linked_float_operations_keep_separate_rounding_and_signed_zero() {
    use Value::F64;
    for program in variants(
        r#"(module
        (func (export "scale") (param f64 f64 f64) (result f64)
            local.get 0 local.get 1 f64.mul local.get 2 f64.add)
        (func (export "bits") (param f64) (result i64)
            local.get 0 f64.neg i64.reinterpret_f64)
        (func (export "int") (param f64) (result i32)
            local.get 0 i32.trunc_f64_s))"#,
    ) {
        let mut vm = program.instantiate(Limits::default()).unwrap();
        // The product rounds to one. Contracting to a fused multiply-add
        // would instead leave a small negative residual.
        let dx = 2.0f64.powi(-30);
        assert_eq!(
            vm.call("scale", &[F64(1.0 + dx), F64(1.0 - dx), F64(-1.0)]),
            Ok(Some(F64(0.0)))
        );
        assert_eq!(vm.call("bits", &[F64(0.0)]), Ok(Some(Value::I64(i64::MIN))));
        assert_eq!(
            vm.call("int", &[F64(f64::NAN)]),
            Err(Trap::InvalidConversion)
        );
        assert_eq!(
            vm.call("int", &[F64(f64::INFINITY)]),
            Err(Trap::IntegerOverflow)
        );
    }
}
