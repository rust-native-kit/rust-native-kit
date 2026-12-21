//! A model belongs to the mounted tree. Sibling screens share it, while
//! another window or a replacement root receives an independent store.
use super::StateScope;
use rnkit_core::{WindowId, with_context};
use std::{
    any::{Any, TypeId},
    cell::{Cell, OnceCell, RefCell},
    collections::HashMap,
    hash::Hash,
    rc::Rc,
};

/// A model contains cheap, copyable state handles. Its values remain scoped.
pub trait Model: Copy + 'static {
    fn create() -> Self;
}

struct Owned<T> {
    handles: T,
    states: StateScope,
    persistent: Cell<bool>,
    users: Cell<usize>,
}

type Group<K, T> = HashMap<K, Rc<OnceCell<Owned<T>>>>;

type PendingHost = (WindowId, std::rc::Weak<dyn Fn()>);

#[derive(Default)]
struct Store {
    groups: RefCell<HashMap<TypeId, Box<dyn Any>>>,
    count: Cell<usize>,
    computations: OnceCell<Rc<super::memo::Pending>>,
    root: OnceCell<(Rc<rnkit_core::Ids>, rnkit_core::ScopeId)>,
    shared: Cell<bool>,
    pending: RefCell<Vec<PendingHost>>,
    flushing: Cell<bool>,
    batch: Cell<u64>,
}

thread_local! {
    static ACTIVE: RefCell<Option<Rc<Store>>> = const {RefCell::new(None)};
}

#[derive(Clone, Default)]
pub struct ModelScope(Rc<Store>);

/// Window captured by a lifecycle owner. A late event cannot retain a window.
#[doc(hidden)]
#[derive(Default, Clone)]
pub struct CallbackModels(std::rc::Weak<Store>);

impl CallbackModels {
    pub fn capture() -> Self {
        ACTIVE.with_borrow(|scope| Self(scope.as_ref().map(Rc::downgrade).unwrap_or_default()))
    }
    pub fn enter<T>(&self, run: impl FnOnce() -> T) -> T {
        match self.0.upgrade() {
            Some(store) => ModelScope(store).build(run),
            None => run(),
        }
    }
}

// A separate type prevents a host provider from colliding with a model key.
struct Provider<T>(T);

pub(super) fn computations() -> Rc<super::memo::Pending> {
    ACTIVE.with_borrow(|s| {
        s.as_ref()
            .expect("current model scope")
            .computations
            .get_or_init(Rc::default)
            .clone()
    })
}

impl ModelScope {
    /// A task allocated by a model must not inherit the first child to read it.
    #[doc(hidden)]
    pub fn initializing() -> bool {
        super::OWNER.with_borrow(|s| s.as_ref().is_some_and(|owner| owner.borrow().model))
    }

    #[doc(hidden)]
    pub fn settle(&self) -> Option<usize> {
        self.0.computations.get().map(|queue| queue.settle())
    }
    pub(super) fn set_root(&self, ids: &Rc<rnkit_core::Ids>, id: rnkit_core::ScopeId) {
        self.0.root.get_or_init(|| (ids.clone(), id));
    }
    #[doc(hidden)]
    pub fn computation_counts(&self) -> (usize, usize, usize) {
        self.0
            .computations
            .get()
            .map_or((0, 0, 0), |queue| queue.counts())
    }
    /// Install a window service. Embedded view roots reuse their parent's services.
    #[doc(hidden)]
    pub fn provide<T: 'static>(&self, service: T) {
        let old = self
            .0
            .groups
            .borrow_mut()
            .insert(TypeId::of::<Provider<T>>(), Box::new(Provider(service)));
        drop(old);
    }
    #[doc(hidden)]
    pub fn get_provider<T: Clone + 'static>(&self) -> Option<T> {
        self.0
            .groups
            .borrow()
            .get(&TypeId::of::<Provider<T>>())?
            .downcast_ref::<Provider<T>>()
            .map(|p| p.0.clone())
    }
    #[doc(hidden)]
    pub fn provided<T: Clone + 'static>() -> Option<T> {
        Self(ACTIVE.with_borrow(Clone::clone)?).get_provider()
    }
    /// Embedded roots own their component state but join the screen's models.
    pub fn current() -> Self {
        let scope = Self(ACTIVE.with_borrow(Clone::clone).unwrap_or_default());
        scope.0.shared.set(true);
        scope
    }

    /// Queue only hosts with dirty bindings. Wait for the event/batch to
    /// finish before waking peers, so no setter can observe a partial batch.
    pub fn on_pending(&self, window: WindowId, wake: &Rc<dyn Fn()>) -> impl Fn() + use<> {
        let scope = Rc::downgrade(&self.0);
        let wake = Rc::downgrade(wake);
        move || {
            if let Some(scope) = scope.upgrade().filter(|s| s.shared.get()) {
                scope.pending.borrow_mut().push((window, wake.clone()));
            }
        }
    }

    /// Row hosts can wake each other while their parent's event is draining.
    /// They remain part of the same update for reactive cycle detection.
    #[doc(hidden)]
    pub fn reaction_batch(&self) -> u64 {
        if !self.0.flushing.get() {
            self.0.batch.set(self.0.batch.get().wrapping_add(1));
        }
        self.0.batch.get()
    }

    pub fn flush_peers(&self, owner: WindowId) {
        if !self.0.shared.get() || self.0.flushing.get() || self.0.pending.borrow().is_empty() {
            return;
        }
        struct Guard<'a>(&'a Cell<bool>);
        impl Drop for Guard<'_> {
            fn drop(&mut self) {
                self.0.set(false)
            }
        }
        self.reaction_batch();
        self.0.flushing.set(true);
        let _guard = Guard(&self.0.flushing);
        loop {
            // Never hold the queue borrow while a peer is running SDK code.
            let Some((id, wake)) = self.0.pending.borrow_mut().pop() else {
                break;
            };
            if id != owner
                && let Some(wake) = wake.upgrade()
            {
                wake()
            }
        }
    }
    pub fn build<R>(&self, run: impl FnOnce() -> R) -> R {
        with_context(&ACTIVE, self.0.clone(), run)
    }
    pub fn state_count(&self) -> usize {
        self.0.count.get()
    }
}

