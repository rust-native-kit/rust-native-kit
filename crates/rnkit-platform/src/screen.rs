//! How a development tool sees and uses a window. An adapter registers each
//! window it opens. Only development builds contain any of this.
use crate::EventSink;
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    rc::Rc,
};

/// An encoded picture of a whole window.
pub struct Picture {
    /// `jpeg` or `png`.
    pub format: &'static str,
    pub bytes: Vec<u8>,
}
pub type Deliver = Box<dyn FnOnce(Option<Picture>)>;

pub trait Window {
    /// Logical width and height.
    fn size(&self) -> [f32; 2];
    /// Left, top, width and height of a view, from the top left of the window.
    fn frame(&self, view: u64) -> Option<[f32; 4]>;
    /// Draw the window. The answer can come at once or in a later turn.
    fn picture(&self, deliver: Deliver) {
        deliver(None)
    }
    fn events(&self) -> EventSink;
}

thread_local! {
    static WINDOWS: RefCell<BTreeMap<u64, Rc<dyn Window>>> = RefCell::default();
}

/// Keeps a window visible to the tools until it closes.
#[must_use]
pub struct Shown(u64);
impl Drop for Shown {
    fn drop(&mut self) {
        let _ = WINDOWS.try_with(|all| all.borrow_mut().remove(&self.0));
    }
}
pub fn show(window: u64, host: impl Window + 'static) -> Shown {
    WINDOWS.with_borrow_mut(|all| all.insert(window, Rc::new(host)));
    Shown(window)
}
pub fn find(window: u64) -> Option<Rc<dyn Window>> {
    WINDOWS.with_borrow(|all| all.get(&window).cloned())
}

/// The native views of one window by the number of their [`rnkit_core::ViewId`].
pub struct Views<T>(Rc<RefCell<HashMap<u64, T>>>);
impl<T> Clone for Views<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Default for Views<T> {
    fn default() -> Self {
        Self(Rc::default())
    }
}
impl<T> Views<T> {
    pub fn insert(&self, id: u64, view: T) {
        self.0.borrow_mut().insert(id, view);
    }
    pub fn remove(&self, id: u64) {
        self.0.borrow_mut().remove(&id);
    }
    pub fn clear(&self) {
        self.0.borrow_mut().clear();
    }
    pub fn with<U>(&self, id: u64, read: impl FnOnce(&T) -> U) -> Option<U> {
        self.0.borrow().get(&id).map(read)
    }
}
