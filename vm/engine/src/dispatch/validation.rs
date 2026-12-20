use super::*;
use crate::{Limits, Module, Value};

// Compare the exact same RNKB with every grouped path disabled on
// the reference side, including at a partially completed tile.
fn compare(src: &str, tests: &[(i32, Limits)], expect_batch: bool) {
    let reference = Module::compile(&wat::parse_str(src).unwrap()).unwrap();
    let optimized = Module::load(&reference.image().unwrap()).unwrap();
    let mut single = link(&reference.0);
    assert_eq!(!single.batches.is_empty(), expect_batch);
    single.batches.clear();
    single.rolls.clear();
    single.entries.fill(recursion::Entry::General);
    for s in &mut single.steps {
        s.b = 0; // Disable prelinked direct calls too.
        s.run = Kind::slow.handler()
    }
    reference.0.linked.set(single).unwrap();
    for &(arg, limits) in tests {
        let mut a = optimized.instantiate(limits).unwrap();
        let mut b = reference.instantiate(limits).unwrap();
        let call = |v: &mut Instance<'_>| v.call("run", &[Value::I32(arg)]);
        let expected = call(&mut b);
        assert_eq!(call(&mut a), expected, "arg={arg}, {limits:?}");
        assert!(a.memory() == b.memory(), "write boundary at {limits:?}");
    }
}

#[test]
fn bounded_tiles_replay_faults_and_fuel_in_order() {
    let src = r#"(module (memory 1)
          (func (export "run") (param i32) (result i64) (local i32 i64)
            loop
              i32.const 8 local.get 1 i64.extend_i32_u i64.store
              i32.const 8 i64.load
              i32.const 100 local.get 0 local.get 1 i32.sub i32.div_u
              i64.extend_i32_u i64.add local.get 2 i64.add local.set 2
              local.get 1 i32.const 1 i32.add local.tee 1
              i32.const 139 i32.lt_u br_if 0
            end local.get 2))"#;
    let mut tests: Vec<_> = [0, 1, 31, 63, 64, 66, 127, 128, 130, 200]
        .map(|x| (x, Limits::default()))
        .to_vec();
    tests.extend((0..1900).map(|fuel| {
        (
            200,
            Limits {
                fuel,
                ..Limits::default()
            },
        )
    }));
    compare(src, &tests, true)
}

#[test]
fn leaf_calls_preserve_stack_limits_and_argument_slots() {
    for call in ["call $op", "i32.const 0 call_indirect (type $sig)"] {
        let src = format!(
            r#"(module
              (type $sig (func (param i32) (result i32)))
              (table 1 funcref) (elem (i32.const 0) $op)
              (func $op (type $sig) local.get 0 i32.const 19 i32.mul)
              (func (export "run") (param i32) (result i32) (local i32 i32)
                loop
                  local.get 1 local.get 0 i32.add {call} local.get 2 i32.add local.set 2
                  local.get 1 i32.const 1 i32.add local.tee 1
                  i32.const 145 i32.lt_u br_if 0
                end local.get 2))"#
        );
        let mut tests = vec![];
        for registers in 1..10 {
            for frames in 1..=3 {
                tests.push((
                    -8,
                    Limits {
                        registers,
                        frames,
                        ..Limits::default()
                    },
                ));
            }
        }
        tests.extend((0..1600).map(|fuel| {
            (
                i32::MAX,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            )
        }));
        compare(&src, &tests, true);
    }
}

#[test]
fn dependencies_and_unknown_stores_prevent_batching() {
    for body in [
        "local.get 2 local.get 1 i32.add i32.const 3 i32.mul local.set 2",
        "local.get 1 i32.const 3 i32.store",
        "local.get 1 i32.const 1 i32.add local.set 1",
        "i32.const 0 i32.load local.set 2 i32.const 0 i64.const 0 i64.store",
    ] {
        let src = format!(
            r#"(module (memory 1)
              (func (export "run") (param i32) (result i32) (local i32 i32)
                loop {body} local.get 1 i32.const 1 i32.add local.tee 1
                i32.const 97 i32.lt_u br_if 0 end local.get 2))"#
        );
        compare(&src, &[(7, Limits::default())], false);
    }
}

