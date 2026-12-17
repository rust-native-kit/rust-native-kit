#![cfg(feature = "compiler")]

use rnkit_vm::{
    Host, Limits, Module, Trap, ValType,
    Value::{ExternRef, FuncRef, I32, I64},
};

fn images(wat: &str) -> [Module; 2] {
    let bytes = wat::parse_str(wat).unwrap();
    let engine = wasmi::Engine::default();
    wasmi::Module::new(&engine, &bytes[..]).unwrap();
    [Module::compile(&bytes), Module::unoptimized(&bytes)]
        .map(|m| Module::load(&m.unwrap().image().unwrap()).unwrap())
}

#[test]
fn tuple_branches_and_loop_parameters_transfer_parallel_values() {
    for m in images(
        r#"(module
      (func $pair (param i32 i64) (result i32 i64)
        local.get 0 local.get 1 block (param i32 i64) (result i32 i64)
          br 0 end)
      (func (export "tuple") (param i32)(result i32 i64)
        block (result i32 i64)
          i32.const 99 local.get 0 i64.const 7 local.get 0 br_if 0 drop drop drop
          i32.const 6 i64.const -3 call $pair
        end)
      (func (export "swap") (param i32 i32 i32)(result i32 i32)
        local.get 0 local.get 1
        loop (param i32 i32) (result i32 i32)
          local.set 1 local.set 0
          local.get 1 local.get 0
          local.get 2 i32.const 1 i32.sub local.tee 2 br_if 0
        end)
      (func (export "if") (param i32) (result i32 i64)
        i32.const 45 i64.const 22 local.get 0
        if (param i32 i64)(result i32 i64)
          i64.const 1 i64.add
        else drop drop i32.const -1 i64.const 2 end)
      (func (export "switch")(param i32)(result i32 i64)
        block (result i32 i64)
          i32.const 0 i32.const 30 i64.const 31 local.get 0 br_table 0 1
        end)
      (func (export "tail") (result i32 i64)
        i32.const 11 i64.const 41 return_call $pair))"#,
    ) {
        let mut vm = m.instantiate(Limits::default()).unwrap();
        assert_eq!(vm.call("tuple", &[I32(2)]), Err(Trap::Signature));
        for (f, args, a, b) in [
            ("tuple", vec![I32(2)], I32(2), I64(7)),
            ("tuple", vec![I32(0)], I32(6), I64(-3)),
            ("if", vec![I32(1)], I32(45), I64(23)),
            ("if", vec![I32(0)], I32(-1), I64(2)),
            ("switch", vec![I32(0)], I32(30), I64(31)),
            ("switch", vec![I32(-1)], I32(30), I64(31)),
            ("swap", vec![I32(7), I32(8), I32(3)], I32(8), I32(7)),
            ("tail", vec![], I32(11), I64(41)),
        ] {
            assert_eq!(vm.call_multi(f, &args), Ok(vec![a, b]), "{f}");
        }
    }
}

#[test]
fn tail_calls_replace_the_frame_but_keep_fuel_and_host_checks() {
    for m in images(
        r#"(module (type $t (func (param i32)(result i32)))
      (import "h" "done" (func $done(type $t)))
      (table 1 funcref)(elem(i32.const 0) $rec)
      (func $rec(export "run")(type $t)
        local.get 0 i32.eqz if i32.const 41 return_call $done end
        local.get 0 i32.const 1 i32.sub i32.const 0 return_call_indirect (type $t))
      (func (export "wrapper")(result i32) i32.const 4000 call $rec i32.const 3 i32.add)
      (func $spin(export "spin") return_call $spin))"#,
    ) {
        let mut vm = m
            .link(
                Limits {
                    frames: 2,
                    ..Limits::default()
                },
                vec![Host::new(
                    "h",
                    "done",
                    &[ValType::I32],
                    Some(ValType::I32),
                    |v, _| Ok(v[0] + 1),
                )],
            )
            .unwrap();
        assert_eq!(vm.call("wrapper", &[]), Ok(Some(I32(45))));
        let mut low = m
            .link(
                Limits {
                    frames: 1,
                    fuel: 52,
                    ..Limits::default()
                },
                vec![Host::new(
                    "h",
                    "done",
                    &[ValType::I32],
                    Some(ValType::I32),
                    |v, _| Ok(v[0] + 1),
                )],
            )
            .unwrap();
        assert_eq!(low.call("spin", &[]), Err(Trap::Fuel));
    }
}

