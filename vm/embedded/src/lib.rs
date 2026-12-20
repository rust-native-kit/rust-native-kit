//! Preview a local RNKit app in its real platform host. One owned module and
//! one borrowed screen per generation, including single-threaded browsers.
use rnkit_platform::{Event, device::host};
use rnkit_renderer::Renderer;
use rnkit_runtime::preview::{self, Session};
use rnkit_vm_bridge::{
    Input,
    controls::{Controls, Prepared},
};
use rnkit_vm_engine::{
    Host, Limits, Module, Trap,
    ValType::{I32, I64},
    screen::{Error, Screen},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

self_cell::self_cell! {
    struct Guest {
        owner: Module,
        #[not_covariant]
        dependent: Screen,
    }
}
/// The development guest has no standard output of its own. Its text goes
/// where the host's own prints go, and `rnkit dev` reads it from there.
#[cfg(feature = "dev")]
fn print(text: &[u8]) {
    if text.is_empty() {
        return;
    }
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    {
        use std::io::Write;
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(text).and_then(|()| out.flush());
    }
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    {
        let text = String::from_utf8_lossy(text);
        let text = text.trim_end_matches('\n').into();
        web_sys::console::log_1(&text);
    }
}
#[cfg(not(feature = "dev"))]
fn print(_: &[u8]) {}

/// The native build of the app has already run once and printed its text.
/// Tell the CLI where the output of the reloadable build starts.
#[cfg(all(
    feature = "dev",
    not(all(target_arch = "wasm32", target_os = "unknown"))
))]
fn mark_start() {
    print(b"\x01rnkit-reloadable\n");
}
#[cfg(not(all(
    feature = "dev",
    not(all(target_arch = "wasm32", target_os = "unknown"))
)))]
fn mark_start() {}

/// A staged guest already owns subscriptions. It can be superseded before
/// installation or dropped without ever getting a window.
struct Bound {
    id: u64,
    code: Guest,
}
impl Drop for Bound {
    fn drop(&mut self) {
        host::discard(self.id);
    }
}

#[derive(Default)]
struct Preview {
    views: Controls,
    active: Option<Bound>,
    staged: Option<(Bound, Prepared)>,
    #[cfg(all(feature = "dev", debug_assertions))]
    initial: Option<Vec<u8>>,
    edits: Option<Vec<u8>>,
    health: Option<Rc<Cell<Option<bool>>>>,
    /// A guest that trapped takes no more input until the next update.
    halted: bool,
    /// The last staged guest trapped before its first screen.
    stopped: bool,
}
/// How much a screen may do in one go. The limit of the interpreter stops a
/// loop without end, so that it cannot hold the app. Its own default fits a
/// screen, but not one that reads a hundred thousand rows as it opens.
fn limits() -> Limits {
    Limits {
        fuel: 300_000_000,
        ..Limits::default()
    }
}

/// The screens have no clock of their own, so `SystemTime::now()` and
/// `Instant::now()` in them ask the app for Unix time and monotonic time in
/// nanoseconds. Adjusting the device clock must leave elapsed time alone.
fn clock(from: &str, name: &str) -> Option<Host> {
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    fn now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos() as u64)
    }
    // A browser keeps the time in milliseconds.
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    fn now() -> u64 {
        (web_sys::js_sys::Date::now() * 1_000_000.0) as u64
    }
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    fn steady() -> Result<u64, Trap> {
        use std::{sync::OnceLock, time::Instant};
        static FIRST: OnceLock<Instant> = OnceLock::new();
        Ok(FIRST.get_or_init(Instant::now).elapsed().as_nanos() as u64)
    }
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    fn steady() -> Result<u64, Trap> {
        let performance = web_sys::window()
            .and_then(|w| w.performance())
            .ok_or(Trap::Host)?;
        Ok((performance.now() * 1_000_000.0) as u64)
    }
    match (from, name) {
        ("rnkit_clock", "system") => Some(Host::new(from, name, &[], Some(I64), |_, _| Ok(now()))),
        ("rnkit_clock", "steady") => Some(Host::new(from, name, &[], Some(I64), |_, _| steady())),
        _ => None,
    }
}