#[test]
fn recursive_folds_charge_logical_depth_and_fuel() {
    let src = r#"(module
          (func $inner (param i32)(result i32)
            local.get 0 i32.eqz if (result i32) i32.const 7 else
              local.get 0 i32.const 2 i32.sub call $inner local.get 0 i32.xor
            end)
          (func (export "run") (param i32)(result i32) local.get 0 call $inner))"#;
    let compiled = Module::compile(&wat::parse_str(src).unwrap()).unwrap();
    assert!(matches!(
        link(&compiled.0).entries[0],
        recursion::Entry::Fold(_)
    ));
    let mut tests = vec![];
    for frames in 1..18 {
        for registers in 1..23 {
            tests.push((
                22,
                Limits {
                    frames,
                    registers,
                    ..Limits::default()
                },
            ));
        }
    }
    tests.extend((0..128).map(|fuel| {
        (
            22,
            Limits {
                fuel,
                ..Limits::default()
            },
        )
    }));
    tests.push((
        23,
        Limits {
            frames: 16,
            ..Limits::default()
        },
    ));
    compare(src, &tests, false);
}

#[test]
fn conditional_sum_counts_only_the_arms_taken() {
    let src = r#"(module
      (func (export "run") (param i32) (result i64) (local i32 i64)
        loop
          local.get 0 local.get 1 i32.xor i32.const 8 i32.and
          if
            local.get 2 i64.const 5 i64.add local.set 2
          else
            local.get 2 i64.const 3 i64.sub local.set 2
          end
          local.get 1 i32.const 1 i32.add local.tee 1
          i32.const 157 i32.lt_u br_if 0
        end local.get 2))"#;
    let tests: Vec<_> = (0..1450)
        .map(|fuel| {
            (
                3,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            )
        })
        .collect();
    compare(src, &tests, true)
}

#[test]
fn ordered_recurrences_keep_the_tail_and_fail_on_division_by_zero() {
    for op in ["i32.div_u", "i32.rotl", "i32.xor", "i32.mul"] {
        let src = format!(
            r#"(module
          (func (export "run") (param i32) (result i32) (local i32 i64)
            i64.const 61 local.set 2
            i32.const 1234 local.set 1
            loop
              local.get 1 local.get 0 i32.const 1 i32.and {op}
              i32.const 1 i32.add local.set 1
              local.get 2 i64.const 1 i64.sub local.tee 2 i64.eqz i32.eqz br_if 0
            end local.get 1))"#
        );
        let m = Module::compile(&wat::parse_str(&src).unwrap()).unwrap();
        assert_eq!(link(&m.0).rolls.len(), 1);
        let mut tests: Vec<_> = (0..430)
            .map(|fuel| {
                (
                    1,
                    Limits {
                        fuel,
                        ..Limits::default()
                    },
                )
            })
            .collect();
        tests.push((0, Limits::default()));
        compare(&src, &tests, false)
    }
}

#[test]
fn dynamic_counts_and_repeated_expressions_preserve_tails() {
    let src = r#"(module
      (func (export "run") (param i32) (result i32) (local i32 i32)
        i32.const 17 local.set 1
        loop
          local.get 1 i32.const 9 i32.mul
          local.get 1 i32.const 9 i32.mul i32.add
          local.get 2 i32.xor local.set 2
          local.get 1 i32.const 1 i32.add local.tee 1
          local.get 0 i32.lt_u br_if 0
        end local.get 2 local.get 1 i32.add))"#;
    let mut tests = Vec::new();
    for n in [0, 1, 16, 17, 18, 80, 81, 82, 144, 145, 146, 379, -1] {
        for fuel in [20, 504, 580, 623, 1033, 1200, 3700] {
            tests.push((
                n,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            ));
        }
    }
    compare(src, &tests, true);
}

#[test]
fn repeated_subproblems_preserve_trap_priority_and_caller_state() {
    let src = r#"(module
       (func $recur (param i32) (result i32)
          local.get 0 i32.const 3 i32.lt_s if local.get 0 return end
          local.get 0 i32.const 1 i32.sub call $recur
          local.get 0 i32.const 2 i32.sub call $recur i32.xor)
       (func (export "run") (param i32) (result i32)
          local.get 0 call $recur local.get 0 call $recur i32.add))"#;
    let module = Module::compile(&wat::parse_str(src).unwrap()).unwrap();
    assert!(matches!(
        link(&module.0).entries[0],
        recursion::Entry::Guard { memoize: true, .. }
    ));
    let mut tests = Vec::new();
    for frames in 2..12 {
        for registers in 2..23 {
            for fuel in [120, 501, 5000] {
                tests.push((
                    9,
                    Limits {
                        frames,
                        registers,
                        fuel,
                        ..Limits::default()
                    },
                ));
            }
        }
    }
    for fuel in 0..950 {
        tests.push((
            8,
            Limits {
                fuel,
                ..Limits::default()
            },
        ));
    }
    compare(src, &tests, false);
}

