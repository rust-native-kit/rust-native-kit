//! This cdylib links the application's library, including its actual app() entry.
use rnkit_vm_bridge::{Input, encode};
use rust_native::{__private::vm_state, Connections};
use std::cell::RefCell;

thread_local! {
    #[cfg(feature="properties")]
    static LIVE: RefCell<Option<rust_native::__private::live::Root>> = const { RefCell::new(None) };
    static REPORT: RefCell<Option<rust_native::WindowReport>> = const { RefCell::new(None) };
    static APP: RefCell<(Connections, u64)> = RefCell::default();
    static BATCH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static STATE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn publish(slot: &'static std::thread::LocalKey<RefCell<Vec<u8>>>, bytes: Vec<u8>) -> u64 {
    let word = bytes.as_ptr() as u64 | (bytes.len() as u64) << 32;
    slot.replace(bytes);
    word
}

#[unsafe(no_mangle)]
pub extern "C" fn prepare_input(len: u32) -> u32 {
    publish(&INPUT, vec![0; len as usize]) as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn input() -> u64 {
    APP.with_borrow(|(ui, key)| {
        publish(
            &BATCH,
            Input::dispatch_with(
                &INPUT.take(),
                ui,
                *key,
                |metrics| {
                    if let Some(report) = REPORT.with_borrow(Clone::clone) {
                        report(metrics);
                    }
                },
                |body| {
                    #[cfg(feature = "properties")]
                    {
                        rust_native::__private::live::apply_guest(body)
                    }
                    #[cfg(not(feature = "properties"))]
                    {
                        let _ = body;
                        false
                    }
                },
            )
            .map(encode)
            .unwrap_or_else(|| vec![0]),
        )
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn prepare_state(len: u32) -> u32 {
    publish(&STATE, vec![0; len as usize]) as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn save_state() -> u64 {
    publish(&STATE, vm_state::snapshot())
}

#[unsafe(no_mangle)]
pub extern "C" fn run_event(id: u64) -> u64 {
    APP.with_borrow_mut(|(ui, key)| {
        let commands = if id == 0 {
            #[cfg(feature = "properties")]
            {
                let wake: std::rc::Rc<dyn Fn()> = std::rc::Rc::new(|| {});
                rust_native::__private::live::host_build(Some("vm-guest"));
                LIVE.replace(Some(rust_native::__private::live::register(
                    None,
                    std::rc::Rc::downgrade(&wake),
                )));
            }
            vm_state::begin(&STATE.take());
            let source = rust_native::WindowSource::new(|report| {
                REPORT.replace(Some(report));
            });
            let (window, commands) = ui.open_in(app::app(), Some(source), |_| {});
            *key = window;
            vm_state::finish();
            commands
        } else {
            ui.press(*key, id).unwrap_or_default()
        };
        publish(&BATCH, encode(commands))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn __rnkit_system_tabs() {
    rust_native::__private::enable_system_tabs();
}

#[unsafe(no_mangle)]
pub extern "C" fn __rnkit_page_transitions() {
    rust_native::__private::enable_transitions();
}

#[unsafe(no_mangle)]
pub extern "C" fn __rnkit_browser_history() {
    rust_native::__private::enable_browser_history();
}
