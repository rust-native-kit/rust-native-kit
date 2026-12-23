//! What both systems keep of the talk between their text view and the page.
use crate::{Ask, Typed};
use rust_native::NativeEvent;
use std::cell::{Cell, RefCell};

pub(super) struct Talk {
    typed: NativeEvent<(u32, Typed)>,
    start: NativeEvent<()>,
    /// What the page knows.
    said: RefCell<Typed>,
    turn: Cell<u32>,
    call: Cell<u32>,
    /// The page writes in the field, which is no news to it.
    writing: Cell<bool>,
    /// A change will be told as soon as the keyboard is done with it.
    pub waits: Cell<bool>,
    /// Someone writes.
    pub wanted: Cell<bool>,
}
/// What the field has to do.
#[derive(Default)]
pub(super) struct Act {
    pub text: Option<String>,
    pub chosen: Option<(usize, usize)>,
    pub show: bool,
    pub hide: bool,
}
impl Talk {
    pub fn new(typed: NativeEvent<(u32, Typed)>, start: NativeEvent<()>) -> Self {
        Self {
            typed,
            start,
            said: RefCell::default(),
            turn: Cell::new(0),
            call: Cell::new(0),
            writing: Cell::new(false),
            waits: Cell::new(false),
            wanted: Cell::new(false),
        }
    }
    /// The key that takes a letter away was pressed in a field with this.
    pub fn back(&self, here: &Typed) {
        if self.wanted.get() && (here.from, here.to, here.composing) == (0, 0, false) {
            self.start.send(());
        }
    }
    /// Whether something new is to be told. It is told once for all that
    /// happens at the same time: a letter can be taken away and another
    /// one put there.
    pub fn news(&self) -> bool {
        !self.writing.get() && self.wanted.get() && !self.waits.replace(true)
    }
    pub fn tell(&self, mut now: Typed) {
        self.waits.set(false);
        if !self.wanted.get() {
            return;
        }
        {
            let said = self.said.borrow();
            // Not every system tells which end of the choice moved.
            if now.from != said.from && now.to == said.from {
                std::mem::swap(&mut now.from, &mut now.to);
            }
            if *said == now {
                return;
            }
        }
        self.said.replace(now.clone());
        self.turn.set(self.turn.get().wrapping_add(1));
        self.typed.send((self.turn.get(), now));
    }
    /// What has to change in a field with this in it.
    pub fn answer(&self, ask: &Ask, here: impl FnOnce() -> Typed) -> Act {
        let Some(now) = &ask.now else {
            self.waits.set(false);
            return Act {
                hide: self.wanted.replace(false),
                ..Act::default()
            };
        };
        let begins = !self.wanted.replace(true);
        let mut act = Act {
            show: self.call.replace(ask.call) != ask.call || begins,
            ..Act::default()
        };
        if !begins && (self.waits.get() || ask.turn != self.turn.get()) {
            return act;
        }
        let here = here();
        if here.text != now.text {
            act.text = Some(now.text.clone());
            act.chosen = Some(now.chosen());
        } else if here.chosen() != now.chosen() && !here.composing {
            act.chosen = Some(now.chosen());
        }
        let composing = here.composing && act.text.is_none();
        self.said.replace(Typed {
            composing,
            ..now.clone()
        });
        act
    }
    pub fn write(&self, work: impl FnOnce()) {
        self.writing.set(true);
        work();
        self.writing.set(false);
    }
}
