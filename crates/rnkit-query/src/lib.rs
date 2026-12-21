#![doc = include_str!("../README.md")]
mod pages;
use futures_util::{
    FutureExt,
    future::{LocalBoxFuture, WeakShared},
};
pub use pages::{Pager, QueryPage, pager};
use rnkit_lifecycle::effect;
use rnkit_reactive::{Memo, State, memo, transient_state, untracked};
use rnkit_task::{AsyncState, Resource, resource};
#[cfg(any(not(target_arch = "wasm32"), rnkit_vm_guest))]
use std::time::Instant;
use std::{
    cell::RefCell,
    collections::VecDeque,
    future::Future,
    rc::{Rc, Weak},
    time::Duration,
};
#[cfg(all(target_arch = "wasm32", not(rnkit_vm_guest)))]
use web_time::Instant;

type Loading<V, E> = WeakShared<LocalBoxFuture<'static, Result<V, E>>>;
enum Value<V, E> {
    Loading(Loading<V, E>),
    Ready {
        value: V,
        at: Instant,
    },
    Optimistic {
        value: V,
        previous: Option<(V, Instant)>,
    },
}
struct Item<K, V, E> {
    key: K,
    ticket: u64,
    value: Value<V, E>,
}
struct Watch<K> {
    key: Memo<K>,
    revision: State<u64>,
}
struct Store<K, V, E> {
    items: VecDeque<Item<K, V, E>>,
    watches: Vec<Weak<Watch<K>>>,
    ticket: u64,
    ttl: Duration,
    capacity: usize,
}
impl<K: PartialEq + Clone + 'static, V: Clone + 'static, E: Clone + 'static> Store<K, V, E> {
    fn take(&mut self, key: &K) -> Option<Item<K, V, E>> {
        let idx = self.items.iter().position(|v| &v.key == key)?;
        self.items.remove(idx)
    }
    fn insert(&mut self, key: K, value: Value<V, E>) -> u64 {
        self.ticket = self.ticket.checked_add(1).expect("query ticket exhausted");
        if self.items.len() >= self.capacity {
            self.items.pop_front();
        }
        self.items.push_back(Item {
            key,
            value,
            ticket: self.ticket,
        });
        self.ticket
    }
    fn watches(&mut self) -> Vec<Rc<Watch<K>>> {
        self.watches.retain(|w| w.strong_count() != 0);
        self.watches.iter().filter_map(Weak::upgrade).collect()
    }
    fn peek(&self, key: &K) -> Option<V> {
        match &self.items.iter().find(|e| &e.key == key)?.value {
            Value::Ready { value, at } if at.elapsed() < self.ttl => Some(value.clone()),
            Value::Optimistic { value, .. } => Some(value.clone()),
            _ => None,
        }
    }
}
type SharedStore<K, V, E> = Rc<RefCell<Store<K, V, E>>>;