#[test]
fn mutable_state_and_other_calls_block_reuse() {
    for extra in [
        "global.get 0",
        "i32.const 0 i32.load",
        "call $effect i32.const 1",
    ] {
        let source = format!(
            r#"(module (memory 1) (global (mut i32) (i32.const 0))
          (func $recur (param i32) (result i32)
            local.get 0 i32.const 3 i32.lt_s if local.get 0 return end
            {extra}
            local.get 0 i32.const 1 i32.sub call $recur
            local.get 0 i32.const 2 i32.sub call $recur i32.add i32.add)
          (func $effect i32.const 1 global.set 0))"#
        );
        let m = Module::compile(&wat::parse_str(&source).unwrap()).unwrap();
        assert!(
            !matches!(
                link(&m.0).entries[0],
                recursion::Entry::Guard { memoize: true, .. }
            ),
            "{extra}"
        );
    }
}

#[test]
fn euclidean_loop_preserves_last_move_and_zero_divisor() {
    let source = r#"(module
        (func (export "run") (param i32) (result i32) (local i32 i32)
            i32.const 987 local.set 1
            loop
                local.get 0 local.set 2
                local.get 1 local.get 0 i32.rem_u local.set 0
                local.get 2 local.set 1
                local.get 0 br_if 0
            end
            local.get 2 local.get 1 i32.add))"#;
    let module = Module::compile(&wat::parse_str(source).unwrap()).unwrap();
    assert_eq!(link(&module.0).rolls.len(), 1);
    let mut tests = vec![];
    for x in [0, 1, 610, 987, -1] {
        for fuel in 0..78 {
            tests.push((
                x,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            ));
        }
    }
    compare(source, &tests, false)
}

#[test]
fn partial_groups_do_not_read_or_reduce_inactive_lanes() {
    for reduce in ["i32.add", "i32.xor", "i32.or", "i32.and"] {
        let src = format!(
            r#"(module (memory 1)
          (func (export "run") (param i32) (result i32) (local i32 i32)
            i32.const -1 local.set 2
            loop
              i32.const 65536 local.get 0 i32.sub local.get 1 i32.add
              i32.load8_u
              local.get 1 i32.const 1 i32.or i32.add
              local.get 2 {reduce} local.set 2
              local.get 1 i32.const 1 i32.add local.tee 1
              local.get 0 i32.lt_u br_if 0
            end local.get 2))"#
        );
        let tests: Vec<_> = (1..=161).map(|n| (n, Limits::default())).collect();
        compare(&src, &tests, true)
    }
}

#[test]
fn partial_groups_commit_the_last_store_and_trap_in_original_order() {
    let src = r#"(module (memory 1)
      (func (export "run") (param i32) (result i64) (local i32 i64)
        loop
          i32.const 65528 local.get 1 i64.extend_i32_u i64.store
          i32.const 65528 local.get 1 i32.const 7 i32.add i32.store8
          i32.const 65528 i64.load
          i32.const 97 local.get 0 local.get 1 i32.sub i32.div_u
          i64.extend_i32_u i64.xor local.get 2 i64.add local.set 2
          local.get 1 i32.const 1 i32.add local.tee 1
          i32.const 117 i32.lt_u br_if 0
        end local.get 2))"#;
    let mut tests: Vec<_> = (0..=120).map(|n| (n, Limits::default())).collect();
    for fuel in (0..2500).step_by(7) {
        tests.push((
            118,
            Limits {
                fuel,
                ..Limits::default()
            },
        ));
    }
    compare(src, &tests, true);
}

