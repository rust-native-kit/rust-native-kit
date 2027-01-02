//! Keyed, single-column lists. Hosts request content only when they need a cell.
//! The position index stores measured row extents, never platform view objects.
mod anchor;
mod edits;
#[cfg(rnkit_vm_guest)]
mod guest;
mod order;
use edits::Placement;
use order::Order;
mod grid;
pub use grid::{CellKey, Grid, GridHandle, GridItems, grid};
mod heights;
mod slots;
use heights::Heights;
#[cfg(not(rnkit_vm_guest))]
use rnkit_core::Hook;
use rnkit_view::{Attributes, IntoRow, Node, RowRenderer, SizeExt, View};
use slots::Slots;
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    rc::{Rc, Weak},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Follow {
    /// Keep the current offset after an append.
    #[default]
    Never,
    /// Follow incoming items only when the reader was at the end.
    WhenAtEnd,
    /// Reveal the new end even when the reader was viewing older items.
    Always,
}

#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ListError {
    Duplicate(u64),
    Missing(u64),
    Detached,
    InvalidHeight,
    InvalidGrid,
    KeyChanged,
    TooManyRows,
}

pub struct Items<I>(I);
pub struct Keyed<I, K>(I, K, u16);

pub fn list<I: IntoIterator>(items: I) -> Items<I> {
    Items(items)
}
impl<I: IntoIterator> Items<I> {
    pub fn key<K: Fn(&I::Item) -> u64 + 'static>(self, key: K) -> Keyed<I, K> {
        Keyed(self.0, key, DEFAULT_HEIGHT)
    }
}

type Key<T> = Box<dyn Fn(&T) -> u64>;
struct Entry<T> {
    key: u64,
    item: T,
}
struct Table<T> {
    entries: VecDeque<Entry<T>>,
    // Logical slots do not change when history is prepended.
    slots: Order,
    before: Heights,
    after: Heights,
}
impl<T> Default for Table<T> {
    fn default() -> Self {
        Self {
            entries: VecDeque::new(),
            slots: Order::default(),
            before: Heights::default(),
            after: Heights::default(),
        }
    }
}
impl<T> Table<T> {
    fn top(&self, i: usize) -> u64 {
        let n = self.before.len();
        let total = self.before.extent();
        if i < n {
            total - self.before.sum(n - i)
        } else {
            total + self.after.sum(i - n)
        }
    }
    fn height(&self, index: usize) -> u16 {
        let n = self.before.len();
        if index < n {
            self.before.height(n - index - 1)
        } else {
            self.after.height(index - n)
        }
    }

    fn set_height(&mut self, index: usize, height: u16) -> i32 {
        let n = self.before.len();
        if index < n {
            self.before.set(n - 1 - index, height)
        } else {
            self.after.set(index - n, height)
        }
    }

    fn index(&self, key: u64) -> Option<usize> {
        self.slots
            .get(key)
            .map(|slot| (slot + self.before.len() as i64) as usize)
    }
}

/// A native adapter applies a delta on the UI thread. Offsets are logical units.
/// For a resize, `top` is unchanged and `delta` is the signed extent change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Prepend {
        count: usize,
        extent: u64,
        preserve: bool,
    },
    Append {
        count: usize,
        follow: Follow,
    },
    Insert {
        index: usize,
        count: usize,
        preserve: bool,
    },
    Remove {
        index: usize,
        key: u64,
        height: u16,
        preserve: bool,
    },
    Move {
        from: usize,
        to: usize,
        old_top: u64,
        preserve: bool,
    },
    Clear,
    Update {
        index: usize,
        top: u64,
        delta: i32,
        preserve: bool,
    },
    Scroll {
        index: usize,
        end: bool,
    },
}
type Listener = dyn Fn(Change);
struct Store<T> {
    table: RefCell<Table<T>>,
    key: Key<T>,
    render: RowRenderer<T>,
    height: u16,
    preserve: std::cell::Cell<bool>,
    follow: std::cell::Cell<Follow>,
    listener: RefCell<Option<Weak<Listener>>>,
}
impl<T> Store<T> {
    fn notify(&self, change: Change) {
        let listener = self.listener.borrow().as_ref().and_then(Weak::upgrade);
        if let Some(cb) = listener {
            cb(change)
        }
    }
}
pub struct List<T> {
    store: Rc<Store<T>>,
    attributes: Attributes,
    /// What a pull of the person runs.
    pulled: Option<Rc<dyn Fn()>>,
}
pub struct ListHandle<T>(Weak<Store<T>>);
impl<T> Clone for ListHandle<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

