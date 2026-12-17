//! Observable behavior during installation of a local application image.
use rnkit_vm::{Host, Limits, Module, Trap, Value::I32};
use std::{cell::Cell, rc::Rc};

fn images(text: &str) -> [Module; 2] {
    let bytes = wat::parse_str(text).unwrap();
    [Module::compile, Module::unoptimized].map(|compile| {
        let m = compile(&bytes).unwrap();
        Module::load(&m.image().unwrap()).unwrap()
    })
}

#[test]
fn startup_sees_resources_and_runs_once_per_window_like_wasmi() {
    let text = r#"(module
        (memory (export "memory") 1)
        (data (i32.const 0) "A")
        (data $title "reader")
        (global $opens (mut i32) (i32.const 0))
        (func $load
          global.get $opens i32.const 1 i32.add global.set $opens
          i32.const 1 i32.const 0 i32.load8_u i32.const 65 i32.sub
          i32.const 6 memory.init $title data.drop $title)
        (start $load)
        (func (export "opens") (result i32) global.get $opens)
        (func (export "again") i32.const 1 i32.const 0 i32.const 1 memory.init $title))"#;
    let engine = wasmi::Engine::default();
    let guest = wasmi::Module::new(&engine, &wat::parse_str(text).unwrap()[..]).unwrap();
    let mut store = wasmi::Store::new(&engine, ());
    let reference = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut store, &guest)
        .unwrap();
    let memory = reference.get_memory(&store, "memory").unwrap();
    assert_eq!(&memory.data(&store)[..7], b"Areader");
    assert!(
        reference
            .get_typed_func::<(), ()>(&store, "again")
            .unwrap()
            .call(&mut store, ())
            .is_err()
    );
    for module in images(text) {
        assert!(module.has_start());
        for _ in 0..2 {
            let mut app = module.instantiate(Limits::default()).unwrap();
            assert_eq!(app.memory(), memory.data(&store));
            assert_eq!(app.call("opens", &[]), Ok(Some(I32(1))));
            assert_eq!(app.call("again", &[]), Err(Trap::Bounds));
            assert_eq!(app.call("opens", &[]), Ok(Some(I32(1))));
            app.memory_mut()[0] = 0;
        }
    }
}

#[test]
fn host_start_only_runs_after_linking_and_memory_initialization() {
    for module in images(
        r#"(module
        (import "app" "ready" (func $ready))
        (memory 1) (data (i32.const 0) "ok") (start $ready))"#,
    ) {
        let count = Rc::new(Cell::new(0));
        let binding = || {
            let count = count.clone();
            Host::new("app", "ready", &[], None, move |_, memory| {
                assert_eq!(&memory[..2], b"ok");
                count.set(count.get() + 1);
                Ok(0)
            })
        };
        assert!(matches!(
            module.instantiate(Limits::default()),
            Err(Trap::Import)
        ));
        assert!(matches!(
            module.link(
                Limits {
                    fuel: 0,
                    ..Limits::default()
                },
                vec![binding()]
            ),
            Err(Trap::Fuel)
        ));
        assert_eq!(count.get(), 0);
        module.link(Limits::default(), vec![binding()]).unwrap();
        assert_eq!(count.get(), 1);
        let bad = Host::new("app", "ready", &[], None, |_, _| Err(Trap::Host));
        assert!(matches!(
            module.link(Limits::default(), vec![bad]),
            Err(Trap::Host)
        ));
    }
    for module in images(
        r#"(module (import "app" "ready" (func $ready))
        (memory 1) (data (i32.const 65535) "xx") (start $ready))"#,
    ) {
        let host = Host::new("app", "ready", &[], None, |_, _| {
            panic!("called before data was ready")
        });
        assert!(matches!(
            module.link(Limits::default(), vec![host]),
            Err(Trap::Bounds)
        ));
    }
}

#[test]
fn a_failed_start_never_returns_a_partly_initialized_instance() {
    for (body, error) in [
        ("unreachable", Trap::Unreachable),
        ("loop br 0 end", Trap::Fuel),
        ("call $main", Trap::Stack),
    ] {
        for m in images(&format!("(module (func $main {body}) (start $main))")) {
            let result = m.instantiate(Limits {
                frames: 4,
                fuel: 32,
                ..Limits::default()
            });
            assert_eq!(result.err(), Some(error));
        }
    }
}