fn weighted_loop(float: &str, stages: usize, extra: &str) -> String {
    let bits = if float == "f32" { "i32" } else { "i64" };
    let stage = format!(
        "
        local.get $s
        local.get $bias local.get $i i32.add i32.const 3 i32.shr_u {float}.convert_i32_u
        local.get $s {float}.sub local.get $gain {float}.mul {float}.add local.set $s
        local.get $z local.get $s {float}.const -0.35 {float}.mul {float}.add local.set $z"
    );
    let body = stage.repeat(stages);
    format!(
        r#"(module
      (func (export "run") (param $x i32) (result {bits})
        (local $i i32) (local $z {float}) (local $s {float}) (local $bias i32)
        (local $gain {float}) (local $remaining i32)
        local.get $x local.set $bias
        local.get $x {float}.convert_i32_s {float}.const 0.0001 {float}.mul local.set $gain
        i32.const -52 local.set $i
        {float}.const -0.0 local.set $s
        i32.const 34 local.set $remaining
        loop
          {body} {extra}
          local.get $i i32.const 17 i32.add local.set $i
          local.get $remaining i32.const 2 i32.sub local.tee $remaining br_if 0
        end
        local.get $s local.get $z {float}.add {bits}.reinterpret_{float}))"#
    )
}

#[test]
fn float_recurrences_keep_exact_bits_and_budget() {
    for float in ["f32", "f64"] {
        for stages in 1..=4 {
            let source = weighted_loop(float, stages, "");
            let m = Module::compile(&wat::parse_str(&source).unwrap()).unwrap();
            assert_eq!(
                link(&m.0).rolls.len(),
                1,
                "{float} x {stages}: {:?}",
                m.0.code
            );
            let mut tests: Vec<_> = [-321, 0, 1, 773, 1122, i32::MIN, i32::MAX]
                .map(|x| (x, Limits::default()))
                .to_vec();
            for fuel in 0..950 {
                tests.push((
                    172,
                    Limits {
                        fuel,
                        ..Limits::default()
                    },
                ));
            }
            compare(&source, &tests, false);
        }
    }
}

#[test]
fn changing_coefficient_or_possible_fault_blocks_loop_folding() {
    for s in [
        "local.get $gain f64.const 0.1 f64.add local.set $gain",
        "local.get $bias i32.const 1 i32.add local.set $bias",
        "i32.const 12 local.get $x i32.div_u drop",
    ] {
        let source = weighted_loop("f64", 1, s);
        let m = Module::compile(&wat::parse_str(&source).unwrap()).unwrap();
        assert!(link(&m.0).rolls.is_empty());
        compare(
            &source,
            &[(0, Limits::default()), (321, Limits::default())],
            false,
        );
    }
}

fn binary_reduction(combine: &str, neutral: i32, extra: &str) -> String {
    format!(
        r#"(module
      (func $fold (param $d i32) (param $x i32) (result i32) (local $acc i32) (local $n i32)
        local.get $d i32.eqz if local.get $x return end
        i32.const {neutral} local.set $acc
        loop
          local.get $d i32.const 2 i32.sub local.set $n
          local.get $n local.get $x local.get $d i32.rotl call $fold
          local.get $acc {combine} local.set $acc
          {extra}
          local.get $d local.get $x i32.xor local.set $x
          local.get $n local.set $d
          local.get $n br_if 0
        end
        local.get $acc local.get $x {combine})
      (func (export "run") (param i32) (result i32)
         local.get 0 i32.const 173 call $fold))"#
    )
}

#[test]
fn binary_reductions_keep_subtree_cost_and_depth() {
    for (op, id) in [
        ("i32.add", 0),
        ("i32.xor", 0),
        ("i32.and", -1),
        ("i32.or", 0),
        ("i32.mul", 1),
    ] {
        let src = binary_reduction(op, id, "");
        let m = Module::compile(&wat::parse_str(&src).unwrap()).unwrap();
        assert!(
            matches!(link(&m.0).entries[0], recursion::Entry::Tree(_)),
            "{:?}",
            m.0.code
        );
        let mut tests = vec![];
        for d in [0, 1, 2, 4, 8, 10, 12, 18, 128, -2] {
            for frames in [1, 4, 5, 6, 7, 8, 12] {
                for registers in [5, 12, 20, 21, 22, 23, 25, 64] {
                    tests.push((
                        d,
                        Limits {
                            frames,
                            registers,
                            ..Limits::default()
                        },
                    ));
                }
            }
        }
        for fuel in 0..560 {
            tests.push((
                10,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            ));
        }
        compare(&src, &tests, false)
    }
}