#[test]
fn table_updates_are_local_checked_and_overlap_safe() {
    for m in images(
        r#"(module (type $t (func (result i32)))
        (table $a 4 5 funcref) (table $b 2 funcref)
        (func $x(result i32) i32.const 7) (func $y(result i32) i32.const 8)
        (elem $e func $x $y)
        (func (export "init") i32.const 0 i32.const 0 i32.const 2 table.init $a $e elem.drop $e)
        (func (export "copy")
          i32.const 1 i32.const 0 i32.const 2 table.copy $a $a
          i32.const 0 i32.const 1 i32.const 2 table.copy $b $a)
        (func (export "load")(param i32)(result i32) local.get 0 call_indirect $b (type $t))
        (func (export "clear")(param i32) i32.const 0 ref.null func local.get 0 table.fill $b)
        (func (export "grow")(result i32) ref.func $y i32.const 1 table.grow $a)
        (func (export "set") i32.const 0 i32.const 4 table.get $a table.set $b)
        (func (export "count")(result i32) table.size $a)
        (func (export "get")(result funcref) i32.const 0 table.get $b))"#,
    ) {
        let mut vm = m.instantiate(Limits::default()).unwrap();
        let mut other = m.instantiate(Limits::default()).unwrap();
        assert_eq!(vm.call("init", &[]), Ok(None));
        assert_eq!(vm.call("init", &[]), Err(Trap::TableBounds));
        assert_eq!(vm.call("copy", &[]), Ok(None));
        assert_eq!(vm.call("load", &[I32(1)]), Ok(Some(I32(8))));
        assert_eq!(vm.call("get", &[]), Ok(Some(FuncRef(Some(0)))));
        assert_eq!(vm.call("clear", &[I32(3)]), Err(Trap::TableBounds));
        assert_eq!(vm.call("load", &[I32(0)]), Ok(Some(I32(7))));
        assert_eq!(vm.call("grow", &[]), Ok(Some(I32(4))));
        assert_eq!(vm.call("grow", &[]), Ok(Some(I32(-1))));
        assert_eq!(vm.call("set", &[]), Ok(None));
        assert_eq!(vm.call("load", &[I32(0)]), Ok(Some(I32(8))));
        assert_eq!(vm.call("clear", &[I32(2)]), Ok(None));
        assert_eq!(vm.call("load", &[I32(0)]), Err(Trap::Uninitialized));
        assert_eq!(other.call("count", &[]), Ok(Some(I32(4))));
        assert_eq!(other.call("init", &[]), Ok(None));
    }
}

#[test]
fn opaque_handles_and_extended_initializers() {
    for m in images(
        r#"(module
        (table 1 externref)
        (global $v i32 (i32.add (i32.const -1) (i32.const 2)))
        (func (export "choose")(param externref)(result externref)
           i32.const 0 local.get 0 table.set
           i32.const 0 table.get ref.null extern global.get $v select (result externref))
        (func (export "null")(result i32) i32.const 0 table.get ref.is_null))"#,
    ) {
        let mut vm = m.instantiate(Limits::default()).unwrap();
        for (v, n) in [
            (ExternRef(u64::MAX.try_into().ok()), 0),
            (ExternRef(None), 1),
        ] {
            assert_eq!(vm.call("choose", &[v]), Ok(Some(v)));
            assert_eq!(vm.call("null", &[]), Ok(Some(I32(n))));
        }
    }
}

#[test]
fn zero_test_select_keeps_side_effects_and_full_width_operands() {
    for m in images(
        r#"(module
        (func (export "eq")(param i64)(result i32)
            i32.const 1 i32.const 2 local.get 0 i64.eqz select)
        (func (export "keep")(param i32)(result i32)
            i32.const 4 i32.const 2 local.get 0 i32.eqz local.tee 0 select local.get 0 i32.add))"#,
    ) {
        let mut vm = m.instantiate(Limits::default()).unwrap();
        assert_eq!(vm.call("eq", &[I64(1 << 40)]), Ok(Some(I32(2))));
        assert_eq!(vm.call("keep", &[I32(0)]), Ok(Some(I32(5))));
    }
}

