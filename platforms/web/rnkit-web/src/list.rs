use rnkit_list::{Change, Mount, Source};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Document, Element, Event, ResizeObserver};

pub(super) struct VirtualList {
    viewport: Element,
    scroll: Closure<dyn Fn(Event)>,
    observer: ResizeObserver,
    _resize: Closure<dyn Fn()>,
    _mount: Mount,
}
impl Drop for VirtualList {
    fn drop(&mut self) {
        self.observer.disconnect();
        let _ = self
            .viewport
            .remove_event_listener_with_callback("scroll", self.scroll.as_ref().unchecked_ref());
    }
}
struct Cell {
    element: Element,
    key: std::cell::Cell<u64>,
    slot: std::cell::Cell<u64>,
}
impl std::ops::Deref for Cell {
    type Target = Element;
    fn deref(&self) -> &Element {
        &self.element
    }
}
struct Window {
    token: u64,
    data: Source,
    viewport: Element,
    body: Element,
    document: Document,
    height: u32,
    first: usize,
    cells: VecDeque<Cell>,
}
impl VirtualList {
    pub fn new(doc: &Document, data: &Source) -> Result<(Element, Self), JsValue> {
        let viewport = doc.create_element("div")?;
        viewport.set_attribute("role", "list")?;
        viewport.set_attribute("tabindex", "0")?;
        viewport.set_attribute(
            "style",
            &format!(
                "flex:none;overflow:auto;overflow-anchor:none;width:{}px;height:{}px",
                data.width, data.viewport_height
            ),
        )?;
        let body = doc.create_element("div")?;
        viewport.append_child(&body)?;
        let mut mount = data.mount();
        let mut window = Window {
            token: mount.token(),
            data: data.clone(),
            viewport: viewport.clone(),
            body,
            document: doc.clone(),
            height: data.viewport_height.into(),
            first: 0,
            cells: VecDeque::new(),
        };
        window.resize();
        window.show(0, true);
        let window = Rc::new(RefCell::new(window));
        let handler = window.clone();
        mount.listen(move |change| handler.borrow_mut().apply(change));
        // A flex track or a new window size can change the realized range
        // without a scroll event. The source contains only the initial size.
        let measured = window.clone();
        let resize = Closure::<dyn Fn()>::own_aborting(move || {
            let mut w = measured.borrow_mut();
            if w.measure() {
                let y = w.viewport.scroll_top().max(0) as u64;
                w.show(y, false);
            }
        });
        let observer = ResizeObserver::new(resize.as_ref().unchecked_ref())?;
        observer.observe(&viewport);
        let scroll = Closure::<dyn Fn(Event)>::own_aborting(move |_| {
            let mut w = window.borrow_mut();
            let y = w.viewport.scroll_top().max(0) as u64;
            w.show(y, false);
        });
        viewport.add_event_listener_with_callback("scroll", scroll.as_ref().unchecked_ref())?;
        Ok((
            viewport.clone(),
            Self {
                viewport,
                scroll,
                observer,
                _resize: resize,
                _mount: mount,
            },
        ))
    }
}
impl Window {
    fn bind(&self, cell: &Cell, index: usize) {
        let key = self.data.key(index).unwrap();
        cell.key.set(key);
        cell.set_attribute("data-key", &key.to_string()).unwrap();
        if !self.data.is_view() {
            cell.set_text_content(self.data.text(index).as_deref());
            return;
        }
        rnkit_list::unbind_row(self.token, cell.slot.replace(0));
        let slot = rnkit_list::bind_row(self.token, index, |row| {
            let mount = super::MountPoint {
                document: self.document.clone(),
                root: cell.element.clone(),
            };
            let host = rnkit_runtime::Host::new(|events| mount.connect(events));
            host.mount(row);
            Some(Box::new(move || host.close()))
        });
        cell.slot.set(slot);
    }
    fn resize(&self) {
        self.body
            .set_attribute(
                "style",
                &format!("position:relative;height:{}px", self.data.extent()),
            )
            .unwrap();
    }
    fn measure(&mut self) -> bool {
        let height = self.viewport.client_height();
        if height <= 0 || self.height == height as u32 {
            return false;
        }
        self.height = height as u32;
        true
    }
    fn apply(&mut self, c: Change) {
        if let Change::Update {
            index, delta: 0, ..
        } = c
        {
            if let Some(el) = index
                .checked_sub(self.first)
                .and_then(|n| self.cells.get(n))
            {
                self.bind(el, index);
            }
            return;
        }
        // A command may be issued before the first ResizeObserver delivery.
        self.measure();
        let y = self.data.scroll_offset(
            c,
            f64::from(self.viewport.scroll_top()),
            f64::from(self.height),
        ) as u64;
        if let Change::Prepend { count, .. } = c {
            self.first += count;
        }
        let relayout = !matches!(c, Change::Scroll { .. });
        if relayout {
            self.resize();
        }
        self.viewport.set_scroll_top(y as i32);
        match c {
            Change::Insert { .. } | Change::Remove { .. } | Change::Clear => {
                self.reconcile(y, None)
            }
            Change::Move { to, .. } => self.reconcile(y, Some(to)),
            _ => {}
        }
        self.show(y, relayout);
    }
    fn range(&self, y: u64) -> std::ops::Range<usize> {
        let first = self.data.at(y).saturating_sub(2);
        let last = (self.data.at(y + u64::from(self.height)) + 3).min(self.data.len());
        first..last
    }
    // Keep the row host, subscriptions and DOM subtree for each surviving key.
    // Work only on the viewport and its overscan, not the full data source.
    fn reconcile(&mut self, y: u64, moved: Option<usize>) {
        let range = self.range(y);
        let mut kept: Vec<Option<Cell>> = (0..range.len()).map(|_| None).collect();
        for cell in self.cells.drain(..) {
            if let Some(i) = self
                .data
                .index_of(cell.key.get())
                .filter(|i| range.contains(i))
            {
                kept[i - range.start] = Some(cell);
            } else {
                rnkit_list::unbind_row(self.token, cell.slot.get());
                cell.remove();
            }
        }
        self.first = range.start;
        for (i, old) in range.zip(kept).rev() {
            let next = self.cells.front().map(|el| el.as_ref());
            let cell = if let Some(old) = old {
                if moved == Some(i) && old.next_sibling().as_ref() != next {
                    self.reorder(&old, next);
                }
                old
            } else {
                let cell = self.new_cell();
                self.body.insert_before(&cell, next).unwrap();
                self.bind(&cell, i);
                cell
            };
            self.cells.push_front(cell);
        }
    }
    fn reorder(&self, cell: &Cell, next: Option<&web_sys::Node>) {
        // Prefer an atomic DOM move. Older engines detach on insertBefore,
        // which can close an active IME or lose selection on the moved row.
        if let Ok(f) = js_sys::Reflect::get(&self.body, &"moveBefore".into())
            && let Some(method) = f.dyn_ref::<js_sys::Function>()
            && method
                .call2(
                    &self.body,
                    &cell.element,
                    next.map_or(&JsValue::NULL, AsRef::as_ref),
                )
                .is_ok()
        {
            return;
        }
        if let Some(active) = self.document.active_element()
            && cell.contains(Some(&active))
        {
            // All following cells are already in final order. Place the
            // others around this row without detaching the active element.
            let mut tail = cell.next_sibling();
            while let Some(node) = tail.filter(|node| Some(node) != next) {
                tail = node.next_sibling();
                self.body.insert_before(&node, Some(cell)).unwrap();
            }
            for after in &self.cells {
                self.body.append_child(after).unwrap();
            }
            return;
        }
        self.body.insert_before(cell, next).unwrap();
    }
    fn show(&mut self, y: u64, relayout: bool) {
        let range = self.range(y);
        let (first, last) = (range.start, range.end);
        let kept = self.first..self.first + self.cells.len();
        if !relayout && kept == (first..last) {
            return;
        }
        let mut recycled = Vec::new();
        while self.first < first && !self.cells.is_empty() {
            recycled.push(self.cells.pop_front().unwrap());
            self.first += 1;
        }
        while self.first + self.cells.len() > last && !self.cells.is_empty() {
            recycled.push(self.cells.pop_back().unwrap());
        }
        if self.cells.is_empty() {
            self.first = first
        }
        while self.first > first {
            let el = recycled.pop().unwrap_or_else(|| self.new_cell());
            self.body
                .insert_before(&el, self.cells.front().map(|n| n.as_ref()))
                .unwrap();
            self.first -= 1;
            self.cells.push_front(el);
        }
        while self.cells.len() < last - first {
            let el = recycled.pop().unwrap_or_else(|| self.new_cell());
            self.body.append_child(&el).unwrap();
            self.cells.push_back(el);
        }
        for el in recycled {
            rnkit_list::unbind_row(self.token, el.slot.get());
            el.remove();
        }
        for (n, el) in self.cells.iter().enumerate() {
            let i = first + n;
            if !kept.contains(&i) {
                self.bind(el, i);
            } else if !relayout {
                continue;
            }
            el.set_attribute("aria-posinset", &(i + 1).to_string())
                .unwrap();
            el.set_attribute("aria-setsize", &self.data.len().to_string())
                .unwrap();
            let style = if self.data.is_view() {
                "display:grid;grid-template:100% / 100%;place-items:center"
            } else {
                "display:flex;align-items:center;white-space:nowrap"
            };
            el.set_attribute(
                "style",
                &format!(
                    "position:absolute;inset-inline:0;top:{}px;height:{}px;overflow:hidden;{style}",
                    self.data.top(i),
                    self.data.height(i)
                ),
            )
            .unwrap();
        }
    }
    fn new_cell(&self) -> Cell {
        let el = self.document.create_element("div").unwrap();
        el.set_attribute("role", "listitem").unwrap();
        Cell {
            element: el,
            key: 0.into(),
            slot: 0.into(),
        }
    }
}
