//! A small, in-flow grid and a keyed grid that uses each native list's row recycler.
//! Column positions are delegated to horizontal native stacks.
use super::{Change, Data, Key, ListError, Listener, Slots, Source};
#[cfg(not(rnkit_vm_guest))]
use rnkit_core::Hook;
use rnkit_view::{Attributes, Node, SizeExt, Stack, StackAxis, View, stack, view};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

#[derive(Clone, Copy)]
struct Tracks {
    columns: u16,
    width: u16,
    height: u16,
    x: u16,
    y: u16,
}

impl Tracks {
    fn span(self, n: u16) -> Option<u16> {
        self.width
            .checked_mul(n)?
            .checked_add(self.x.checked_mul(n.saturating_sub(1))?)
    }
    fn stride(self) -> u64 {
        u64::from(self.height) + u64::from(self.y)
    }
    fn row(self, mut children: Vec<Node>) -> Stack {
        debug_assert!(!children.is_empty() && children.len() <= usize::from(self.columns));
        // A single empty trailing span keeps a partial row at the logical
        // leading edge, including in right-to-left layouts.
        let missing = self.columns - children.len() as u16;
        if missing > 0 {
            children.push(
                view()
                    .dimensions(self.span(missing).unwrap(), self.height)
                    .into_node(),
            );
        }
        stack(StackAxis::Horizontal, children).gap(self.x)
    }
    fn cell(self, node: Node) -> Node {
        // Keep the action itself at cell size. Reuse the existing scope and
        // constraints instead of adding a stack around every interactive cell.
        let mut node = node;
        let attrs = match &mut node {
            Node::Scope { .. } => {
                let Node::Scope { kind, name, build } = node else {
                    unreachable!()
                };
                return Node::Scope {
                    kind,
                    name,
                    build: Box::new(move |dismiss| self.cell(build(dismiss))),
                };
            }
            // A platform object (for example an image) owns its intrinsic
            // frame. Center it in the cell without changing its request.
            Node::Native { .. } => {
                return view()
                    .dimensions(self.width, self.height)
                    .child(node)
                    .into_node();
            }
            Node::Level { attributes, .. }
            | Node::Text { attributes, .. }
            | Node::TextField { attributes, .. }
            | Node::Button { attributes, .. }
            | Node::Scroll { attributes, .. }
            | Node::Stack { attributes, .. }
            | Node::Overlay { attributes, .. } => attributes,
        };
        attrs.layout.fixed_width = true;
        attrs.layout.fixed_height = true;
        attrs.layout.min_width = self.width;
        attrs.layout.min_height = self.height;
        node
    }
}

#[must_use]
pub struct GridItems<I, K = ()> {
    items: I,
    key: K,
    tracks: Tracks,
}
pub struct CellKey<K>(K);

/// Omit `key` for short grids within a page. Add `key` for a bounded,
/// independently scrolling grid that only builds requested rows.
pub fn grid<I: IntoIterator>(items: I) -> GridItems<I> {
    GridItems {
        items,
        key: (),
        tracks: Tracks {
            columns: 3,
            width: 88,
            height: 88,
            x: 0,
            y: 0,
        },
    }
}
impl<I, K> GridItems<I, K> {
    pub fn columns(mut self, columns: u16) -> Self {
        self.tracks.columns = columns;
        self
    }
    pub fn cell_size(mut self, width: u16, height: u16) -> Self {
        self.tracks.width = width;
        self.tracks.height = height;
        self
    }
    pub fn gap(self, gap: u16) -> Self {
        self.column_gap(gap).row_gap(gap)
    }
    pub fn column_gap(mut self, gap: u16) -> Self {
        self.tracks.x = gap;
        self
    }
    pub fn row_gap(mut self, gap: u16) -> Self {
        self.tracks.y = gap;
        self
    }
    fn validate(&self) -> Result<u16, ListError> {
        let t = self.tracks;
        if t.columns == 0 || t.width == 0 || t.height == 0 || t.stride() > u64::from(u16::MAX) {
            return Err(ListError::InvalidGrid);
        }
        t.span(t.columns).ok_or(ListError::InvalidGrid)
    }
}