/// A scope-owned cache handle. All dimensions affecting a read, including
/// account, book and filters, belong in K. Use one loader per key space.
pub struct QueryCache<K, V, E> {
    store: State<SharedStore<K, V, E>>,
}
impl<K, V, E> Copy for QueryCache<K, V, E> {}
impl<K, V, E> Clone for QueryCache<K, V, E> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K: PartialEq + Clone + 'static, V: Clone + 'static, E: Clone + 'static> Default
    for QueryCache<K, V, E>
{
    /// 64 entries, fresh for 30 seconds. Suitable for #[model(handle)].
    fn default() -> Self {
        Self::new(Duration::from_secs(30))
    }
}
impl<K: PartialEq + Clone + 'static, V: Clone + 'static, E: Clone + 'static> QueryCache<K, V, E> {
    pub fn new(ttl: Duration) -> Self {
        Self::bounded(ttl, 64)
    }
    /// Capacity counts entries, including pending reads. Evicted completions
    /// can finish for their original caller but cannot repopulate the cache.
    pub fn bounded(ttl: Duration, capacity: usize) -> Self {
        Self {
            store: transient_state(move || {
                Rc::new(RefCell::new(Store {
                    items: VecDeque::new(),
                    watches: Vec::new(),
                    ttl,
                    capacity: capacity.max(1),
                    ticket: 0,
                }))
            }),
        }
    }
    fn shared(self) -> SharedStore<K, V, E> {
        untracked(|| self.store.get())
    }
    fn notify(self, key: Option<&K>) {
        if !self.store.is_alive() {
            return;
        }
        let listeners = self.shared().borrow_mut().watches();
        untracked(|| {
            for watcher in listeners {
                if watcher.revision.is_alive()
                    && watcher.key.is_alive()
                    && key.is_none_or(|k| watcher.key.with(|v| v == k))
                {
                    watcher.revision.update(|v| *v = v.wrapping_add(1));
                }
            }
        });
    }
    /// Read a fresh result without starting a request.
    pub fn peek(self, key: &K) -> Option<V> {
        self.shared().borrow().peek(key)
    }
    /// Invalidate this key and refetch only mounted consumers of that key.
    pub fn invalidate(self, key: &K) {
        self.shared().borrow_mut().take(key);
        self.notify(Some(key));
    }
    /// Discard every entry and notify live subscribers. For logout, also
    /// change the selected account or unmount its views in the same update.
    pub fn clear(self) {
        self.shared().borrow_mut().items.clear();
        self.notify(None);
    }
    /// Publish a confirmed value and supersede a pending load.
    pub fn set(self, key: K, value: V) {
        {
            let shared = self.shared();
            let mut store = shared.borrow_mut();
            store.take(&key);
            store.insert(
                key.clone(),
                Value::Ready {
                    value,
                    at: Instant::now(),
                },
            );
        }
        self.notify(Some(&key));
    }

    /// Join one read while any waiter is alive. Dropping the last waiter
    /// drops the loader. Errors are returned to current waiters and never cached.
    pub async fn fetch<F>(self, key: K, load: impl FnOnce(K) -> F + 'static) -> Result<V, E>
    where
        F: Future<Output = Result<V, E>> + 'static,
    {
        let shared = self.shared();
        let (future, ticket) = {
            let mut store = shared.borrow_mut();
            let mut existing = None;
            if let Some(item) = store.take(&key) {
                match &item.value {
                    Value::Ready { value, at } if at.elapsed() < store.ttl => {
                        let value = value.clone();
                        store.items.push_back(item);
                        return Ok(value);
                    }
                    Value::Optimistic { value, .. } => {
                        let value = value.clone();
                        store.items.push_back(item);
                        return Ok(value);
                    }
                    Value::Loading(weak) => {
                        if let Some(f) = weak.upgrade() {
                            existing = Some((f, item.ticket));
                            store.items.push_back(item);
                        }
                    }
                    _ => {}
                }
            }
            if let Some(found) = existing {
                found
            } else {
                let input = key.clone();
                let f = async move { load(input).await }.boxed_local().shared();
                let ticket = store.insert(
                    key.clone(),
                    Value::Loading(f.downgrade().expect("unpolled")),
                );
                (f, ticket)
            }
        };
        // No mutable borrow is held across polling user code.
        let result = future.await;
        let mut store = shared.borrow_mut();
        if let Some(index) = store
            .items
            .iter()
            .position(|entry| entry.ticket == ticket && matches!(entry.value, Value::Loading(_)))
        {
            if let Ok(value) = &result {
                store.items[index].value = Value::Ready {
                    value: value.clone(),
                    at: Instant::now(),
                };
            } else {
                store.items.remove(index);
            }
        }
        result
    }

    /// Observe the key in this screen. Each subscriber owns its own resource,
    /// so unmounting one screen cannot cancel another screen's pending read.
    pub fn query<F>(
        self,
        key: impl Fn() -> K + 'static,
        load: impl Fn(K) -> F + 'static,
    ) -> Query<K, V, E>
    where
        F: Future<Output = Result<V, E>> + 'static,
    {
        let key = memo(key);
        let watch = Rc::new(Watch {
            key,
            revision: transient_state(|| 0),
        });
        {
            let shared = self.shared();
            let mut store = shared.borrow_mut();
            store.watches.retain(|w| w.strong_count() != 0);
            store.watches.push(Rc::downgrade(&watch));
        }
        let load = Rc::new(load);
        let result = resource(
            move || (watch.key.get(), watch.revision.get()),
            move |(k, _)| {
                let load = load.clone();
                self.fetch(k, move |input| load(input))
            },
        );
        Query {
            result,
            cache: self,
            key,
        }
    }

    /// Publish immediately. Failure or cancellation restores the last confirmed
    /// value, unless a newer write, invalidation or eviction has superseded it.
    pub async fn optimistic(
        self,
        key: K,
        value: V,
        save: impl Future<Output = Result<(), E>>,
    ) -> Result<(), E> {
        let ticket = {
            let shared = self.shared();
            let mut store = shared.borrow_mut();
            let previous = store.take(&key).and_then(|item| match item.value {
                Value::Ready { value, at } => Some((value, at)),
                Value::Optimistic { previous, .. } => previous,
                _ => None,
            });
            store.insert(key.clone(), Value::Optimistic { value, previous })
        };
        let mut guard = Rollback {
            cache: self,
            key,
            ticket,
            committed: false,
        };
        self.notify(Some(&guard.key));
        let saved = save.await;
        guard.committed = saved.is_ok();
        saved
    }
}
struct Rollback<K: PartialEq + Clone + 'static, V: Clone + 'static, E: Clone + 'static> {
    cache: QueryCache<K, V, E>,
    key: K,
    ticket: u64,
    committed: bool,
}
impl<K: PartialEq + Clone + 'static, V: Clone + 'static, E: Clone + 'static> Drop
    for Rollback<K, V, E>
{
    fn drop(&mut self) {
        if !self.cache.store.is_alive() {
            return;
        }
        let shared = self.cache.shared();
        let mut store = shared.borrow_mut();
        let Some(index) = store
            .items
            .iter()
            .position(|entry| entry.ticket == self.ticket)
        else {
            return;
        };
        let Some(Item {
            value: Value::Optimistic { value, previous },
            ..
        }) = store.items.remove(index)
        else {
            return;
        };
        if self.committed {
            store.insert(
                self.key.clone(),
                Value::Ready {
                    value,
                    at: Instant::now(),
                },
            );
        } else {
            if let Some((value, at)) = previous {
                store.insert(self.key.clone(), Value::Ready { value, at });
            }
            drop(store);
            self.cache.notify(Some(&self.key));
        }
    }
}