#[test]
fn binary_reductions_require_a_pure_body_and_neutral_seed() {
    for src in [
        binary_reduction("i32.add", 2, ""),
        binary_reduction("i32.sub", 0, ""),
        binary_reduction("i32.xor", 0, "i32.const 3 local.get $x i32.div_u drop"),
    ] {
        let m = Module::compile(&wat::parse_str(&src).unwrap()).unwrap();
        assert!(!matches!(link(&m.0).entries[0], recursion::Entry::Tree(_)));
        compare(&src, &[(12, Limits::default())], false)
    }
}

#[test]
fn byte_scan_preserves_early_exit_faults_and_fuel() {
    let src = r#"(module (memory 1) (data (i32.const 65) "b")
        (func (export "run") (param $base i32) (result i32) (local $i i32) (local $n i32)
          i32.const 97 local.set $n
          block loop
            local.get $base local.get $i i32.add i32.load8_u i32.const 98 i32.eq br_if 1
            local.get $i i32.const 1 i32.add local.tee $i local.get $n i32.ne br_if 0
          end end local.get $i))"#;
    let m = Module::compile(&wat::parse_str(src).unwrap()).unwrap();
    assert_eq!(link(&m.0).rolls.len(), 1, "{:?}", m.0.code);
    let mut tests = vec![];
    for arg in [-1, 0, 65, 66, 65500, 65535, 65536] {
        tests.push((arg, Limits::default()));
        tests.extend((0..520).map(|fuel| {
            (
                arg,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            )
        }));
    }
    compare(src, &tests, false);
}

#[test]
fn byte_comparison_preserves_partial_reads_and_callee_limits() {
    let src = r#"(module (memory 1) (data (i32.const 81) "x")
        (func $cmp (param i32 i32 i32) (result i32) (local i32 i32 i32)
          i32.const 0 local.set 3
          block $done
            local.get 2 i32.eqz br_if $done
            block $diff loop $loop
              local.get 0 i32.load8_u local.set 4
              local.get 1 i32.load8_u local.set 5
              local.get 4 local.get 5 i32.ne br_if $diff
              local.get 0 i32.const 1 i32.add local.set 0
              local.get 1 i32.const 1 i32.add local.set 1
              local.get 2 i32.const 1 i32.sub local.tee 2 i32.eqz br_if $done
              br $loop
            end end
            local.get 4 local.get 5 i32.sub local.set 3
          end local.get 3)
        (func (export "run") (param i32) (result i32)
          i32.const 0 i32.const 64 local.get 0 call $cmp))"#;
    let m = Module::compile(&wat::parse_str(src).unwrap()).unwrap();
    assert!(
        matches!(link(&m.0).entries[0], recursion::Entry::Compare(_)),
        "{:?}",
        m.0.code
    );
    let mut tests = vec![];
    for arg in [-1, 0, 1, 16, 17, 18, 23] {
        tests.extend((0..180).map(|fuel| {
            (
                arg,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            )
        }));
        tests.extend((1..15).map(|registers| {
            (
                arg,
                Limits {
                    registers,
                    ..Limits::default()
                },
            )
        }));
        tests.push((
            arg,
            Limits {
                frames: 1,
                ..Limits::default()
            },
        ));
    }
    compare(src, &tests, false);
    compare(&src.replace("const 64", "const 65530"), &tests, false);
    compare(
        &src.replace(
            "local.get 4 local.get 5 i32.sub",
            "local.get 5 local.get 4 i32.sub",
        ),
        &tests,
        false,
    );
}

#[test]
fn independently_transformed_subtrees_preserve_operand_order() {
    let cases = [0, 2, 6, 14, 18, 22].map(|n| (n, Limits::default()));
    for op in [
        "add", "sub", "mul", "and", "or", "xor", "rotl", "rotr", "shl", "shr_u",
    ] {
        for inputs in ["local.get $d local.get $x", "local.get $x local.get $d"] {
            let src = binary_reduction("i32.add", 0, "")
                .replace(
                    "local.get $x local.get $d i32.rotl",
                    &format!("{inputs} i32.{op}"),
                )
                .replace("i32.const 173", "i32.const -1910245431");
            let m = Module::compile(&wat::parse_str(&src).unwrap()).unwrap();
            assert!(
                matches!(link(&m.0).entries[0], recursion::Entry::Tree(_)),
                "{op} {inputs} {:?}",
                m.0.code
            );
            compare(&src, &cases, false);
        }
    }
}