/// `src/api.rs:load_user` of the key `app/src/api.rs:load_user#0123456789abcdef`.
fn place(key: &str) -> &str {
    let known = key.rsplit_once('#').map_or(key, |(place, _)| place);
    known.split_once('/').map_or(known, |(_, file)| file)
}

/// The functions that the app keeps as machine code, for each one that the
/// guest asks for. The guest was compiled from the same functions, and asks
/// for each by a mark of what it says. So a guest that is newer than the app
/// finds one missing here, before any of its code has run.
fn apis(module: &Module) -> Result<Vec<Host>, String> {
    use rnkit_platform::api::{CHANGED, MODULE, TAKE, resolve};
    // The answer of the last call waits here until the guest has made room.
    let waiting = Rc::new(RefCell::new(Vec::<u8>::new()));
    let mut missing = Vec::new();
    let mut hosts = Vec::new();
    for (from, name) in module.imports() {
        if let Some(clock) = clock(from, name) {
            hosts.push(clock);
            continue;
        }
        if from == rnkit_platform::api::VIEW_MODULE {
            if rnkit_platform::api::view(name).is_some() {
                hosts.push(Host::new(from, name, &[], None, |_, _| Ok(0)));
            } else {
                missing.push(place(name));
            }
            continue;
        }
        if from != MODULE {
            return Err(format!("the app has nothing called {from}::{name}"));
        }
        let waiting = waiting.clone();
        if name == TAKE {
            hosts.push(Host::new(
                MODULE,
                TAKE,
                &[I32],
                None,
                move |args, memory| {
                    let answer = waiting.take();
                    memory
                        .get_mut(args[0] as u32 as usize..)
                        .and_then(|room| room.get_mut(..answer.len()))
                        .ok_or(Trap::Bounds)?
                        .copy_from_slice(&answer);
                    Ok(0)
                },
            ));
            continue;
        }
        let Some(mut run) = resolve(name) else {
            missing.push(place(name));
            continue;
        };
        hosts.push(Host::new(
            MODULE,
            name,
            &[I32, I32, I64],
            Some(I32),
            move |args, memory| {
                let input = memory
                    .get(args[0] as u32 as usize..)
                    .and_then(|bytes| bytes.get(..args[1] as u32 as usize))
                    .ok_or(Trap::Bounds)?;
                Ok(match run(input, args[2]) {
                    Some(answer) => {
                        let len = answer.len() as u64;
                        waiting.replace(answer);
                        len
                    }
                    None => 0,
                })
            },
        ));
    }
    if missing.is_empty() {
        Ok(hosts)
    } else {
        Err(format!("{CHANGED}{}", missing.join(", ")))
    }
}

/// Say what happened in words that a person can act on.
fn reason(error: &Error) -> String {
    match error {
        Error::Guest(rnkit_vm_engine::Trap::Fuel) => {
            "it did more work in one go than the interpreter allows. Look for a loop without end, or for work on very much data at once".into()
        }
        other => format!("{other:?}"),
    }
}

