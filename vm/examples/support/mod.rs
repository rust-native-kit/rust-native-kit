//! Differential execution and warm, end-to-end RNKit event measurement.
use rnkit_vm::{Instance, Limits, Module, Value};
use rnkit_vm_reader::{Command, Hosted, Reader, encode};
use std::{hint::black_box, sync::OnceLock};

fn batch(memory: &[u8], descriptor: u64) -> &[u8] {
    let start = descriptor as u32 as usize;
    let size = (descriptor >> 32) as usize;
    &memory[start..][..size]
}
fn event(vm: &mut Instance<'_>, id: u64) -> u64 {
    let Some(Value::I64(n)) = vm.call("run_event", &[Value::I64(id as i64)]).unwrap() else {
        panic!("invalid ABI")
    };
    n as u64
}

pub type Case = Box<dyn FnMut(usize)>;

fn taps(next: u64, prev: u64, mut tap: impl FnMut(u64) + 'static) -> Case {
    let mut ids = [next, prev].into_iter().cycle();
    Box::new(move |count| {
        for _ in 0..count {
            tap(black_box(ids.next().unwrap()));
        }
    })
}

// Each process or browser instance loads one fixture. Both runners use
// exactly the same guest, oracle, input sequence and timed work.
pub fn prepare(bytes: &[u8], module: Module) -> [Case; 6] {
    static PROGRAM: OnceLock<Module> = OnceLock::new();
    static PLAIN: OnceLock<Module> = OnceLock::new();
    let program = PROGRAM.get_or_init(|| Module::load(&module.image().unwrap()).unwrap());
    let baseline = PLAIN.get_or_init(|| Module::unoptimized(bytes).unwrap());
    let mut vm = program.instantiate(Limits::default()).unwrap();
    let mut plain = baseline.instantiate(Limits::default()).unwrap();
    let mut native = Reader::default();
    let engine = wasmi::Engine::default();
    let reference = wasmi::Module::new(&engine, bytes).unwrap();
    let mut store = wasmi::Store::new(&engine, ());
    let foreign = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut store, &reference)
        .unwrap();
    let run = foreign
        .get_typed_func::<i64, i64>(&store, "run_event")
        .unwrap();
    let memory = foreign.get_memory(&store, "memory").unwrap();
    let mut projected = program.instantiate(Limits::default()).unwrap();
    let model = program.unary::<i32, i64>("update").unwrap();
    let (host, first) =
        Hosted::mount(move |delta| model.call(&mut projected, delta).unwrap() as u64);
    let mut foreign_store = wasmi::Store::new(&engine, ());
    let state = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut foreign_store, &reference)
        .unwrap();
    let update = state
        .get_typed_func::<i32, i64>(&foreign_store, "update")
        .unwrap();
    let (other, first_ref) =
        Hosted::mount(move |delta| update.call(&mut foreign_store, delta).unwrap() as u64);
    let initial = native.dispatch(0);
    assert_eq!(encode(&first), encode(&initial));
    assert_eq!(encode(&first_ref), encode(&initial));
    let find = |name: &str| {
        initial
            .iter()
            .find_map(|op| match op {
                Command::Text(id, t) if &**t == name => Some(*id),
                _ => None,
            })
            .unwrap()
    };
    let next = find("Next page");
    let prev = find("Previous page");
    let mut events = vec![0, prev];
    events.extend([next; 12]);
    events.extend([prev; 12]);
    events.push(u64::MAX);
    for (step, id) in events.iter().copied().enumerate() {
        let ops = if step == 0 {
            initial.clone()
        } else {
            native.dispatch(id)
        };
        let expected = encode(&ops);
        if step > 0 {
            assert_eq!(host.press(id), expected, "hosted RNKit at {step}");
            assert_eq!(other.press(id), expected, "hosted wasmi at {step}");
        }
        if step == 2 {
            assert!(
                ops.iter()
                    .any(|c| matches!(c,Command::Text(_,s) if s.starts_with("2 / ")))
            )
        }
        let desc = run.call(&mut store, id as i64).unwrap();
        assert_eq!(
            batch(memory.data(&store), desc as u64),
            expected,
            "wasmi at {step}"
        );
        for current in [&mut plain, &mut vm] {
            let desc = event(current, id);
            assert_eq!(batch(current.memory(), desc), expected, "RNKit at {step}");
        }
    }

    [
        taps(next, prev, move |id| {
            black_box(encode(&native.dispatch(id)));
        }),
        taps(next, prev, move |id| {
            black_box(other.press(id));
        }),
        taps(next, prev, move |id| {
            black_box(host.press(id));
        }),
        taps(next, prev, move |id| {
            let d = run.call(&mut store, id as i64).unwrap();
            black_box(batch(memory.data(&store), d as u64));
        }),
        taps(next, prev, move |id| {
            let d = event(&mut plain, id);
            black_box(batch(plain.memory(), d));
        }),
        taps(next, prev, move |id| {
            let d = event(&mut vm, id);
            black_box(batch(vm.memory(), d));
        }),
    ]
}