#[test]
fn imported_resources_are_checked_before_start_and_initialized_in_order() {
    use rnkit_vm::{PAGE, Resource};
    for m in images(
        r#"(module
        (type $cb (func (result i32)))
        (import "app" "base" (global $base i32))
        (import "app" "buffer" (memory 1 3))
        (import "app" "callbacks" (table 1 3 funcref))
        (global $off i32 (i32.add (global.get $base) (i32.const 2)))
        (func $f (type $cb) global.get $off)
        (data (global.get $base) "AB")
        (elem (i32.const 0) $f)
        (func $boot i32.const 9 i32.const 0 call_indirect (type $cb) i32.store8)
        (start $boot)
        (func (export "grow")(result i32) i32.const 1 memory.grow)
        (func (export "more")(result i32) ref.null func i32.const 1 table.grow))"#,
    ) {
        let bind = |ns: &str, name: &str| match (ns, name) {
            ("app", "base") => Some(Resource::Global {
                value: I32(5),
                mutable: false,
            }),
            ("app", "buffer") => Some(Resource::Memory {
                bytes: vec![9; PAGE],
                maximum: Some(2),
                memory64: false,
            }),
            ("app", "callbacks") => Some(Resource::Table {
                element: ValType::FuncRef,
                values: vec![FuncRef(None)],
                maximum: Some(1),
            }),
            _ => None,
        };
        assert!(matches!(
            m.instantiate(Limits::default()),
            Err(Trap::Import)
        ));
        assert!(matches!(
            m.link_resources(Limits::default(), vec![], |ns, n| {
                if n == "buffer" {
                    Some(Resource::Memory {
                        bytes: vec![0; PAGE],
                        maximum: Some(4),
                        memory64: false,
                    })
                } else {
                    bind(ns, n)
                }
            }),
            Err(Trap::Import)
        ));
        let mut vm = m.link_resources(Limits::default(), vec![], bind).unwrap();
        assert_eq!(&vm.memory()[4..10], &[9, 65, 66, 9, 9, 7]);
        assert_eq!(vm.call("grow", &[]), Ok(Some(I32(1))));
        assert_eq!(vm.call("grow", &[]), Ok(Some(I32(-1))));
        assert_eq!(vm.call("more", &[]), Ok(Some(I32(-1))));
    }
}

#[test]
fn memories_keep_their_width_and_share_one_page_budget() {
    for m in images(
        r#"(module
        (memory $a 1 4) (memory $b i64 1 4)
        (data (memory $b)(i64.const 1) "abc")
        (data $bytes "def")
        (func (export "move")
            i64.const 4 i32.const 0 i32.const 3 memory.init $b $bytes
            i32.const 1 i64.const 1 i32.const 6 memory.copy $a $b
            i64.const 1 i32.const 8 i64.const 2 memory.fill $b
            i64.const 12 i32.const 77 i32.store8 $b)
        (func (export "get")(param i64)(result i32) local.get 0 i32.load8_u $b offset=1)
        (func (export "fault") i32.const 1 i64.const 65535 i32.const 2 memory.copy $a $b)
        (func (export "grow64")(param i64)(result i64) local.get 0 memory.grow $b)
        (func (export "size")(result i64) memory.size $b)
        (func (export "grow32")(result i32) i32.const 1 memory.grow $a))"#,
    ) {
        assert!(matches!(
            m.instantiate(Limits {
                pages: 1,
                ..Limits::default()
            }),
            Err(Trap::Bounds)
        ));
        let mut vm = m
            .instantiate(Limits {
                pages: 3,
                ..Limits::default()
            })
            .unwrap();
        assert_eq!(vm.call("move", &[]), Ok(None));
        assert_eq!(vm.call("fault", &[]), Err(Trap::Bounds));
        assert_eq!(&vm.memory()[1..7], b"abcdef");
        assert_eq!(&vm.memory_at(1).unwrap()[1..4], &[8, 8, b'c']);
        assert_eq!(vm.call("get", &[I64(-1)]), Err(Trap::Bounds));
        assert_eq!(vm.call("get", &[I64(1 << 32)]), Err(Trap::Bounds));
        assert_eq!(vm.call("get", &[I64(11)]), Ok(Some(I32(77))));
        assert_eq!(vm.call("grow64", &[I64(1 << 32)]), Ok(Some(I64(-1))));
        assert_eq!(vm.call("grow64", &[I64(1)]), Ok(Some(I64(1))));
        assert_eq!(vm.call("size", &[]), Ok(Some(I64(2))));
        assert_eq!(vm.call("grow32", &[]), Ok(Some(I32(-1))));
        assert_eq!(vm.memory_at(2), None);
    }
}

#[test]
fn multi_result_imports_work_through_direct_calls_tail_calls_and_exports() {
    for m in images(
        r#"(module
        (import "app" "pair" (func $pair (param i32)(result i64 i32)))
        (export "direct" (func $pair))
        (func (export "normal") (result i64 i32) i32.const 9 call $pair)
        (func (export "tail") (result i64 i32) i32.const 9 return_call $pair))"#,
    ) {
        let host = Host::new_multi(
            "app",
            "pair",
            &[ValType::I32],
            &[ValType::I64, ValType::I32],
            |args, _, out| {
                out[0] = args[0] + 1;
                out[1] = u64::MAX;
                Ok(())
            },
        );
        let mut vm = m.link(Limits::default(), vec![host]).unwrap();
        for name in ["normal", "tail", "direct"] {
            let args = if name == "direct" {
                vec![I32(9)]
            } else {
                vec![]
            };
            assert_eq!(vm.call_multi(name, &args), Ok(vec![I64(10), I32(-1)]));
        }
    }
}