impl Preview {
    fn input(&mut self, r: &mut dyn Renderer, input: Input) -> Result<bool, String> {
        let guest = self.active.as_mut().ok_or("no VM screen")?;
        let result = guest.code.with_dependent_mut(|_, screen| {
            let token = screen.attachment();
            #[cfg(feature = "dev")]
            if self.halted {
                return Ok(false);
            }
            #[cfg(all(feature = "dev", debug_assertions))]
            let started = rnkit_inspect::now();
            let result = screen.input(&token, &input.bytes()).map(<[u8]>::to_vec);
            print(&screen.output());
            let batch = &result.map_err(|e| {
                self.halted = true;
                // A dev session waits for the next save. A shipped update
                // has nobody to save a fix: the host shows the packaged app.
                #[cfg(feature = "dev")]
                let next = "Save a fix, or press r to reload it";
                #[cfg(not(feature = "dev"))]
                let next = "The packaged app takes its place";
                format!("the app stopped: {}. {next}", reason(&e))
            })?;
            // Nothing in the app took the input. That is no failure: a
            // packaged update must not be given up for a late event.
            if batch.as_slice() == rnkit_vm_bridge::DECLINED {
                return Ok(false);
            }
            let changed = !rnkit_vm_bridge::decode(batch)?.is_empty();
            if changed {
                self.views.apply(r, batch, false)?;
            }
            #[cfg(all(feature = "dev", debug_assertions))]
            if let Some(view) = input.view() {
                rnkit_inspect::turn(view, started);
            }
            Ok(changed)
        });
        if result.is_err()
            && let Some(health) = &self.health
        {
            health.set(Some(false));
            self.active = None;
        }
        result
    }
    fn current_state(&mut self) -> Option<Vec<u8>> {
        let guest = self.active.as_mut()?;
        guest
            .code
            .with_dependent_mut(|_, screen| screen.snapshot().ok())
    }
}