impl<I: IntoIterator> GridItems<I> {
    pub fn key<K: Fn(&I::Item) -> u64 + 'static>(self, key: K) -> GridItems<I, CellKey<K>> {
        GridItems {
            items: self.items,
            tracks: self.tracks,
            key: CellKey(key),
        }
    }
    /// An in-flow, fully mounted grid. The caller supplies scrolling if needed.
    pub fn render<V: View>(self, render: impl FnMut(&I::Item) -> V) -> Stack {
        self.try_render(render).expect("invalid grid dimensions")
    }
    pub fn try_render<V: View>(
        self,
        mut render: impl FnMut(&I::Item) -> V,
    ) -> Result<Stack, ListError> {
        self.validate()?;
        let t = self.tracks;
        let mut result = view().gap(t.y);
        let mut cells = Vec::new();
        for item in self.items {
            cells.push(t.cell(render(&item).into_node()));
            if cells.len() == usize::from(t.columns) {
                result = result.child(t.row(std::mem::take(&mut cells)));
            }
        }
        if !cells.is_empty() {
            result = result.child(t.row(cells));
        }
        Ok(result)
    }
}

struct Entries<T> {
    items: Vec<(u64, T)>,
    indices: Slots,
}
impl<T> Entries<T> {
    fn new(
        items: impl IntoIterator<Item = T>,
        key: &dyn Fn(&T) -> u64,
        columns: u16,
    ) -> Result<Self, ListError> {
        let items = items.into_iter();
        let n = items.size_hint().0;
        let limit = (i32::MAX as usize).saturating_mul(usize::from(columns));
        if n > limit {
            return Err(ListError::TooManyRows);
        }
        let mut result = Self {
            items: Vec::with_capacity(n),
            indices: Slots::default(),
        };
        for item in items {
            let k = key(&item);
            let i = result.items.len();
            if i >= limit {
                return Err(ListError::TooManyRows);
            }
            result.indices.insert(k, i as i64, n.saturating_sub(i))?;
            result.items.push((k, item));
        }
        Ok(result)
    }
}

struct Table<T> {
    entries: RefCell<Entries<T>>,
    tracks: Tracks,
    key: Key<T>,
    render: Box<dyn Fn(&T) -> Node>,
    listener: RefCell<Option<Weak<Listener>>>,
}
impl<T> Table<T> {
    fn notify(&self, change: Change) {
        let next = self.listener.borrow().as_ref().and_then(Weak::upgrade);
        if let Some(f) = next {
            f(change)
        }
    }
    fn columns(&self) -> usize {
        self.tracks.columns.into()
    }
    fn update(&self, index: usize) {
        self.notify(Change::Update {
            index,
            top: self.top(index),
            delta: 0,
            preserve: true,
        });
    }
}
impl<T> Data for Table<T> {
    fn len(&self) -> usize {
        self.entries.borrow().items.len().div_ceil(self.columns())
    }
    fn top(&self, i: usize) -> u64 {
        i.min(self.len()) as u64 * self.tracks.stride()
    }
    fn height(&self, i: usize) -> u64 {
        if i < self.len() {
            self.tracks.stride()
        } else {
            0
        }
    }
    fn at(&self, y: u64) -> usize {
        (y / self.tracks.stride()).min(self.len() as u64) as usize
    }
    fn index_of(&self, key: u64) -> Option<usize> {
        let at = self.entries.borrow().indices.get(key)? as usize;
        at.is_multiple_of(self.columns())
            .then_some(at / self.columns())
    }
    fn key(&self, i: usize) -> Option<u64> {
        self.entries
            .borrow()
            .items
            .get(i.checked_mul(self.columns())?)
            .map(|e| e.0)
    }
    fn render(&self, i: usize) -> Option<Node> {
        let entries = self.entries.borrow();
        let start = i.checked_mul(self.columns())?;
        if start >= entries.items.len() {
            return None;
        }
        let end = (start + self.columns()).min(entries.items.len());
        let children = entries.items[start..end]
            .iter()
            .map(|(_, item)| self.tracks.cell((self.render)(item)))
            .collect();
        Some(self.tracks.row(children).into_node())
    }
    fn listen(&self, callback: Weak<Listener>) {
        self.listener.replace(Some(callback));
    }
}

/// The model contains data and a key index, never a view per item.
#[must_use]
pub struct Grid<T> {
    table: Rc<Table<T>>,
    attributes: Attributes,
}

