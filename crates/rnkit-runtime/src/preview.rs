//! Hooks for interactive development and authenticated launch images.
//! The native runtime has no direct dependency on the interpreter or compiler.
use super::*;
use rnkit_layout::WindowMetrics;
use rnkit_platform::Event;
use std::cell::{Cell, RefCell};

pub trait Session {
    fn reload_held(&self) -> bool {
        false
    }
    fn failed(&self) -> bool {
        false
    }
    fn stage(&mut self, image: &[u8]) -> Result<(), String>;
    /// Seed the first module after a development build replaced the app.
    #[cfg(all(feature = "live", debug_assertions))]
    fn restore(&mut self, _: Vec<u8>) {}
    #[cfg(all(feature = "live", debug_assertions))]
    fn snapshot(&mut self) -> Option<Vec<u8>> {
        None
    }
    /// The last staged code failed by itself, not because of this host.
    fn stopped(&self) -> bool {
        false
    }
    fn properties(&mut self, _: &[u8]) -> Result<(), String> {
        Err("guest has no property transport".into())
    }
    fn install(&mut self, renderer: &mut dyn Renderer) -> Result<(), String>;
    fn event(&mut self, renderer: &mut dyn Renderer, event: Event) -> Result<(), String>;
    fn resize(&mut self, renderer: &mut dyn Renderer, metrics: WindowMetrics)
    -> Result<(), String>;
    /// Deliver what the system answered since the last turn.
    fn poll(&mut self, _: &mut dyn Renderer) -> Result<(), String> {
        Ok(())
    }
    /// A question of the development tools for the running app.
    fn inspect(&mut self, _: &[u8]) -> Option<Vec<u8>> {
        None
    }
    /// The native view behind a view of the app.
    fn native(&self, _: u64) -> Option<ViewId> {
        None
    }
    fn back(&mut self, renderer: &mut dyn Renderer) -> bool;
    fn close(&mut self, renderer: &mut dyn Renderer);
}
#[cfg(all(feature = "live", debug_assertions))]
type Factory = fn(Rc<Ids>) -> Box<dyn Session>;
#[cfg(all(feature = "live", debug_assertions))]
thread_local! {static FACTORY:Cell<Option<Factory>>=const{Cell::new(None)};}
#[cfg(all(feature = "live", debug_assertions))]
pub fn register(factory: Factory) {
    FACTORY.set(Some(factory));
}
#[cfg(all(feature = "live", debug_assertions))]
pub fn control(kind: &Kind) -> &'static str {
    super::inspect::control(kind)
}
#[cfg(all(feature = "live", debug_assertions))]
struct Link {
    window: WindowId,
    session: std::rc::Weak<RefCell<Box<dyn Session>>>,
    mounted: Rc<Cell<bool>>,
}
#[cfg(all(feature = "live", debug_assertions))]
impl rnkit_inspect::Guest for Link {
    fn active(&self) -> bool {
        self.mounted.get()
    }
    fn window(&self) -> u64 {
        self.window.number()
    }
    fn ask(&self, call: &[u8]) -> Option<Vec<u8>> {
        self.session.upgrade()?.try_borrow_mut().ok()?.inspect(call)
    }
    fn native(&self, view: u64) -> Option<ViewId> {
        self.session.upgrade()?.try_borrow().ok()?.native(view)
    }
}
// A dev host that already has a compiled first guest must not run the same
// screen twice. Even aborting native tasks immediately after mount can be too
// late to prevent a network write. The alarm is only for a lost CLI.
#[cfg(all(feature = "live", debug_assertions, not(rnkit_vm_guest)))]
pub(super) struct InitialScreen {
    native: Node,
    expired: Rc<Cell<bool>>,
    _alarm: rnkit_animation::Alarm,
}

pub(super) struct Preview {
    #[cfg(all(feature = "live", debug_assertions, not(rnkit_vm_guest)))]
    initial: Option<InitialScreen>,
    pub session: Rc<RefCell<Box<dyn Session>>>,
    pending: Rc<Cell<bool>>,
    pub active: bool,
    source: Option<rnkit_view::WindowContext>,
    last: Option<WindowMetrics>,
    _answers: Option<rnkit_dispatch::Subscription>,
    #[cfg(all(feature = "live", debug_assertions))]
    link: Option<Rc<dyn rnkit_inspect::Guest>>,
    #[cfg(all(feature = "live", debug_assertions))]
    mounted: Rc<Cell<bool>>,
    /// Set for a new module and not for a property patch, which keeps every view.
    #[cfg(all(feature = "live", debug_assertions))]
    fresh: Rc<Cell<bool>>,
    #[cfg(feature = "embedded")]
    pub fallback: Option<Node>,
}
impl Preview {
    #[cfg(all(feature = "live", debug_assertions, not(rnkit_vm_guest)))]
    pub(super) fn await_module(
        &mut self,
        node: Node,
        clock: rnkit_animation::AnimationClock,
        wake: std::rc::Weak<dyn Fn()>,
    ) -> Option<Node> {
        let expired = Rc::new(Cell::new(false));
        let timeout = expired.clone();
        let alarm = clock.alarm(
            2500,
            Rc::new(move || {
                timeout.set(true);
                if let Some(wake) = wake.upgrade() {
                    wake();
                }
            }),
        );
        let Some(alarm) = alarm else {
            return Some(node);
        };
        self.initial = Some(InitialScreen {
            native: node,
            expired,
            _alarm: alarm,
        });
        None
    }