const DEFAULT_HEIGHT: u16 = 48;
impl<T: 'static, I: IntoIterator<Item = T>, K: Fn(&T) -> u64 + 'static> Keyed<I, K> {
    /// Initial height in logical units, including later inserts.
    #[must_use]
    pub fn row_height(mut self, height: u16) -> Self {
        self.2 = height;
        self
    }
    /// Return a String for native labels, or a View for interactive rows.
    /// A row component is built lazily. Local state lasts until recycling.
    pub fn render<R: IntoRow>(self, render: impl Fn(&T) -> R + 'static) -> List<T> {
        self.try_render(render).expect("invalid list data")
    }
    pub fn try_render<R: IntoRow>(
        self,
        render: impl Fn(&T) -> R + 'static,
    ) -> Result<List<T>, ListError> {
        if self.2 == 0 {
            return Err(ListError::InvalidHeight);
        }
        let items = self.0.into_iter();
        let mut table = Table::default();
        let n = items.size_hint().0;
        if n > i32::MAX as usize {
            return Err(ListError::TooManyRows);
        }
        // Leave room for the first page of history. Exact reservation would
        // immediately copy every entry on the first prepend.
        table.entries.reserve(n + n.min(256));
        for item in items {
            let key = (self.1)(&item);
            if table.entries.len() == i32::MAX as usize {
                return Err(ListError::TooManyRows);
            }
            let i = table.entries.len();
            table.slots.insert(key, i as i64, n.saturating_sub(i))?;
            table.entries.push_back(Entry { key, item });
        }
        table.after.extend(table.entries.len(), self.2);
        Ok(List {
            store: Rc::new(Store {
                table: RefCell::new(table),
                key: Box::new(self.1),
                render: R::adapter(render),
                height: self.2,
                preserve: true.into(),
                follow: Follow::Never.into(),
                listener: RefCell::new(None),
            }),
            attributes: {
                let mut attrs = Attributes::default();
                attrs.layout.min_width = 300;
                attrs.layout.min_height = 192;
                attrs
            },
            pulled: None,
        })
    }
}
impl<T: 'static> List<T> {
    pub fn handle(&self) -> ListHandle<T> {
        ListHandle(Rc::downgrade(&self.store))
    }
    #[must_use]
    pub fn preserve_scroll_position(self, on: bool) -> Self {
        self.store.preserve.set(on);
        self
    }
    #[must_use]
    pub fn follow_end(self, follow: Follow) -> Self {
        self.store.follow.set(follow);
        self
    }
    /// Let the person pull the list down to load it again. `load` runs when
    /// they do. The platform shows its own sign of work for as long as
    /// `refreshing` is true: set that state when the load starts and clear
    /// it when the load ends. iOS and Android have this gesture. A desktop
    /// and a browser have none and never call `load`.
    #[must_use]
    pub fn refresh(
        mut self,
        refreshing: impl Fn() -> bool + 'static,
        load: impl Fn() + 'static,
    ) -> Self {
        self.pulled = Some(Rc::new(load));
        self.attributes
            .native
            .push(rnkit_view::NativeHook::bound(refreshing, |on| {
                rnkit_core::Hook::new(rnkit_view::Refreshing(*on))
            }));
        self
    }
    #[doc(hidden)]
    pub fn source(&self) -> Source {
        Source {
            data: self.store.clone(),
            pulled: self.pulled.clone(),
            parent: rnkit_lifecycle::try_updater(),
            models: matches!(&self.store.render, RowRenderer::View(_))
                .then(rnkit_reactive::ModelScope::current),
            width: self.attributes.layout.min_width.max(1),
            viewport_height: self.attributes.layout.min_height.max(1),
        }
    }
}
impl<T: 'static> SizeExt for List<T> {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl<T: 'static> View for List<T> {
    fn into_node(mut self) -> Node {
        self.attributes.scrolls = true;
        #[cfg(rnkit_vm_guest)]
        {
            crate::guest::viewport(self.source(), self.attributes)
        }
        #[cfg(not(rnkit_vm_guest))]
        Node::Native {
            tinted: false,
            create: Hook::new(self.source()),
            attributes: self.attributes,
        }
    }
}