impl<T: 'static, I: IntoIterator<Item = T>, K: Fn(&T) -> u64 + 'static> GridItems<I, CellKey<K>> {
    pub fn render<V: View>(self, render: impl Fn(&T) -> V + 'static) -> Grid<T> {
        self.try_render(render).expect("invalid grid data")
    }
    pub fn try_render<V: View>(
        self,
        render: impl Fn(&T) -> V + 'static,
    ) -> Result<Grid<T>, ListError> {
        let width = self.validate()?;
        let key = self.key.0;
        let entries = Entries::new(self.items, &key, self.tracks.columns)?;
        let mut attributes = Attributes::default();
        attributes.layout.min_width = width;
        attributes.layout.min_height = 192;
        Ok(Grid {
            table: Rc::new(Table {
                entries: RefCell::new(entries),
                tracks: self.tracks,
                key: Box::new(key),
                render: Box::new(move |item| render(item).into_node()),
                listener: RefCell::default(),
            }),
            attributes,
        })
    }
}
impl<T: 'static> Grid<T> {
    pub fn handle(&self) -> GridHandle<T> {
        GridHandle(Rc::downgrade(&self.table))
    }
    #[doc(hidden)]
    pub fn source(&self) -> Source {
        Source {
            data: self.table.clone(),
            pulled: None,
            parent: rnkit_lifecycle::try_updater(),
            models: Some(rnkit_reactive::ModelScope::current()),
            width: self.attributes.layout.min_width.max(1),
            viewport_height: self.attributes.layout.min_height.max(1),
        }
    }
}
impl<T: 'static> SizeExt for Grid<T> {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl<T: 'static> View for Grid<T> {
    fn into_node(self) -> Node {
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

pub struct GridHandle<T>(Weak<Table<T>>);
impl<T> Clone for GridHandle<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> GridHandle<T> {
    fn table(&self) -> Result<Rc<Table<T>>, ListError> {
        self.0.upgrade().ok_or(ListError::Detached)
    }
    pub fn scroll_to_key(&self, key: u64) -> Result<(), ListError> {
        let t = self.table()?;
        let i = t
            .entries
            .borrow()
            .indices
            .get(key)
            .ok_or(ListError::Missing(key))? as usize;
        t.notify(Change::Scroll {
            index: i / t.columns(),
            end: false,
        });
        Ok(())
    }
    pub fn scroll_to_start(&self) {
        self.edge(false)
    }
    pub fn scroll_to_end(&self) {
        self.edge(true)
    }
    fn edge(&self, end: bool) {
        if let Some(t) = self.0.upgrade() {
            let len = t.len();
            if len > 0 {
                t.notify(Change::Scroll {
                    index: if end { len - 1 } else { 0 },
                    end,
                });
            }
        }
    }
    pub fn replace(&self, key: u64, item: T) -> Result<(), ListError> {
        let t = self.table()?;
        if (t.key)(&item) != key {
            return Err(ListError::KeyChanged);
        }
        let (i, old) = {
            let mut data = t.entries.borrow_mut();
            let i = data.indices.get(key).ok_or(ListError::Missing(key))? as usize;
            (i, std::mem::replace(&mut data.items[i].1, item))
        };
        t.update(i / t.columns());
        drop(old);
        Ok(())
    }
    /// Reject duplicate keys before publishing either the tail refresh or
    /// the newly added row count. The preceding cells keep their positions.
    pub fn append(&self, items: impl IntoIterator<Item = T>) -> Result<(), ListError> {
        let t = self.table()?;
        let batch = Entries::new(items, &*t.key, t.tracks.columns)?;
        if batch.items.is_empty() {
            return Ok(());
        }
        let old_rows = t.len();
        let partial = {
            let mut data = t.entries.borrow_mut();
            let n = data.items.len();
            if n.checked_add(batch.items.len())
                .is_none_or(|len| len.div_ceil(t.columns()) > i32::MAX as usize)
            {
                return Err(ListError::TooManyRows);
            }
            for (key, _) in &batch.items {
                if data.indices.get(*key).is_some() {
                    return Err(ListError::Duplicate(*key));
                }
            }
            for (i, (key, _)) in batch.items.iter().enumerate() {
                data.indices
                    .insert(*key, (n + i) as i64, batch.items.len() - i)?;
            }
            data.items.extend(batch.items);
            !n.is_multiple_of(t.columns())
        };
        let count = t.len() - old_rows;
        if count > 0 {
            t.notify(Change::Append {
                count,
                follow: super::Follow::Never,
            });
        }
        if partial {
            t.update(old_rows - 1);
        }
        Ok(())
    }
}