    #[cfg(all(feature = "live", debug_assertions))]
    pub fn new(live: &rnkit_live::Root, ids: Rc<Ids>) -> Option<Self> {
        let window = ids.window();
        let session = Rc::new(RefCell::new(FACTORY.get()?(ids)));
        #[cfg(not(rnkit_vm_guest))]
        let capture = Rc::downgrade(&session);
        #[cfg(not(rnkit_vm_guest))]
        if let Some(state) =
            live.on_restart(move || capture.upgrade()?.try_borrow_mut().ok()?.snapshot())
        {
            session.borrow_mut().restore(state);
        }
        let weak = Rc::downgrade(&session);
        let pending = Rc::new(Cell::new(false));
        let ready = pending.clone();
        let properties = Rc::downgrade(&session);
        live.on_properties(move |body| {
            let Some(s) = properties.upgrade() else {
                return false;
            };
            let Ok(mut s) = s.try_borrow_mut() else {
                return false;
            };
            if s.properties(body).is_err() {
                return false;
            }
            ready.set(true);
            true
        });
        let ready = pending.clone();
        let fresh = Rc::new(Cell::new(false));
        let renewed = fresh.clone();
        live.on_module(move |image| {
            let Some(s) = weak.upgrade() else {
                return Err(rnkit_live::Refused::Unsupported);
            };
            let Ok(mut s) = s.try_borrow_mut() else {
                return Err(rnkit_live::Refused::Unsupported);
            };
            // Take the snapshot and start the guest only after the last
            // event of the gesture has reached the current screen.
            #[cfg(not(target_family = "wasm"))]
            if s.reload_held() {
                return Err(rnkit_live::Refused::Deferred);
            }
            match s.stage(image) {
                Ok(()) => {
                    ready.set(true);
                    renewed.set(true);
                    Ok(())
                }
                Err(_) if s.stopped() => Err(rnkit_live::Refused::Stopped),
                Err(e) if e.starts_with(rnkit_platform::api::CHANGED) => {
                    let places = &e[rnkit_platform::api::CHANGED.len()..];
                    Err(rnkit_live::Refused::Api(places.to_owned()))
                }
                Err(e) => {
                    eprintln!("This host cannot run the update ({e})");
                    Err(rnkit_live::Refused::Unsupported)
                }
            }
        });
        let mounted = Rc::new(Cell::new(false));
        let link: Rc<dyn rnkit_inspect::Guest> = Rc::new(Link {
            window,
            session: Rc::downgrade(&session),
            mounted: mounted.clone(),
        });
        rnkit_inspect::host_guest(&link);
        Some(Self {
            #[cfg(not(rnkit_vm_guest))]
            initial: None,
            link: Some(link),
            mounted,
            fresh,
            session,
            pending,
            source: None,
            last: None,
            _answers: None,
            #[cfg(feature = "embedded")]
            fallback: None,
            active: false,
        })
    }
    pub fn event(&self, r: &mut dyn Renderer, event: Event) -> bool {
        if let Err(e) = self.session.borrow_mut().event(r, event) {
            eprintln!("Input failed: {e}");
            return false;
        }
        true
    }
}
impl<R: Renderer> Runtime<R> {
    pub(super) fn preview_event(&mut self, event: Event) -> bool {
        let Some(slot) = self.preview.as_ref().filter(|vm| vm.active) else {
            return false;
        };
        let ok = slot.event(&mut self.renderer, event);
        self.finish_preview_input(ok)
    }
    pub(super) fn finish_preview_input(&mut self, handled: bool) -> bool {
        // Command hosts send the renderer batch only for consumed input. A
        // trap that mounted the packaged root must deliver that batch now.
        handled || (self.flush_preview() && self.preview.is_none())
    }
    pub(super) fn flush_preview(&mut self) -> bool {
        let Some(mut slot) = self.preview.take() else {
            return false;
        };
        let replaced = slot.pending.replace(false);
        #[cfg(all(feature = "live", debug_assertions, not(rnkit_vm_guest)))]
        if let Some(initial) = slot.initial.take()
            && !replaced
        {
            if initial.expired.get() {
                self.preview = Some(slot);
                self.mount_node(initial.native);
            } else {
                slot.initial = Some(initial);
                self.preview = Some(slot);
            }
            return true;
        }
        if replaced {
            if !slot.active {
                slot.source = self.models.get_provider::<rnkit_view::WindowContext>();
                if let Some(ctx) = &slot.source {
                    ctx.follow_preview();
                }
                #[cfg(all(feature = "live", debug_assertions))]
                {
                    let transport = self.live.take();
                    if let Some(id) = self.root {
                        self.detach(id);
                    }
                    self.live = transport;
                    rnkit_inspect::opened(self.window(), false);
                }
                let wake = Rc::downgrade(&self.wake);
                let answers = rnkit_dispatch::Subscription::new(move || {
                    if let Some(wake) = wake.upgrade() {
                        wake();
                    }
                });
                rnkit_platform::device::host::on_answer(answers.waker());
                slot._answers = Some(answers);
                slot.active = true;
            }
            slot.last = None;
            if let Err(e) = slot.session.borrow_mut().install(&mut self.renderer) {
                eprintln!("VM mount failed ({e})");
            }
            #[cfg(all(feature = "live", debug_assertions))]
            {
                slot.mounted.set(slot.link.is_some());
                if slot.fresh.replace(false) {
                    rnkit_inspect::replaced();
                }
            }
        }
        if slot.active
            && let Some(ctx) = &slot.source
        {
            let metrics = ctx.preview_metrics();
            if slot.last != Some(metrics) {
                slot.last = Some(metrics);
                if let Err(e) = slot
                    .session
                    .borrow_mut()
                    .resize(&mut self.renderer, metrics)
                {
                    eprintln!("VM resize failed ({e})");
                }
            }
        }
        if slot.active
            && let Err(e) = slot.session.borrow_mut().poll(&mut self.renderer)
        {
            eprintln!("Input failed: {e}");
        }
        if replaced {
            self.renderer.settle();
        }
        #[cfg(feature = "embedded")]
        if slot.session.borrow().failed()
            && let Some(node) = slot.fallback.take()
        {
            slot.session.borrow_mut().close(&mut self.renderer);
            if let Some(owner) = &self.startup {
                owner.failed();
            }
            self.mount_node(node);
            return true;
        }
        let active = slot.active;
        self.preview = Some(slot);
        active
    }
    pub(super) fn replace_preview(&mut self, source: Option<rnkit_renderer::WindowSource>) {
        if let Some(slot) = self.preview.as_ref()
            && let Some(ctx) = &slot.source
        {
            ctx.replace(source);
        }
        self.flush();
    }
}