/// Resolve a model shared by the current root's screens.
/// Available from a builder and its UI callbacks, including each poll of a
/// scoped task. A native worker has no window and must receive owned data.
pub fn model<T: Model>() -> T {
    // A private key type keeps the default separate from explicit unit keys.
    #[derive(PartialEq, Eq, Hash)]
    struct Unkeyed;
    model_by::<T>(Unkeyed)
}

/// Equal keys of the same type share one instance within the mounted tree.
pub fn model_by<T: Model>(key: impl Eq + Hash + 'static) -> T {
    let scope = ACTIVE
        .with_borrow(Clone::clone)
        .expect("model() requires a mounted screen, component or UI callback");
    resolve::<T, _>(&scope, key, None)
}

/// Share a keyed model until the last screen or component that requested
/// it goes away. Each consumer must call this in its own builder. Passing
/// a copied state handle elsewhere does not keep the model alive.
/// Calling [`model_by`] for the same key pins it to the root as usual.
pub fn scoped_model_by<T: Model>(key: impl Eq + Hash + Clone + 'static) -> T {
    let scope = ACTIVE
        .with_borrow(Clone::clone)
        .expect("scoped_model_by() requires a mounted builder");
    // A callback carries the window store but creates no builder leases.
    // Reject it before a new entry or any of its states can be allocated.
    assert!(
        super::OWNER.with_borrow(Option::is_some),
        "scoped_model_by() requires a mounted builder"
    );
    resolve::<T, _>(&scope, key.clone(), Some(key))
}

fn resolve<T: Model, K: Eq + Hash + 'static>(scope: &Rc<Store>, key: K, lease: Option<K>) -> T {
    let group_id = TypeId::of::<Group<K, T>>();
    let instance = {
        let mut groups = scope.groups.borrow_mut();
        let group = groups
            .entry(group_id)
            .or_insert_with(|| Box::new(Group::<K, T>::new()))
            .downcast_mut::<Group<K, T>>()
            .expect("model type mismatch");
        group.entry(key).or_default().clone()
    };
    // Initializers may refer to other models. Do not hold the map borrow.
    let model = instance.get_or_init(|| {
        let states = StateScope::default();
        states.0.borrow_mut().model = true;
        let create = || states.build(T::create);
        // Shared model computations belong to the window even if first
        // requested by an ephemeral component or recycled row.
        let handles = if let Some(root) = scope.root.get() {
            with_context(&super::memo::BUILD, root.clone(), create)
        } else {
            create()
        };

        scope.count.set(scope.count.get() + states.state_count());
        Owned {
            handles,
            states,
            persistent: Cell::new(false),
            users: Cell::new(0),
        }
    });
    if let Some(key) = lease {
        if !model.persistent.get() {
            let owner = super::OWNER
                .with_borrow(Clone::clone)
                .expect("missing component scope");
            model.users.set(model.users.get() + 1);
            let scope = Rc::downgrade(scope);
            owner.borrow_mut().releases.push(Box::new(move || {
                if let Some(scope) = scope.upgrade() {
                    release::<T, _>(&scope, key);
                }
            }));
        }
    } else {
        model.persistent.set(true);
    }
    model.handles
}

fn release<T: Model, K: Eq + Hash + 'static>(scope: &Store, key: K) {
    let removed = {
        let mut groups = scope.groups.borrow_mut();
        let group = groups
            .get_mut(&TypeId::of::<Group<K, T>>())
            .and_then(|g| g.downcast_mut::<Group<K, T>>())
            .expect("missing model group");
        let model = group[&key].get().expect("missing model");
        model.users.set(model.users.get() - 1);
        if model.persistent.get() || model.users.get() != 0 {
            return;
        }
        scope
            .count
            .set(scope.count.get() - model.states.state_count());
        group.remove_entry(&key)
    };
    // Dropping a model can release a model of another key.
    drop(removed);
}
