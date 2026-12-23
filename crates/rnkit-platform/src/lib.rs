//! Thread-local input contract shared by the runtime and native adapters.
pub mod api;
pub mod bars;
pub mod browser;
pub mod device;
#[cfg(not(target_family = "wasm"))]
#[doc(hidden)]
pub mod files;
#[cfg(debug_assertions)]
pub mod screen;
use rnkit_core::ViewId;
pub use rnkit_gesture::{
    GestureTimer, PointerBatch, PointerEvent, PointerKind, PointerListener, PointerPhase,
    PointerTarget,
};
use std::rc::Rc;

/// Extra mobile input handling for an ordinary overlay and its close button.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum DrawerInput {
    Sidebar {
        open: bool,
        width: Option<u16>,
    },
    Surface {
        overlay: bool,
        scrim: u32,
        width: u16,
        radius: u16,
        edge: u16,
        duration: u32,
        open: bool,
        swipe: bool,
        haptics: bool,
        shadow: Option<u32>,
    },
    Dismiss,
}

/// Registered only with the local runtime. Native hosts report one activation
/// when the released pan changes the current state.
#[doc(hidden)]
pub struct DrawerAction(pub Rc<dyn Fn()>);

/// Native marked text never leaves the platform. Send the final buffer
/// once the IME finishes, including the restored buffer on cancellation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum Edit {
    Composing,
    Commit(String),
    /// Where the caret is, or the two ends of what is chosen, in UTF-16. None
    /// when nobody has been in the field.
    Selected(Option<(u32, u32)>),
}

/// Stable codes for optional interaction reporting. Clicks use Event::Press.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum PressChange {
    Down = 1,
    Up,
    Enter,
    Leave,
    Focus,
    Blur,
}
impl PressChange {
    pub fn from_wire(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::Down),
            2 => Some(Self::Up),
            3 => Some(Self::Enter),
            4 => Some(Self::Leave),
            5 => Some(Self::Focus),
            6 => Some(Self::Blur),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Pointer(ViewId, PointerBatch),
    Edit(ViewId, Edit),
    Adjust(ViewId, u16),
    Bar(ViewId, usize, Option<usize>),
    BrowserPath(ViewId, String),
    Press(ViewId),
    Interaction(ViewId, PressChange),
    Scroll(ViewId, u32, u32),
    Close,
}

/// One sink belongs to one window. Adapters can copy it into native callbacks.
#[derive(Clone)]
pub struct EventSink(Rc<dyn Fn(Event)>);

impl EventSink {
    pub fn new(receive: impl Fn(Event) + 'static) -> Self {
        Self(Rc::new(receive))
    }
    pub fn browser_path(&self, id: ViewId, path: &str) {
        (self.0)(Event::BrowserPath(id, path.to_owned()));
    }
    pub fn bar(&self, id: ViewId, tab: usize, action: Option<usize>) {
        (self.0)(Event::Bar(id, tab, action));
    }
    pub fn adjust(&self, id: ViewId, value: u16) {
        (self.0)(Event::Adjust(id, value));
    }
    pub fn edit(&self, id: ViewId, edit: Edit) {
        (self.0)(Event::Edit(id, edit));
    }
    pub fn interaction(&self, id: ViewId, change: PressChange) {
        (self.0)(Event::Interaction(id, change));
    }
    pub fn press(&self, id: ViewId) {
        (self.0)(Event::Press(id));
    }
    pub fn pointer(&self, id: ViewId, samples: impl Into<PointerBatch>) {
        (self.0)(Event::Pointer(id, samples.into()));
    }
    pub fn scroll(&self, id: ViewId, offset: u32, maximum: u32) {
        (self.0)(Event::Scroll(id, offset, maximum));
    }
    pub fn close(&self) {
        (self.0)(Event::Close);
    }
}

/// UI-thread registry for host handles passed over an ABI. Copy the Rc out
/// before executing user code so a callback may synchronously release it.
pub struct Registry<T>(std::cell::RefCell<std::collections::HashMap<u64, Rc<T>>>);

impl<T> Default for Registry<T> {
    fn default() -> Self {
        Self(Default::default())
    }
}

impl<T> Registry<T> {
    pub fn insert(&self, value: T) -> u64 {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        // Rust 1.100 has a new name for it, which earlier releases do not know.
        #[allow(deprecated)]
        let key = NEXT
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .expect("host id overflow");
        self.0.borrow_mut().insert(key, Rc::new(value));
        key
    }
    pub fn get(&self, key: u64) -> Option<Rc<T>> {
        self.0.borrow().get(&key).cloned()
    }
    /// Transfer ownership only between events. A callback holding a copy
    /// must still be able to use its original key if replacement is deferred.
    pub fn take_idle(&self, key: u64) -> Option<T> {
        let mut entries = self.0.borrow_mut();
        if Rc::strong_count(entries.get(&key)?) != 1 {
            return None;
        }
        Rc::into_inner(entries.remove(&key)?)
    }
    pub fn remove(&self, key: u64) -> Option<Rc<T>> {
        self.0.borrow_mut().remove(&key)
    }
}

/// Move UTF-16 offsets through a single replacement. Keep the unchanged
/// prefix and suffix anchored, and never split a surrogate pair when the
/// replacement is shorter. Only used for an actual model-to-control write.
pub fn selection_after(old: &str, new: &str, start: usize, end: usize) -> (usize, usize) {
    let mut prefix = 0;
    let mut bytes = 0;
    for (a, b) in old.chars().zip(new.chars()).take_while(|(a, b)| a == b) {
        prefix += a.len_utf16();
        bytes += b.len_utf8();
    }
    let tail = old[bytes..]
        .chars()
        .rev()
        .zip(new[bytes..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf16())
        .sum::<usize>();
    let old_len = old.encode_utf16().count();
    let new_len = new.encode_utf16().count();
    let offset = |pos: usize| {
        if pos >= old_len - tail {
            new_len - old_len.saturating_sub(pos)
        } else if pos <= prefix {
            pos
        } else {
            new_len - tail
        }
    };
    (offset(start), offset(end))
}

#[cfg(test)]
mod tests {
    use super::selection_after;
    #[test]
    fn anchored_selection() {
        assert_eq!(selection_after("A🙂x가B", "A🙂가B", 4, 5), (3, 4));
        assert_eq!(selection_after("가나", "🙂", 1, 2), (2, 2));
        assert_eq!(selection_after("abc", "", 1, 3), (0, 0));
        assert_eq!(selection_after("", "abc", 0, 0), (3, 3));
    }
}