#[test]
fn byte_scan_resumes_in_the_hit_arm_and_checks_full_width_needles() {
    // A byte needle is not implied by the load. 0x141 must not match 'A'.
    let src = r#"(module (memory 1) (data (i32.const 3) "ABCD")
        (func (export "run") (param $needle i32) (result i32)
          (local $base i32) (local $i i32) (local $bound i32)
          i32.const 3 local.set $base
          i32.const -7 local.set $bound
          loop
            block
              local.get $i local.get $base i32.add i32.load8_u local.get $needle i32.ne br_if 0
              i32.const 6 local.get $i i32.store8
              local.get $i return
            end
            local.get $i i32.const 1 i32.add local.tee $i local.get $bound i32.add br_if 0
          end i32.const -1))"#;
    let m = Module::compile(&wat::parse_str(src).unwrap()).unwrap();
    assert_eq!(link(&m.0).rolls.len(), 1, "{:?}", m.0.code);
    let mut cases = vec![];
    for arg in [0, 65, 66, 68, 69, 321, -1] {
        cases.extend((0..70).map(|fuel| {
            (
                arg,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            )
        }));
    }
    compare(src, &cases, false);

    // Changing the needle every trip invalidates the plan.
    let src = src.replace("local.get $needle i32.ne", "local.get $i i32.ne");
    let m = Module::compile(&wat::parse_str(&src).unwrap()).unwrap();
    assert!(link(&m.0).rolls.is_empty());
    compare(&src, &cases, false)
}

#[test]
fn replayed_recurrences_match_wasmi_on_generated_inputs() {
    // Independent oracle for the arithmetic itself. Include all 32 bits of
    // f32 and all 64 bits of f64 in the comparison, without a tolerance.
    let engine = wasmi::Engine::default();
    for float in ["f32", "f64"] {
        for stages in 1..=4 {
            let mut src = weighted_loop(float, stages, "")
                .replace("i32.const 17", "i32.const -3571")
                .replace("i32.const 3 i32.shr_u", "i32.const 34 i32.shr_u")
                .replace("0.0001", "0.00000000011");
            if float == "f32" {
                src = src.replace("(result i32)", "(result i64)").replace(
                    "i32.reinterpret_f32",
                    "i32.reinterpret_f32 i64.extend_i32_u",
                );
            }
            let wasm = wat::parse_str(src).unwrap();
            let code = wasmi::Module::new(&engine, &wasm[..]).unwrap();
            let mut store = wasmi::Store::new(&engine, ());
            let instance = wasmi::Linker::new(&engine)
                .instantiate_and_start(&mut store, &code)
                .unwrap();
            let expected = instance.get_typed_func::<i32, i64>(&store, "run").unwrap();
            let compiled = Module::compile(&wasm).unwrap();
            let replay = Module::load(&compiled.image().unwrap()).unwrap();
            assert_eq!(link(&replay.0).rolls.len(), 1);
            let mut instance = replay.instantiate(Limits::default()).unwrap();
            let run = replay.unary::<i32, i64>("run").unwrap();
            let mut bits = 7341_u32;
            for _ in 0..1024 {
                bits = bits.wrapping_mul(1664525).wrapping_add(1013904223);
                let x = bits as i32;
                let oracle = expected.call(&mut store, x).unwrap();
                assert_eq!(
                    run.call(&mut instance, x),
                    Ok(oracle),
                    "{float} x {stages}, {x}"
                );
            }
        }
    }
}

#[test]
fn byte_accumulation_preserves_the_exit_and_published_cursor() {
    let src = r#"(module (memory 1) (data (i32.const 128) "1324440231243212!")
        (func (export "run") (param $out i32) (result i32)
          (local $base i32) (local $limit i32) (local $i i32)
          (local $acc i32) (local $digit i32)
          i32.const 128 local.set $base
          i32.const 17 local.set $limit
          loop
            block
              local.get $base local.get $i i32.add i32.load8_u
              i32.const 48 i32.sub i32.const 255 i32.and local.tee $digit
              i32.const 5 i32.lt_u br_if 0
              local.get $acc return
            end
            local.get $i i32.const 1 i32.add local.set $i
            local.get $out local.get $i i32.store
            local.get $acc i32.const 5 i32.mul local.get $digit i32.add local.set $acc
            local.get $limit local.get $i i32.ne br_if 0
          end local.get $acc))"#;
    let m = Module::compile(&wat::parse_str(src).unwrap()).unwrap();
    assert_eq!(link(&m.0).rolls.len(), 1, "{:?}", m.0.code);
    let mut cases = vec![];
    // Include an alias with the upcoming input and a faulting store.
    for arg in [0, 125, 128, 132, 142, 65532, 65533, -1] {
        cases.extend((0..195).map(|fuel| {
            (
                arg,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            )
        }));
    }
    compare(src, &cases, false);
    compare(&src.replace("const 17", "const 9"), &cases, false);
    // The digit is part of the result on rejection. Never skip the exit.
    compare(
        &src.replace("local.get $acc return", "local.get $digit return"),
        &cases,
        false,
    );
}

