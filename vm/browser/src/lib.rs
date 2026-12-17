//! This harness is only for trusted local fixtures in a fresh browser instance.
#![cfg(target_arch = "wasm32")]
#[path = "../../examples/support/lifecycle.rs"]
mod lifecycle;
#[path = "../../examples/support/mod.rs"]
mod support;

use std::cell::RefCell;
thread_local! {
    static GUEST: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static CASES: RefCell<Option<[support::Case;6]>> = const { RefCell::new(None) };
}

// SAFETY: These three export names are unique within the benchmark module.
#[unsafe(no_mangle)]
pub extern "C" fn guest_buffer(len: usize) -> *mut u8 {
    GUEST.with_borrow_mut(|bytes| {
        bytes.resize(len, 0);
        bytes.as_mut_ptr()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn verify_reader() {
    CASES.with_borrow_mut(|slot| {
        assert!(slot.is_none());
        let bytes = GUEST.take();
        let module = rnkit_vm::Module::compile(&bytes).unwrap();
        lifecycle::verify(&rnkit_vm::Module::load(&module.image().unwrap()).unwrap());
        *slot = Some(support::prepare(&bytes, module));
    });
}
#[unsafe(no_mangle)]
pub extern "C" fn run_batch(index: usize, count: usize) {
    CASES.with_borrow_mut(|cases| cases.as_mut().unwrap()[index](count))
}

#[cfg(feature = "operations")]
#[path = "../../examples/support/operations.rs"]
mod operations;
#[cfg(feature = "operations")]
thread_local! {
    static OPS: RefCell<Option<operations::Operations>> = const { RefCell::new(None) };
}

// SAFETY: Names are unique exports in this local-only harness.
#[cfg(feature = "operations")]
#[unsafe(no_mangle)]
pub extern "C" fn verify_operations() -> usize {
    let suite = operations::Operations::prepare(&GUEST.take());
    let len = suite.len();
    OPS.set(Some(suite));
    len
}

#[cfg(feature = "operations")]
#[unsafe(no_mangle)]
pub extern "C" fn run_operations(case: usize, kit: bool, n: usize) {
    OPS.with_borrow_mut(|slot| slot.as_mut().unwrap().run(case, kit, n));
}