impl<T> ListHandle<T> {
    fn store(&self) -> Result<Rc<Store<T>>, ListError> {
        self.0.upgrade().ok_or(ListError::Detached)
    }
    pub fn prepend(&self, items: impl IntoIterator<Item = T>) -> Result<(), ListError> {
        self.insert(Placement::Start, items)
    }
    pub fn append(&self, items: impl IntoIterator<Item = T>) -> Result<(), ListError> {
        self.insert(Placement::End(None), items)
    }
    /// Append and update the viewport in one native change. Override the
    /// list's policy only for this batch, for example when sending a draft.
    pub fn append_with_follow(
        &self,
        items: impl IntoIterator<Item = T>,
        follow: Follow,
    ) -> Result<(), ListError> {
        self.insert(Placement::End(Some(follow)), items)
    }
    fn insert(
        &self,
        placement: Placement,
        items: impl IntoIterator<Item = T>,
    ) -> Result<(), ListError> {
        let store = self.store()?;
        let mut keys = Slots::default();
        let items = items.into_iter();
        let estimate = items.size_hint().0;
        if estimate > i32::MAX as usize {
            return Err(ListError::TooManyRows);
        }
        let mut batch = Vec::with_capacity(estimate);
        for item in items {
            let key = (store.key)(&item);
            keys.insert(
                key,
                batch.len() as i64,
                estimate.saturating_sub(batch.len()),
            )?;
            batch.push(Entry { key, item });
        }
        let count = batch.len();
        let mut table = store.table.borrow_mut();
        let end = matches!(placement, Placement::End(_));
        let follow = match placement {
            Placement::End(Some(policy)) => policy,
            _ => store.follow.get(),
        };
        let index = table.target(placement)?;
        if count == 0 {
            return Ok(());
        }
        if count > i32::MAX as usize - table.entries.len() {
            return Err(ListError::TooManyRows);
        }
        for entry in &batch {
            if table.slots.get(entry.key).is_some() {
                return Err(ListError::Duplicate(entry.key));
            }
        }
        if index > 0 && index < table.entries.len() {
            table.put(index, batch, store.height);
            drop(table);
            store.notify(Change::Insert {
                index,
                count,
                preserve: store.preserve.get(),
            });
            return Ok(());
        }
        let front = index == 0 && !end;
        if front {
            batch.reverse()
        }
        let had_rows = !table.entries.is_empty();
        let first = if front {
            -(table.before.len() as i64) - 1
        } else {
            table.after.len() as i64
        };
        for (i, entry) in batch.iter().enumerate() {
            let slot = if front {
                first - i as i64
            } else {
                first + i as i64
            };
            table.slots.insert(entry.key, slot, count - i)?;
        }
        if front {
            table.before.extend(count, store.height);
            for entry in batch {
                table.entries.push_front(entry)
            }
        } else {
            table.after.extend(count, store.height);
            table.entries.extend(batch)
        }
        drop(table);
        store.notify(if front {
            Change::Prepend {
                count,
                extent: count as u64 * u64::from(store.height),
                // Loading the first page has no reading position to preserve.
                preserve: had_rows && store.preserve.get(),
            }
        } else {
            Change::Append { count, follow }
        });
        Ok(())
    }
    pub fn replace(&self, key: u64, next: T) -> Result<(), ListError> {
        let store = self.store()?;
        if (store.key)(&next) != key {
            return Err(ListError::KeyChanged);
        }
        let mut t = store.table.borrow_mut();
        let index = t.index(key).ok_or(ListError::Missing(key))?;
        let old = std::mem::replace(&mut t.entries[index].item, next);
        let top = t.top(index);
        drop(t);
        store.notify(Change::Update {
            index,
            top,
            delta: 0,
            preserve: store.preserve.get(),
        });
        drop(old);
        Ok(())
    }
    /// Apply a late measurement by key, even after prepending other items.
    pub fn set_height(&self, key: u64, height: u16) -> Result<(), ListError> {
        if height == 0 {
            return Err(ListError::InvalidHeight);
        }
        let store = self.store()?;
        let mut t = store.table.borrow_mut();
        let index = t.index(key).ok_or(ListError::Missing(key))?;
        let delta = t.set_height(index, height);
        if delta == 0 {
            return Ok(());
        }
        let top = t.top(index);
        drop(t);
        store.notify(Change::Update {
            index,
            top,
            delta,
            preserve: store.preserve.get(),
        });
        Ok(())
    }
    pub fn scroll_to_key(&self, key: u64) -> Result<(), ListError> {
        let store = self.store()?;
        let index = store
            .table
            .borrow()
            .index(key)
            .ok_or(ListError::Missing(key))?;
        store.notify(Change::Scroll { index, end: false });
        Ok(())
    }
    pub fn scroll_to_start(&self) {
        self.edge(false)
    }
    pub fn scroll_to_end(&self) {
        self.edge(true)
    }
    fn edge(&self, end: bool) {
        if let Ok(s) = self.store() {
            let count = s.table.borrow().entries.len();
            if count > 0 {
                s.notify(Change::Scroll {
                    index: if end { count - 1 } else { 0 },
                    end,
                })
            }
        }
    }
}