/// Screen-local status for a shared query. Its owner controls cancellation.
pub struct Query<K, V, E> {
    result: Resource<(K, u64), V, E>,
    cache: QueryCache<K, V, E>,
    key: Memo<K>,
}
impl<K, V, E> Copy for Query<K, V, E> {}
impl<K, V, E> Clone for Query<K, V, E> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K: PartialEq + Clone + 'static, V: Clone + 'static, E: Clone + 'static> Query<K, V, E> {
    pub fn get(self) -> AsyncState<V, E> {
        self.result.get()
    }
    pub fn with<R>(self, read: impl FnOnce(&AsyncState<V, E>) -> R) -> R {
        self.result.with(read)
    }
    pub fn is_pending(self) -> bool {
        self.result.is_pending()
    }
    pub fn is_alive(self) -> bool {
        self.result.is_alive()
    }
    pub fn cancel(self) -> bool {
        self.result.cancel()
    }
    pub fn reload(self) {
        if self.is_alive() {
            self.cache.invalidate(&untracked(|| self.key.get()));
        }
    }
    /// Reload a stale query on the transition from inactive to active.
    /// Supply a reactive value such as `move || env.active()`.
    pub fn refresh_on_focus(self, active: impl Fn() -> bool + 'static) -> Self {
        let mut previous = None;
        effect(move || {
            let now = active();
            if previous.replace(now) == Some(false)
                && now
                && !untracked(|| self.is_pending())
                && self.cache.peek(&untracked(|| self.key.get())).is_none()
            {
                self.result.reload();
            }
        });
        self
    }
}
