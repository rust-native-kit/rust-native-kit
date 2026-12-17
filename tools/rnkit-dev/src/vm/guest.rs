//! This cdylib links the application's library, including its actual app() entry.
#![cfg_attr(
    feature = "output",
    allow(internal_features),
    feature(internal_output_capture)
)]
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
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// This target has no standard output. Keep panics, and prints when the
/// compiler can capture them, until the host collects them after each call.
mod output {
    use std::sync::{Arc, Mutex, OnceLock};
    static TEXT: OnceLock<Arc<Mutex<Vec<u8>>>> = OnceLock::new();

    pub fn install() {
        let text = TEXT.get_or_init(Default::default);
        #[cfg(feature = "output")]
        std::io::set_output_capture(Some(text.clone()));
        std::panic::set_hook(Box::new(|info| {
            let message = info
                .payload()
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| info.payload().downcast_ref::<String>().cloned())
                .unwrap_or_default();
            let place = info.location().map(|at| at.to_string()).unwrap_or_default();
            if let Ok(mut text) = text.try_lock() {
                text.extend_from_slice(format!("panicked at {place}:\n{message}\n").as_bytes());
            }
        }));
    }
    pub fn take() -> Vec<u8> {
        TEXT.get()
            .and_then(|text| text.try_lock().ok().map(|mut text| std::mem::take(&mut *text)))
            .unwrap_or_default()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn take_output() -> u64 {
    let text = output::take();
    if text.is_empty() {
        return 0;
    }
    publish(&OUTPUT, text)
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
            output::install();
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
pub extern "C" fn __rnkit_browser_history() {
    rust_native::__private::enable_browser_history();
}