trait Data {
    fn len(&self) -> usize;
    fn top(&self, i: usize) -> u64;
    fn height(&self, i: usize) -> u64;
    fn at(&self, y: u64) -> usize;
    fn key(&self, i: usize) -> Option<u64>;
    fn index_of(&self, key: u64) -> Option<usize>;
    fn text(&self, _i: usize) -> Option<String> {
        None
    }
    fn render(&self, i: usize) -> Option<Node>;
    fn listen(&self, listener: Weak<Listener>);
}
impl<T> Data for Store<T> {
    fn len(&self) -> usize {
        self.table.borrow().entries.len()
    }
    fn top(&self, i: usize) -> u64 {
        let t = self.table.borrow();
        t.top(i.min(t.entries.len()))
    }
    fn height(&self, i: usize) -> u64 {
        let t = self.table.borrow();
        if i < t.entries.len() {
            u64::from(t.height(i))
        } else {
            0
        }
    }
    fn at(&self, y: u64) -> usize {
        let t = self.table.borrow();
        let n = t.before.len();
        let before = t.before.extent();
        if y < before {
            n - 1 - t.before.at(before - y - 1)
        } else {
            n + t.after.at(y - before)
        }
    }
    fn index_of(&self, key: u64) -> Option<usize> {
        self.table.borrow().index(key)
    }
    fn key(&self, i: usize) -> Option<u64> {
        self.table.borrow().entries.get(i).map(|e| e.key)
    }
    fn text(&self, i: usize) -> Option<String> {
        let RowRenderer::Text(label) = &self.render else {
            return None;
        };
        let table = self.table.borrow();
        Some(label(&table.entries.get(i)?.item))
    }
    fn render(&self, i: usize) -> Option<Node> {
        let RowRenderer::View(view) = &self.render else {
            return None;
        };
        let table = self.table.borrow();
        Some(view(&table.entries.get(i)?.item))
    }
    fn listen(&self, listener: Weak<Listener>) {
        self.listener.replace(Some(listener));
    }
}