impl Session for Preview {
    #[cfg(all(feature = "dev", debug_assertions))]
    fn restore(&mut self, state: Vec<u8>) {
        self.initial = Some(state);
    }
    #[cfg(all(feature = "dev", debug_assertions))]
    fn snapshot(&mut self) -> Option<Vec<u8>> {
        self.current_state()
    }
    fn failed(&self) -> bool {
        self.health.as_ref().is_some_and(|h| h.get() == Some(false))
    }
    fn stopped(&self) -> bool {
        self.stopped
    }
    fn reload_held(&self) -> bool {
        self.views.reload_held()
    }
    fn stage(&mut self, image: &[u8]) -> Result<(), String> {
        self.stopped = false;
        let module = Module::load(image)?;
        let hosts = apis(&module)?;
        if self.active.is_none() {
            mark_start();
        }
        let state = self.current_state();
        let state = state.as_deref();
        #[cfg(all(feature = "dev", debug_assertions))]
        let state = state.or(self.initial.as_deref());
        enum Refusal {
            Unsupported(String),
            InvalidView(String),
        }
        let refused = Cell::new(None);
        let mut prepared = None;
        // An `#[api]` function that the first screen calls answers this guest,
        // also when the answer is ready before the guest is on the screen.
        let (id, candidate) = host::starting(|| {
            Guest::try_new(module, |m| {
                Screen::resume_linked(
                    m,
                    limits(),
                    state.unwrap_or_default(),
                    |bytes| match rnkit_vm_bridge::decode(bytes)
                        .map_err(Refusal::Unsupported)
                        .and_then(|ops| {
                            self.views
                                .prepare_decoded(ops)
                                .map_err(Refusal::InvalidView)
                        }) {
                        Ok(batch) => {
                            prepared = Some(batch);
                            true
                        }
                        Err(reason) => {
                            refused.set(Some(reason));
                            false
                        }
                    },
                    print,
                    hosts,
                )
            })
        });
        let candidate = candidate.map_err(|e| {
            host::discard(id);
            // A decoded but invalid replacement (e.g. duplicate view keys)
            // cannot be fixed by rebuilding the host. Keep the active view
            // and its native editing session. Unsupported commands still
            // take the native fallback path.
            let refused = refused.take();
            self.stopped = matches!(e, Error::Guest(_))
                || (self.active.is_some() && matches!(refused, Some(Refusal::InvalidView(_))));
            let problem = match refused {
                Some(Refusal::InvalidView(reason) | Refusal::Unsupported(reason)) => reason,
                None => format!("startup failed: {}", reason(&e)),
            };
            // A browser has no error output. Its console reaches the terminal.
            if cfg!(all(target_arch = "wasm32", target_os = "unknown"))
                || (self.stopped && matches!(e, Error::InvalidBatch))
            {
                print(format!("{problem}\n").as_bytes());
            }
            problem
        })?;
        self.edits = None;
        self.staged = Some((
            Bound {
                id,
                code: candidate,
            },
            prepared.expect("accepted screen has a first batch"),
        ));
        Ok(())
    }
    fn properties(&mut self, body: &[u8]) -> Result<(), String> {
        let guest = self.active.as_mut().ok_or("no VM screen")?;
        let bytes = Input::Properties(body.to_vec()).bytes();
        self.edits = Some(guest.code.with_dependent_mut(|_, screen| {
            let batch = screen
                .input(&screen.attachment(), &bytes)
                .map_err(|e| format!("{e:?}"))?;
            rnkit_vm_bridge::decode(batch)?;
            Ok::<_, String>(batch.to_vec())
        })?);
        Ok(())
    }
    fn install(&mut self, r: &mut dyn Renderer) -> Result<(), String> {
        if let Some(edits) = self.edits.take() {
            return self.views.apply(r, &edits, false);
        }
        let (candidate, prepared) = self.staged.take().ok_or("no staged guest")?;
        host::with_guest(candidate.id, || self.views.install(r, prepared));
        if let Some(health) = &self.health {
            health.set(Some(true));
        }
        #[cfg(all(feature = "dev", debug_assertions))]
        self.initial.take();
        host::replaced_by(candidate.id);
        self.halted = false;
        self.active = Some(candidate);
        Ok(())
    }
    fn event(&mut self, r: &mut dyn Renderer, event: Event) -> Result<(), String> {
        if let Some(input) = self.views.input(event) {
            self.input(r, input)?;
        }
        Ok(())
    }
    fn poll(&mut self, r: &mut dyn Renderer) -> Result<(), String> {
        for (token, response) in rnkit_platform::device::host::answers() {
            self.input(r, Input::Device(token, response))?;
        }
        Ok(())
    }
    fn resize(
        &mut self,
        r: &mut dyn Renderer,
        metrics: rnkit_layout::WindowMetrics,
    ) -> Result<(), String> {
        self.input(r, Input::Window(metrics)).map(|_| ())
    }
    #[cfg(feature = "dev")]
    fn inspect(&mut self, call: &[u8]) -> Option<Vec<u8>> {
        let guest = self.active.as_mut().filter(|_| !self.halted)?;
        let question = Input::Inspect(call.to_vec()).bytes();
        guest.code.with_dependent_mut(|_, screen| {
            let token = screen.attachment();
            screen.input(&token, &question).ok().map(<[u8]>::to_vec)
        })
    }
    fn native(&self, view: u64) -> Option<rnkit_core::ViewId> {
        self.views.native(view)
    }
    fn back(&mut self, r: &mut dyn Renderer) -> bool {
        self.input(r, Input::Back).unwrap_or(false)
    }
    fn close(&mut self, r: &mut dyn Renderer) {
        self.staged = None;
        self.active = None;
        self.views.clear(r);
    }
}

#[cfg(all(feature = "dev", debug_assertions))]
pub fn register() {
    preview::register(|ids| {
        Box::new(Preview {
            views: Controls::with_ids(ids),
            ..Preview::default()
        })
    });
}

/// The caller authenticates the artifact before invoking this function.
/// Preflight in isolation, before taking ownership of a native window.
#[doc(hidden)]
pub fn launch(image: &[u8], health: Rc<Cell<Option<bool>>>) -> Result<(), String> {
    let mut app = Preview {
        health: Some(health),
        ..Preview::default()
    };
    app.stage(image)?;
    preview::queue(Box::new(move |ids| {
        app.views = Controls::with_ids(ids);
        Box::new(app)
    }))
}

#[cfg(test)]
mod tests;