#[test]
fn byte_accumulation_checks_bounds_and_exhaustion_inside_a_prefix() {
    let src = r#"(module (memory 1)
      (data (i32.const 8) "ABCDEFG!")
      (data (i32.const 65528) "ABCDEFGH")
      (func (export "run") (param $ptr i32) (result i32)
        (local $n i32) (local $acc i32) (local $v i32)
        i32.const 12 local.set $n
        i32.const -17 local.set $acc
        loop
          block
            local.get $ptr i32.load8_u i32.const 65 i32.sub local.tee $v
            i32.const 7 i32.le_u br_if 0
            local.get $acc return
          end
          local.get $ptr i32.const 1 i32.add local.set $ptr
          local.get $v local.get $acc i32.const 13 i32.mul i32.add local.set $acc
          local.get $n i32.const 1 i32.sub local.tee $n br_if 0
        end local.get $acc))"#;
    let m = Module::compile(&wat::parse_str(src).unwrap()).unwrap();
    assert_eq!(link(&m.0).rolls.len(), 1, "{:?}", m.0.code);
    let mut cases = vec![];
    for arg in [0, 8, 9, 15, 65528, 65535, -1] {
        cases.extend((0..118).map(|fuel| {
            (
                arg,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            )
        }));
    }
    compare(src, &cases, false);
    let retained = src
        .replace("(local $v i32)", "(local $v i32) (local $product i32)")
        .replace("local.get $acc return", "local.get $product return")
        .replace(
            "local.get $v local.get $acc i32.const 13 i32.mul i32.add",
            "local.get $acc i32.const 13 i32.mul local.tee $product local.get $v i32.add",
        );
    let m = Module::compile(&wat::parse_str(&retained).unwrap()).unwrap();
    assert_eq!(link(&m.0).rolls.len(), 1, "{:?}", m.0.code);
    compare(&retained, &cases, false);
    // A changing bias must not be treated as a constant.
    let varying = src.replace("i32.const 65 i32.sub", "local.get $n i32.sub");
    let m = Module::compile(&wat::parse_str(&varying).unwrap()).unwrap();
    assert!(link(&m.0).rolls.is_empty());
    compare(&varying, &cases, false);
}

#[test]
fn compact_groups_keep_partial_memory_and_budget_boundaries() {
    let src = r#"(module (memory 1)
        (func (export "run") (param $dividend i32) (result i64) (local $i i32) (local $z i64)
         loop
           i32.const 8 local.get $i i64.extend_i32_u i64.store
           i32.const 8 i64.load
           i32.const 97 local.get $dividend local.get $i i32.sub i32.div_u
           i64.extend_i32_u i64.xor local.get $z i64.add local.set $z
           local.get $i i32.const 1 i32.add local.tee $i i32.const 15 i32.lt_u br_if 0
         end local.get $z))"#;
    let mut cases = vec![];
    for x in [0, 4, 5, 7, 8, 9, 14, 15, 16, 70] {
        cases.extend((0..215).map(|fuel| {
            (
                x,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            )
        }));
    }
    compare(src, &cases, true);
    for count in [4, 8, 16, 24, 31, 32, 33, 71] {
        let mut edges: Vec<_> = [count - 1, count, 7, 8, 23, 24, 31, 32, 63, 64]
            .map(|x| (x, Limits::default()))
            .to_vec();
        edges.extend((0..=count as u64 * 16).map(|fuel| {
            (
                count,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            )
        }));
        compare(
            &src.replace("const 15", &format!("const {count}")),
            &edges,
            true,
        );
    }
}