#[derive(Clone)]
pub struct Source {
    pulled: Option<Rc<dyn Fn()>>,
    parent: Option<rnkit_lifecycle::Updater>,
    data: Rc<dyn Data>,
    models: Option<rnkit_reactive::ModelScope>,
    pub width: u16,
    pub viewport_height: u16,
}
impl Source {
    /// Whether the person can pull this list down to load it again.
    pub fn can_pull(&self) -> bool {
        self.pulled.is_some()
    }
    /// The person pulled. A platform says so from its own gesture, outside
    /// an event of the kit: run the load in the screen of the list and draw
    /// what it changed.
    pub fn pull(&self) {
        let Some(load) = &self.pulled else { return };
        match &self.parent {
            Some(owner) => drop(owner.run(|| load())),
            None => load(),
        }
    }
    pub fn len(&self) -> usize {
        self.data.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn index_of(&self, key: u64) -> Option<usize> {
        self.data.index_of(key)
    }
    pub fn key(&self, i: usize) -> Option<u64> {
        self.data.key(i)
    }
    pub fn text(&self, i: usize) -> Option<String> {
        self.data.text(i)
    }
    pub fn is_view(&self) -> bool {
        self.models.is_some()
    }
    pub fn top(&self, i: usize) -> u64 {
        self.data.top(i)
    }
    pub fn height(&self, i: usize) -> u64 {
        self.data.height(i)
    }
    pub fn extent(&self) -> u64 {
        self.top(self.len())
    }
    /// Half-open coordinates. At or beyond the end returns len().
    pub fn at(&self, y: u64) -> usize {
        self.data.at(y)
    }
    pub fn mount(&self) -> Mount {
        Mount {
            token: SOURCES.with(|s| {
                s.insert(Mounted {
                    source: Rc::new(self.clone()),
                    next: 1.into(),
                    rows: RefCell::default(),
                })
            }),
            listener: None,
        }
    }
}
type Close = Box<dyn FnOnce()>;
struct Mounted {
    source: Rc<Source>,
    next: std::cell::Cell<u64>,
    rows: RefCell<HashMap<u64, Close>>,
}
impl Drop for Mounted {
    fn drop(&mut self) {
        for (_, close) in self.rows.get_mut().drain() {
            close()
        }
    }
}
thread_local! {static SOURCES:rnkit_platform::Registry<Mounted>=rnkit_platform::Registry::default();}
pub fn lookup(token: u64) -> Option<Rc<Source>> {
    SOURCES
        .try_with(|s| s.get(token))
        .ok()
        .flatten()
        .map(|m| m.source.clone())
}

/// Adapter-only root, with a fresh local state scope each time.
pub struct RowView {
    parent: Option<rnkit_lifecycle::Updater>,
    models: rnkit_reactive::ModelScope,
    node: Node,
}
impl View for RowView {
    fn parent_updater(&self) -> Option<rnkit_lifecycle::Updater> {
        self.parent.clone()
    }
    fn model_scope(&self) -> Option<rnkit_reactive::ModelScope> {
        Some(self.models.clone())
    }
    fn into_node(self) -> Node {
        self.node
    }
}
/// Zero denotes an expired list, invalid index, text list or failed mount.
pub fn bind_row(token: u64, index: usize, open: impl FnOnce(RowView) -> Option<Close>) -> u64 {
    let Some(mounted) = SOURCES.with(|s| s.get(token)) else {
        return 0;
    };
    let Some(models) = mounted.source.models.clone() else {
        return 0;
    };
    let data = mounted.source.data.clone();
    if index >= data.len() {
        return 0;
    }
    let node = rnkit_view::component("ListRow", move || {
        data.render(index).expect("row renderer must return a view")
    })
    .into_node();
    let Some(close) = open(RowView {
        parent: mounted.source.parent.clone(),
        models,
        node,
    }) else {
        return 0;
    };
    let id = mounted.next.get();
    mounted
        .next
        .set(id.checked_add(1).expect("row token exhausted"));
    mounted.rows.borrow_mut().insert(id, close);
    id
}
pub fn unbind_row(token: u64, slot: u64) {
    if slot == 0 {
        return;
    }
    let close = SOURCES
        .try_with(|s| s.get(token))
        .ok()
        .flatten()
        .and_then(|m| m.rows.borrow_mut().remove(&slot));
    if let Some(close) = close {
        close()
    }
}
pub struct Mount {
    token: u64,
    listener: Option<Rc<Listener>>,
}
impl Mount {
    pub fn token(&self) -> u64 {
        self.token
    }
    pub fn listen(&mut self, f: impl Fn(Change) + 'static) {
        let cb: Rc<Listener> = Rc::new(f);
        lookup(self.token).unwrap().data.listen(Rc::downgrade(&cb));
        self.listener = Some(cb);
    }
}
impl Drop for Mount {
    fn drop(&mut self) {
        let _ = SOURCES.try_with(|s| s.remove(self.token));
    }
}
