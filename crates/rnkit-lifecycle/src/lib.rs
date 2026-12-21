//! Per-instance hooks. An ordinary Rust helper inherits its caller's scope.
use rnkit_core::{ScopeId, with_context};
use std::{
    any::Any,
    cell::RefCell,
    rc::{Rc, Weak},
};

mod effect;
pub use effect::{Effect, EffectOutput, effect};

type Hook = Box<dyn FnOnce()>;
#[derive(Default)]
struct Hooks {
    closed: bool,
    models: rnkit_reactive::CallbackModels,
    built: bool,
    effects: Vec<Effect>,
    wake: Option<Weak<dyn Fn()>>,
    // Adjacent scopes in the same presentation can share this context.
    context: Option<Rc<dyn Any>>,
    resources: Vec<Rc<dyn Any>>,
    appear: Vec<Hook>,
    dispose: Vec<Hook>,
}
thread_local! {
    static ACTIVE: RefCell<Option<Rc<RefCell<Hooks>>>> = const { RefCell::new(None) };
    static WAKE: RefCell<Option<Weak<dyn Fn()>>> = const { RefCell::new(None) };
}

/// For the runtime: builders inside `run` belong to the window that `wake`
/// brings up to date.
pub fn with_wake<T>(wake: &Rc<dyn Fn()>, run: impl FnOnce() -> T) -> T {
    with_context(&WAKE, Rc::downgrade(wake), run)
}

/// The way back into a window for a change that did not start in the kit: a
/// listener on a platform view, a timer, a finished request. A handler of the
/// kit, such as `on_press`, does not need one.
///
/// Stays on the UI thread and keeps nothing alive. It belongs to the screen
/// or component that asked for it.
#[derive(Clone)]
pub struct Updater {
    owner: Weak<RefCell<Hooks>>,
}

/// The updater of the screen or component being built or handling an event.
#[track_caller]
pub fn updater() -> Updater {
    try_updater().expect("updater() requires a mounted screen, component or one of its callbacks")
}

#[doc(hidden)]
pub fn try_updater() -> Option<Updater> {
    if rnkit_reactive::ModelScope::initializing()
        && let Some(root) = rnkit_reactive::ModelScope::provided::<Updater>()
    {
        return Some(root);
    }
    ACTIVE.with_borrow(|hooks| {
        hooks.as_ref().map(|owner| Updater {
            owner: Rc::downgrade(owner),
        })
    })
}

impl Updater {
    /// Whether a callback may still safely read the owner's local state.
    pub fn is_alive(&self) -> bool {
        self.owner.upgrade().is_some_and(|h| !h.borrow().closed)
    }

    /// Runs a callback in this scope. The owner of an event batch performs
    /// the flush separately.
    #[doc(hidden)]
    pub fn enter<R>(&self, change: impl FnOnce() -> R) -> Option<R> {
        let owner = self.owner.upgrade()?;
        if owner.borrow().closed {
            return None;
        }
        let models = owner.borrow().models.clone();
        Some(models.enter(|| with_context(&ACTIVE, owner, change)))
    }

    #[doc(hidden)]
    pub fn window(&self) -> Option<Weak<dyn Fn()>> {
        let owner = self.owner.upgrade()?;
        let hooks = owner.borrow();
        if hooks.closed {
            return None;
        }
        hooks.wake.clone()
    }

    #[doc(hidden)]
    pub fn context<T: 'static>(&self) -> Option<Rc<T>> {
        let owner = self.owner.upgrade()?;
        let hooks = owner.borrow();
        if hooks.closed {
            return None;
        }
        hooks.context.clone()?.downcast::<T>().ok()
    }

    /// One lazily constructed resource per scope and concrete type.
    /// Resources drop before dispose hooks and local reactive state.
    #[doc(hidden)]
    pub fn resource<T: Default + 'static>(&self) -> Option<Rc<T>> {
        let owner = self.owner.upgrade()?;
        {
            let hooks = owner.borrow();
            if hooks.closed {
                return None;
            }
            if let Some(value) = hooks.resources.iter().find(|v| v.is::<T>()) {
                return value.clone().downcast::<T>().ok();
            }
        }
        let value = Rc::new(T::default());
        let mut hooks = owner.borrow_mut();
        if hooks.closed {
            return None;
        }
        hooks.resources.push(value.clone());
        Some(value)
    }

    /// Runs a change, then flushes the window if it still exists.
    pub fn run<R>(&self, change: impl FnOnce() -> R) -> Option<R> {
        let result = self.enter(change)?;
        if let Some(wake) = self.window().and_then(|w| w.upgrade()) {
            wake();
        }
        Some(result)
    }
}