#[test]
fn small_bulk_memory_matches_memmove_and_preserves_fault_order() {
    let src = r#"(module (memory 1) (data (i32.const 0) "abcdefghABCDEFGH01234567")
        (func (export "run") (param $n i32) (result i32)
          i32.const 3 i32.const 0 local.get $n memory.copy
          i32.const 1 i32.const 3 local.get $n memory.copy
          i32.const 65510 i32.const 255 local.get $n memory.fill
          i32.const 2 i32.load))"#;
    let mut cases = vec![];
    for n in [0, 1, 6, 25, 26, 27, 63, 64, 65, 130, 65534, -1] {
        cases.extend((0..30).map(|fuel| {
            (
                n,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            )
        }));
    }
    compare(src, &cases, false);
    compare(
        &src.replace("const 3 i32.const 0", "const 3 i32.const 65530"),
        &cases,
        false,
    );
}

#[test]
fn table_payloads_and_signed_loads_keep_their_width() {
    let src = r#"(module (memory 1) (data (i32.const 0) "\ff\80\aa\fe\7f")
        (func (export "run") (param i32) (result i32)
            block (result i32)
              block (result i32)
                local.get 0 i32.load8_s local.get 0 br_table 0 1 1
              end
              i32.const 0 i32.load16_s i32.xor
            end))"#;
    let mut tests = vec![];
    for arg in [0, 1, 2, 3, 4, 65534, 65535, 65536, -1] {
        tests.extend((0..15).map(|fuel| {
            (
                arg,
                Limits {
                    fuel,
                    ..Limits::default()
                },
            )
        }));
    }
    for width in ["8", "16"] {
        let s = src.replace("load8_s", &format!("load{width}_s"));
        compare(&s, &tests, false);
    }
    for width in ["8", "16", "32"] {
        let s = src
            .replace("load8_s", &format!("load{width}_s"))
            .replace("(result i32)", "(result i64)")
            .replace("i32.load", "i64.load")
            .replace("i32.xor", "i64.xor");
        compare(&s, &tests, false);
    }
}

#[test]
fn direct_calls_cache_only_representable_guest_frames() {
    let source = format!(
        r#"(module
        (import "host" "id" (func $id (param i32) (result i32)))
        (func $small (param i32) (result i32) (local {}) local.get 0)
        (func $wide (param i32) (result i32) (local {}) local.get 0)
        (func (export "run") (param i32) (result i32)
          local.get 0 call $small call $wide call $id))"#,
        // Each frame also holds one parameter and a return slot.
        "i32 ".repeat(253),
        "i32 ".repeat(254)
    );
    let module = Module::compile(&wat::parse_str(source).unwrap()).unwrap();
    let linked = link(&module.0);
    assert_eq!(module.0.functions[1].registers, 255);
    assert_eq!(module.0.functions[2].registers, 256);
    let mut checked = vec![];
    for (pc, op) in module.0.code.iter().enumerate() {
        if let Op::Call(i, _) = *op {
            let target = linked.direct(pc);
            checked.push((i, target.is_some()));
            if let Some((entry, layout)) = target {
                assert_eq!(entry, module.0.functions[i as usize].entry as usize);
                assert_eq!(
                    (layout.params, layout.locals, layout.registers),
                    (1, 254, 255)
                );
            }
        }
    }
    assert_eq!(checked, [(1, true), (2, false), (0, false)]);
}

#[test]
fn direct_calls_zero_reused_locals_and_honor_frame_and_fuel_limits() {
    // Both calls use the same argument window. A stale local would change
    // the second result. Nine extra locals also incur an extra fuel charge.
    let source = r#"(module
        (func $f (param i32 i32) (result i32) (local i32 i32 i32 i32 i32 i32 i32 i32 i32)
          local.get 0 local.get 1 i32.add local.get 10 i32.add
          local.get 0 local.set 10)
        (func (export "run") (param i32) (result i32)
          local.get 0 i32.const 5 call $f i32.const 7 call $f))"#;
    let module = Module::compile(&wat::parse_str(source).unwrap()).unwrap();
    let mut vm = module.instantiate(Limits::default()).unwrap();
    for x in [41, 0, -1] {
        assert_eq!(
            vm.call("run", &[Value::I32(x)]),
            Ok(Some(Value::I32(x + 12)))
        );
    }
    let mut tests = vec![];
    for fuel in 0..32 {
        for frames in 1..=2 {
            for registers in 10..=17 {
                tests.push((
                    41,
                    Limits {
                        fuel,
                        frames,
                        registers,
                        ..Limits::default()
                    },
                ));
            }
        }
    }
    compare(source, &tests, false);
}
