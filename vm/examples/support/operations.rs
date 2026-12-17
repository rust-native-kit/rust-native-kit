//! The native and browser drivers share one verified, trusted fixture.
//! Compilation, instantiation, binding, and correctness checks are untimed.
use rnkit_vm::{Limits, Module, Trap, Unary};
use std::{hint::black_box, sync::OnceLock};

pub struct Operations {
    rnkit: rnkit_vm::Instance<'static>,
    kit: Vec<Unary<'static, i32, i64>>,
    store: wasmi::Store<()>,
    reference: Vec<wasmi::TypedFunc<i32, i64>>,
}

fn fault(error: wasmi::Error) -> Trap {
    use wasmi::TrapCode::*;
    match error.as_trap_code().expect("unexpected reference error") {
        UnreachableCodeReached => Trap::Unreachable,
        MemoryOutOfBounds => Trap::Bounds,
        IndirectCallToNull => Trap::Uninitialized,
        IntegerDivisionByZero => Trap::DivisionByZero,
        IntegerOverflow => Trap::IntegerOverflow,
        BadConversionToInteger => Trap::InvalidConversion,
        other => panic!("unexpected reference trap {other:?}"),
    }
}

fn callback() -> rnkit_vm::Host {
    use rnkit_vm::ValType::I32;
    rnkit_vm::Host::new("app", "next", &[I32], Some(I32), |args, _| {
        Ok(args[0].wrapping_add(1))
    })
}

impl Operations {
    pub fn prepare(bytes: &[u8]) -> Self {
        static PROGRAM: OnceLock<Module> = OnceLock::new();
        let program = Module::compile(bytes).unwrap();
        PROGRAM
            .set(Module::load(&program.image().unwrap()).unwrap())
            .expect("one suite per process");
        let module = PROGRAM.get().unwrap();
        let plain_module = Module::unoptimized(bytes).unwrap();
        let link = |m: &'static Module| m.link(Limits::default(), vec![callback()]).unwrap();
        let mut rnkit = link(module);
        let mut plain = plain_module
            .link(Limits::default(), vec![callback()])
            .unwrap();
        let engine = wasmi::Engine::default();
        let mut store = wasmi::Store::new(&engine, ());
        let m = wasmi::Module::new(&engine, bytes).unwrap();
        let mut linker = wasmi::Linker::new(&engine);
        linker
            .func_wrap("app", "next", |x: i32| x.wrapping_add(1))
            .unwrap();
        let instance = linker.instantiate_and_start(&mut store, &m).unwrap();
        let memory = instance.get_memory(&store, "memory").unwrap();
        let mut kit = Vec::new();
        let mut reference = Vec::new();
        for i in 0.. {
            let name = format!("op{i}");
            if instance.get_func(&store, &name).is_none() {
                break;
            }
            let w = instance.get_typed_func::<i32, i64>(&store, &name).unwrap();
            let f = module.unary::<i32, i64>(&name).unwrap();
            let g = plain_module.unary::<i32, i64>(&name).unwrap();
            for x in 0..256 {
                let expected = w.call(&mut store, x).map_err(fault);
                assert_eq!(f.call(&mut rnkit, x), expected, "optimized {name}({x})");
                assert_eq!(g.call(&mut plain, x), expected, "plain {name}({x})");
            }
            for mem in [rnkit.memory(), plain.memory()] {
                assert!(memory.data(&store) == mem, "memory mismatch at {name}");
            }
            kit.push(f);
            reference.push(w);
        }
        // Check real growth and growth past the maximum, off the timer.
        let grow = instance.get_typed_func::<i32, i64>(&store, "grow").unwrap();
        let kit_grow = module.unary::<i32, i64>("grow").unwrap();
        let plain_grow = plain_module.unary::<i32, i64>("grow").unwrap();
        for expected in [1, -1] {
            assert_eq!(grow.call(&mut store, 1).unwrap(), expected);
            assert_eq!(kit_grow.call(&mut rnkit, 1).unwrap(), expected);
            assert_eq!(plain_grow.call(&mut plain, 1).unwrap(), expected);
            assert!(rnkit.memory() == memory.data(&store) && rnkit.memory() == plain.memory());
        }
        assert!(!kit.is_empty());
        Self {
            rnkit,
            kit,
            store,
            reference,
        }
    }
    pub fn len(&self) -> usize {
        self.kit.len()
    }
    #[cfg(test)]
    #[allow(dead_code)] // Only the coverage test receives the case manifest.
    pub fn check_after_growth(&mut self, i: usize, name: &str) {
        let trap = match name {
            "unreachable" => Some(Trap::Unreachable),
            "table_miss" => Some(Trap::Uninitialized),
            "bounds" => Some(Trap::Bounds),
            "div_zero" => Some(Trap::DivisionByZero),
            "int_overflow" => Some(Trap::IntegerOverflow),
            "float_invalid" => Some(Trap::InvalidConversion),
            _ => None,
        };
        let expected = self.reference[i].call(&mut self.store, 17).map_err(fault);
        assert_eq!(self.kit[i].call(&mut self.rnkit, 17), expected, "{name}");
        assert_eq!(expected.err(), trap, "trap changed after growth at {name}");
    }
    pub fn run(&mut self, index: usize, use_kit: bool, n: usize) {
        if use_kit {
            let f = &self.kit[index];
            for i in 0..n {
                let _ = black_box(f.call(&mut self.rnkit, black_box((i & 255) as i32)));
            }
        } else {
            let f = &self.reference[index];
            for i in 0..n {
                let _ = black_box(f.call(&mut self.store, black_box((i & 255) as i32)));
            }
        }
    }
}