fn register(install: impl FnOnce(&mut Hooks)) {
    ACTIVE.with_borrow(|current| {
        let hooks = current
            .as_ref()
            .expect("lifecycle hooks require a mounted screen or component builder");
        install(&mut hooks.borrow_mut());
    });
}

/// Runs after this instance's initial controls have been attached.
pub fn on_appear(f: impl FnOnce() + 'static) {
    register(|hooks| hooks.appear.push(Box::new(f)));
}

/// Runs once on removal, in reverse registration order, before state is freed.
pub fn on_dispose(f: impl FnOnce() + 'static) {
    register(|hooks| hooks.dispose.push(Box::new(f)));
}

pub struct Scope {
    id: ScopeId,
    hooks: Rc<RefCell<Hooks>>,
}

impl Scope {
    pub fn new(id: ScopeId) -> Self {
        Self {
            id,
            hooks: Rc::default(),
        }
    }
    pub fn id(&self) -> ScopeId {
        self.id
    }
    pub fn updater(&self) -> Updater {
        Updater {
            owner: Rc::downgrade(&self.hooks),
        }
    }
    pub fn build<T>(&self, create: impl FnOnce() -> T) -> T {
        self.build_with(None, create)
    }
    #[doc(hidden)]
    pub fn build_with<T>(&self, context: Option<Rc<dyn Any>>, create: impl FnOnce() -> T) -> T {
        {
            let mut hooks = self.hooks.borrow_mut();
            hooks.wake = WAKE.with_borrow(Clone::clone);
            hooks.context = context;
            hooks.models = rnkit_reactive::CallbackModels::capture();
        }
        let value = with_context(&ACTIVE, self.hooks.clone(), create);
        self.hooks.borrow_mut().built = true;
        value
    }
    #[doc(hidden)]
    pub fn take_effects(&self) -> Vec<Effect> {
        std::mem::take(&mut self.hooks.borrow_mut().effects)
    }
    pub fn appear(&self) {
        let hooks = std::mem::take(&mut self.hooks.borrow_mut().appear);
        if !hooks.is_empty() {
            self.updater().enter(|| {
                for f in hooks {
                    f();
                }
            });
        }
    }
}
impl Drop for Scope {
    fn drop(&mut self) {
        let (resources, hooks) = {
            let mut hooks = self.hooks.borrow_mut();
            hooks.closed = true;
            (
                std::mem::take(&mut hooks.resources),
                std::mem::take(&mut hooks.dispose),
            )
        };
        drop(resources);
        for f in hooks.into_iter().rev() {
            f();
        }
    }
}

/// Close requests are processed after the native callback returns.
#[derive(Default)]
pub struct Dismissals(Rc<RefCell<std::collections::VecDeque<ScopeId>>>);
pub struct Dismiss {
    id: ScopeId,
    queue: std::rc::Weak<RefCell<std::collections::VecDeque<ScopeId>>>,
}

impl Dismissals {
    pub fn handle(&self, id: ScopeId) -> Dismiss {
        Dismiss {
            id,
            queue: Rc::downgrade(&self.0),
        }
    }
    pub fn pop(&self) -> Option<ScopeId> {
        self.0.borrow_mut().pop_front()
    }
}
impl Dismiss {
    pub fn request(&self) {
        if let Some(queue) = self.queue.upgrade() {
            queue.borrow_mut().push_back(self.id);
        }
    }
}