// One authenticated launch per UI thread. A packaged host has no live
// listener, devserver, or way of replacing a running module remotely.
#[cfg(feature = "embedded")]
type Launch = Box<dyn FnOnce(Rc<Ids>) -> Box<dyn Session>>;
#[cfg(feature = "embedded")]
thread_local! {static LAUNCH:RefCell<Option<Launch>>=const{RefCell::new(None)};}
#[cfg(feature = "embedded")]
pub fn queue(factory: Launch) -> Result<(), String> {
    LAUNCH.with_borrow_mut(|slot| {
        if slot.is_some() {
            return Err("another application is awaiting a window".into());
        }
        *slot = Some(factory);
        Ok(())
    })
}
#[cfg(feature = "embedded")]
pub(super) fn take_launch(ids: Rc<Ids>) -> Option<Preview> {
    let factory = LAUNCH.take()?;
    Some(Preview {
        #[cfg(all(feature = "live", debug_assertions, not(rnkit_vm_guest)))]
        initial: None,
        session: Rc::new(RefCell::new(factory(ids))),
        pending: Rc::new(Cell::new(true)),
        active: false,
        source: None,
        last: None,
        _answers: None,
        #[cfg(all(feature = "live", debug_assertions))]
        link: None,
        #[cfg(all(feature = "live", debug_assertions))]
        mounted: Rc::default(),
        #[cfg(all(feature = "live", debug_assertions))]
        fresh: Rc::new(Cell::new(true)),
        fallback: None,
    })
}

/// A native entry point can arm the next top-level mount. Deferral lets
/// Android provide the Activity context before any update files are opened.
#[cfg(feature = "embedded")]
pub trait Startup {
    fn mounted(self: Rc<Self>, clock: rnkit_animation::AnimationClock);
    fn failed(&self);
}
#[cfg(feature = "embedded")]
type Prepare = fn() -> Option<Rc<dyn Startup>>;
#[cfg(feature = "embedded")]
thread_local! {static PREPARE:Cell<Option<Prepare>>=const{Cell::new(None)};}
#[cfg(feature = "embedded")]
pub fn prepare_on_mount(prepare: Prepare) {
    PREPARE.set(Some(prepare));
}
#[cfg(feature = "embedded")]
pub(super) fn prepare() -> Option<Rc<dyn Startup>> {
    let start = PREPARE.take()?;
    if LAUNCH.with_borrow(Option::is_some) {
        return None;
    }
    start()
}