#[test]
fn resources_are_local_to_the_instance_and_out_of_bounds_copies_are_atomic() {
    for m in images(
        r#"(module
        (memory 1 2)
        (data (i32.const 0) "X") (data $asset "abcdef")
        (func (export "init") (param i32 i32 i32)
          local.get 0 local.get 1 local.get 2 memory.init $asset)
        (func (export "grow") i32.const 1 memory.grow drop)
        (func (export "active") i32.const 0 i32.const 0 i32.const 1 memory.init 0)
        (func (export "drop") data.drop $asset))"#,
    ) {
        let mut a = m.instantiate(Limits::default()).unwrap();
        let mut b = m.instantiate(Limits::default()).unwrap();
        assert_eq!(a.call("active", &[]), Err(Trap::Bounds));
        for (dst, src, len) in [(0, 5, 2), (65535, 0, 2), (0, -1, 0), (-1, 0, 0), (0, 0, -1)] {
            assert_eq!(
                a.call("init", &[I32(dst), I32(src), I32(len)]),
                Err(Trap::Bounds)
            );
            assert_eq!(a.memory(), b.memory());
        }
        assert_eq!(a.call("init", &[I32(65536), I32(6), I32(0)]), Ok(None));
        for _ in 0..2 {
            a.call("drop", &[]).unwrap();
        }
        assert_eq!(a.call("init", &[I32(65536), I32(0), I32(0)]), Ok(None));
        assert_eq!(a.call("init", &[I32(0), I32(1), I32(0)]), Err(Trap::Bounds));
        assert_eq!(a.call("init", &[I32(0), I32(0), I32(1)]), Err(Trap::Bounds));
        b.call("grow", &[]).unwrap();
        b.call("init", &[I32(65535), I32(1), I32(3)]).unwrap();
        assert_eq!(&b.memory()[65535..65538], b"bcd");
    }
}

#[test]
fn resource_copy_checks_budget_before_mutating_guest_memory() {
    let text = format!(
        r#"(module (memory 1) (data "{}")
        (func (export "load") (param i32 i32 i32)
        local.get 0 local.get 1 local.get 2 memory.init 0))"#,
        "x".repeat(4096)
    );
    for m in images(&text) {
        let mut vm = m
            .instantiate(Limits {
                fuel: 16,
                ..Limits::default()
            })
            .unwrap();
        assert_eq!(
            vm.call("load", &[I32(0), I32(0), I32(4096)]),
            Err(Trap::Fuel)
        );
        assert!(vm.memory().iter().all(|&x| x == 0));
        vm.call("load", &[I32(0), I32(0), I32(2)]).unwrap();
        assert_eq!(&vm.memory()[..2], b"xx");
    }
}

#[test]
fn reordered_imports_resolve_by_name_before_start() {
    for imports in [
        r#"(import "app" "ready" (func $ready)) (import "app" "next" (func $next (result i32)))"#,
        r#"(import "app" "next" (func $next (result i32))) (import "app" "ready" (func $ready))"#,
    ] {
        for m in images(&format!(
            r#"(module {imports} (start $ready)
            (func (export "page") (result i32) call $next))"#
        )) {
            let started = Rc::new(Cell::new(false));
            let resolver = |namespace: &str, name: &str| {
                let started = started.clone();
                match (namespace, name) {
                    ("app", "ready") => Some(Host::new(namespace, name, &[], None, move |_, _| {
                        started.set(true);
                        Ok(0)
                    })),
                    ("app", "next") => Some(Host::new(
                        namespace,
                        name,
                        &[],
                        Some(rnkit_vm::ValType::I32),
                        |_, _| Ok(2),
                    )),
                    _ => None,
                }
            };
            let missing = m.link_with(Limits::default(), |ns, name| {
                if name == "ready" {
                    resolver(ns, name)
                } else {
                    None
                }
            });
            assert!(matches!(missing, Err(Trap::Import)));
            assert!(!started.get());
            let mut vm = m.link_with(Limits::default(), resolver).unwrap();
            assert!(started.get());
            assert_eq!(vm.call("page", &[]), Ok(Some(I32(2))));
        }
    }
}
