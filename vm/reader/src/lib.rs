//! Compile the actual CLI starter on both sides of the VM boundary.
//! Import the RNKit controls directly so the guest has no DOM or JS dependencies.
extern crate self as rust_native;
pub use rnkit_renderer::commands::{Command, encode};
pub use rnkit_runtime::Connections;
pub use rnkit_view::Screen;
pub mod __private {
    pub use rnkit_navigation::screen;
}
pub mod prelude {
    pub use rnkit_components::{button, text};
    pub use rnkit_macros::screen;
    pub use rnkit_reactive::state;
    pub use rnkit_view::{PaddingExt, SizeExt, View, col, row};
}
#[rustfmt::skip]
#[path="../../../tools/rnkit-build/templates/src/model.rs"]
mod model;
#[rustfmt::skip]
#[path="../../../tools/rnkit-build/templates/src/screens/reader.rs"]
mod screen;

#[derive(Default)]
pub struct Reader {
    ui: Connections,
    key: u64,
}
impl Reader {
    pub fn reconnect(&mut self) -> Option<Vec<Command>> {
        let (key, snapshot) = self.ui.reconnect(self.key)?;
        self.key = key;
        Some(snapshot)
    }

    pub fn dispatch(&mut self, id: u64) -> Vec<Command> {
        if id == 0 {
            self.ui.close(self.key);
            let (key, ops) = self.ui.open(screen::reader());
            self.key = key;
            ops
        } else {
            self.ui.press(self.key, id).unwrap_or_default()
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod guest {
    use super::*;
    use std::cell::RefCell;
    thread_local! {
        static READER: RefCell<Reader> = RefCell::default();
        static BATCH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    /// Single synchronous result. The host reads (len << 32 | offset) before the next call.
    #[unsafe(no_mangle)]
    pub extern "C" fn run_event(id: u64) -> u64 {
        let bytes = READER.with_borrow_mut(|r| encode(&r.dispatch(id)));
        publish(bytes)
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn reconnect() -> u64 {
        let snapshot = READER
            .with_borrow_mut(Reader::reconnect)
            .expect("reader not mounted");
        publish(encode(&snapshot))
    }

    fn publish(bytes: Vec<u8>) -> u64 {
        let descriptor = u64::from(bytes.as_ptr() as u32) | (bytes.len() as u64) << 32;
        BATCH.replace(bytes);
        descriptor
    }
}

// A second boundary for the same screen: the guest owns the page and the
// enabled predicates. The native runtime retains controls and text formatting.
// This is one explicitly wired experiment, not an automatic screen transform.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn update(delta: i32) -> u64 {
    use std::cell::Cell;
    thread_local! { static PAGE:Cell<u32>=const{Cell::new(1)}; }
    let page = if delta == 0 {
        1
    } else {
        model::move_page(PAGE.get(), delta)
    };
    PAGE.set(page);
    (page as u64)
        | ((model::PAGE_COUNT as u64) << 32)
        | (u64::from(page > 1) << 62)
        | (u64::from(page < model::PAGE_COUNT) << 63)
}

pub struct Hosted {
    ui: Connections,
    key: u64,
}

impl Hosted {
    pub fn mount(update: impl FnMut(i32) -> u64 + 'static) -> (Self, Vec<Command>) {
        let ui = Connections::default();
        let (key, ops) = ui.open(Self::view(update));
        (Self { ui, key }, ops)
    }

    /// Mount the same hosted controls on a platform renderer or command transport.
    pub fn view(update: impl FnMut(i32) -> u64 + 'static) -> impl prelude::View {
        use prelude::*;
        use std::{cell::RefCell, rc::Rc};
        let update = Rc::new(RefCell::new(update));
        rnkit_navigation::screen::<(), _>("reader", move |_| {
            let page = state(|| (update.borrow_mut())(0));
            let prev = update.clone();
            let next = update.clone();
            col!{
                text(move || format!("{} / {}",page.get() as u32, (page.get() >> 32) & 0x3fff_ffff)),
                row!{
                    button("Previous page").min_height(48).enabled(move ||page.get()&(1<<62)!=0)
                        .on_press(move ||page.set((prev.borrow_mut())(-1))),
                    button("Next page").min_height(48).enabled(move ||page.get()&(1<<63)!=0)
                        .on_press(move ||page.set((next.borrow_mut())(1))),
                }.gap(12),
            }.gap(12).padding(12)
        })
    }
    pub fn press(&self, id: u64) -> Vec<u8> {
        encode(&self.ui.press(self.key, id).unwrap_or_default())
    }
}
