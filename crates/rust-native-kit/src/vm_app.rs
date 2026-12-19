//! The development and update module of an app. The generated wrapper only
//! names its entry points, so that a save compiles as little as possible.
use crate::{Connections, WindowReport, WindowSource};
use rnkit_reactive::vm_state;
pub use rnkit_view::Node;
use rnkit_vm_bridge::{Input, encode};
use std::{
    cell::RefCell,
    sync::{Arc, Mutex, OnceLock},
    thread::LocalKey,
};

type Slot = RefCell<Vec<u8>>;
/// What the app printed since the host asked the last time.
pub type Output = Arc<Mutex<Vec<u8>>>;

thread_local! {
    #[cfg(feature = "guest-live")]
    static LIVE: RefCell<Option<rnkit_live::Root>> = const { RefCell::new(None) };
    static REPORT: RefCell<Option<WindowReport>> = const { RefCell::new(None) };
    static APP: RefCell<(Connections, u64)> = RefCell::default();
    static BATCH: Slot = const { RefCell::new(Vec::new()) };
    static INPUT: Slot = const { RefCell::new(Vec::new()) };
    static STATE: Slot = const { RefCell::new(Vec::new()) };
    static PRINTED: Slot = const { RefCell::new(Vec::new()) };
}
static TEXT: OnceLock<Output> = OnceLock::new();

fn publish(slot: &'static LocalKey<Slot>, bytes: Vec<u8>) -> u64 {
    let word = bytes.as_ptr() as u64 | (bytes.len() as u64) << 32;
    slot.replace(bytes);
    word
}

/// Requests leave with the commands of the turn that made them.
fn with_requests(mut commands: Vec<rnkit_renderer::commands::Command>) -> Vec<u8> {
    for call in rnkit_platform::device::guest::take() {
        use rnkit_platform::device::Request;
        // Controls take their first colors from the appearance.
        let first = matches!(call.request, Request::Appearance { .. });
        let command = rnkit_renderer::commands::Command::Configure(0, crate::Hook::new(call));
        if first {
            commands.insert(0, command);
        } else {
            commands.push(command);
        }
    }
    encode(commands)
}

pub fn prepare_input(len: u32) -> u32 {
    publish(&INPUT, vec![0; len as usize]) as u32
}

pub fn input() -> u64 {
    #[cfg(all(feature = "guest-live", debug_assertions))]
    if let Some(call) = INPUT.with_borrow(|body| Input::question(body)) {
        INPUT.take();
        return publish(&BATCH, rnkit_live::answer_host(&call));
    }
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
                    #[cfg(feature = "guest-live")]
                    {
                        rnkit_live::apply_guest(body)
                    }
                    #[cfg(not(feature = "guest-live"))]
                    {
                        let _ = body;
                        false
                    }
                },
            )
            .map_or_else(|| rnkit_vm_bridge::DECLINED.to_vec(), with_requests),
        )
    })
}

pub fn prepare_state(len: u32) -> u32 {
    publish(&STATE, vec![0; len as usize]) as u32
}

pub fn save_state() -> u64 {
    publish(&STATE, vm_state::snapshot())
}

/// This target has no standard output. Keep panics, and prints when the
/// compiler can capture them, until the host collects them after each call.
fn install_output(capture: fn(Output)) {
    let text = TEXT.get_or_init(Default::default);
    capture(text.clone());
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

pub fn take_output() -> u64 {
    let text = TEXT
        .get()
        .and_then(|text| {
            text.try_lock()
                .ok()
                .map(|mut text| std::mem::take(&mut *text))
        })
        .unwrap_or_default();
    if text.is_empty() {
        return 0;
    }
    publish(&PRINTED, text)
}

/// The folder of the app on the development machine.
pub fn project(_root: &'static str) {
    #[cfg(all(feature = "guest-live", debug_assertions))]
    rnkit_live::project(_root);
}

/// Open the app for zero, or press the control with this ID.
pub fn run_event(id: u64, app: fn() -> Node, capture: fn(Output)) -> u64 {
    APP.with_borrow_mut(|(ui, key)| {
        let commands = if id == 0 {
            install_output(capture);
            #[cfg(feature = "guest-live")]
            {
                let wake: std::rc::Rc<dyn Fn()> = std::rc::Rc::new(|| {});
                rnkit_live::host_build(Some("vm-guest"));
                LIVE.replace(Some(rnkit_live::register(
                    None,
                    std::rc::Rc::downgrade(&wake),
                )));
            }
            vm_state::begin(&STATE.take());
            let source = WindowSource::new(|report| {
                REPORT.replace(Some(report));
            });
            let (window, commands) = ui.open_in(app(), Some(source), |_| {});
            *key = window;
            vm_state::finish();
            commands
        } else {
            ui.press(*key, id).unwrap_or_default()
        };
        publish(&BATCH, with_requests(commands))
    })
}
