#![doc = include_str!("../README.md")]
use rust_native::{device::Platform, prelude::*};
use serde::{Deserialize, Serialize};
use std::rc::Rc;

#[cfg(all(not(rnkit_vm_guest), any(target_os = "ios", target_os = "android")))]
mod talk;
#[cfg(all(not(rnkit_vm_guest), target_os = "android"))]
#[path = "android.rs"]
mod target;
#[cfg(all(not(rnkit_vm_guest), target_os = "ios"))]
#[path = "ios.rs"]
mod target;
#[cfg(any(rnkit_vm_guest, not(any(target_os = "ios", target_os = "android"))))]
#[path = "none.rs"]
mod target;

/// The text around the caret and what is selected in it. Places are counted in
/// UTF-16 units, as the keyboards of both systems do.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Typed {
    pub text: String,
    /// What is between these is selected. The caret is at `to`, which can come
    /// first.
    pub from: usize,
    pub to: usize,
    /// The keyboard still puts a letter or a word together there. A page that
    /// answers can leave it false.
    pub composing: bool,
}
impl Typed {
    /// A text with nothing selected.
    pub fn at(text: impl Into<String>, caret: usize) -> Self {
        Self {
            text: text.into(),
            from: caret,
            to: caret,
            composing: false,
        }
    }
    #[cfg(all(not(rnkit_vm_guest), any(target_os = "ios", target_os = "android")))]
    fn chosen(&self) -> (usize, usize) {
        (self.from.min(self.to), self.from.max(self.to))
    }
}

/// What was replaced to get from one text to another: from where to where in
/// the old one, and by what. Several places can be meant when letters repeat;
/// `caret`, where the caret stands in the new text, tells which.
pub fn change(old: &str, new: &str, caret: Option<usize>) -> (usize, usize, String) {
    let old: Vec<u16> = old.encode_utf16().collect();
    let new: Vec<u16> = new.encode_utf16().collect();
    let tail = caret.map(|at| &new[at.min(new.len())..]);
    let mut end = match tail.filter(|tail| old.ends_with(tail)) {
        Some(tail) => tail.len(),
        None => {
            let same = old.iter().rev().zip(new.iter().rev());
            same.take_while(|(a, b)| a == b).count()
        }
    };
    let most = old.len().min(new.len()) - end.min(old.len().min(new.len()));
    let same = old.iter().zip(&new).take(most);
    let mut start = same.take_while(|(a, b)| a == b).count();
    // Neither half of a pair stands alone.
    let low = |v: Option<&u16>| v.is_some_and(|v| (0xDC00..0xE000).contains(v));
    if low(old.get(start)) || low(new.get(start)) {
        start = start.saturating_sub(1);
    }
    if end > 0 && (low(old.get(old.len() - end)) || low(new.get(new.len() - end))) {
        end -= 1;
    }
    let put = String::from_utf16_lossy(&new[start..new.len() - end]);
    (start, old.len() - end, put)
}

/// The keyboard of a page, before it is placed.
#[must_use]
pub struct Typing {
    name: String,
    value: Box<dyn Fn() -> Option<Typed>>,
    call: Box<dyn Fn() -> u32>,
    typed: Box<dyn Fn(Typed)>,
    start: Box<dyn Fn()>,
    height: Box<dyn Fn(f32)>,
}

/// Type into a text that the app draws. `value` is that text and what is
/// selected in it, or `None` while nobody writes, which hides the keyboard. A
/// paragraph is enough of a long text. `name` is for screen readers.
pub fn typing(name: impl Into<String>, value: impl Fn() -> Option<Typed> + 'static) -> Typing {
    Typing {
        name: name.into(),
        value: Box::new(value),
        call: Box::new(|| 0),
        typed: Box::new(|_| ()),
        start: Box::new(|| ()),
        height: Box::new(|_| ()),
    }
}
impl Typing {
    /// Hear of every change by the keyboard, also of a word that is not
    /// complete. The text that `value` gives after it wins.
    pub fn on_type(mut self, typed: impl Fn(Typed) + 'static) -> Self {
        self.typed = Box::new(typed);
        self
    }
    /// Hear of the delete key where nothing stands before the caret. It changes
    /// no text, but may join two paragraphs.
    pub fn on_delete_at_start(mut self, start: impl Fn() + 'static) -> Self {
        self.start = Box::new(start);
        self
    }
    /// Hear how much of the window the keyboard covers.
    pub fn on_keyboard(mut self, height: impl Fn(f32) + 'static) -> Self {
        self.height = Box::new(height);
        self
    }
    /// Bring the keyboard back whenever this number changes, as after a tap on
    /// text that somebody is already writing in.
    pub fn recall(mut self, call: impl Fn() -> u32 + 'static) -> Self {
        self.call = Box::new(call);
        self
    }
    /// The view. Put it where the caret is seen, as small as you like: what the
    /// system shows beside a word goes there. On a system other than iOS and
    /// Android it is a text area.
    pub fn view(self) -> TypingView {
        let Self {
            name,
            value,
            call,
            typed,
            start,
            height,
        } = self;
        if !matches!(device::platform(), Platform::Ios | Platform::Android) {
            return TypingView(Shown::Area(area(name, value, typed)));
        }
        let turn = transient_state(|| 0);
        let ask = move || Ask {
            now: value(),
            turn: turn.get(),
            call: call(),
        };
        let typed = move |(n, new): (u32, Typed)| {
            typed(new);
            turn.set(n);
        };
        TypingView(Shown::Native(typing_field(
            NativeProp::ephemeral(ask),
            NativeEvent::new(typed),
            NativeEvent::new(move |()| start()),
            NativeEvent::new(height),
        )))
    }
}

fn area(
    name: String,
    value: Box<dyn Fn() -> Option<Typed>>,
    typed: Box<dyn Fn(Typed)>,
) -> TextField {
    let words = transient_state(String::new);
    let typed = Rc::new(typed);
    effect(move || {
        words.set_if_changed(value().unwrap_or_default().text);
    });
    text_area()
        .value(words)
        .accessibility_label(name)
        .on_change(move |new: String| {
            let old = untracked(|| words.get());
            let (from, _, put) = change(&old, &new, None);
            words.set_if_changed(new.clone());
            typed(Typed::at(new, from + put.encode_utf16().count()));
        })
}

/// Where the keyboard types.
#[must_use]
pub struct TypingView(Shown);
enum Shown {
    Native(Native),
    Area(TextField),
}
impl View for TypingView {
    fn into_node(self) -> rust_native::Node {
        match self.0 {
            Shown::Native(view) => view.into_node(),
            Shown::Area(view) => view.into_node(),
        }
    }
}
impl SizeExt for TypingView {
    fn attributes(&mut self) -> &mut rust_native::Attributes {
        match &mut self.0 {
            Shown::Native(view) => view.attributes(),
            Shown::Area(view) => view.attributes(),
        }
    }
}

/// `turn` counts what was heard. An answer to something older is no answer.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Ask {
    now: Option<Typed>,
    turn: u32,
    call: u32,
}

#[native_view(version = 1)]
fn typing_field(
    ask: NativeProp<Ask>,
    typed: NativeEvent<(u32, Typed)>,
    start: NativeEvent<()>,
    keyboard: NativeEvent<f32>,
) -> Native {
    target::view(ask, typed, start, keyboard)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_caret_tells_which_of_equal_letters_is_new() {
        let one = |old: &str, new: &str, caret| change(old, new, Some(caret));
        assert_eq!(one("", "ㄱ", 1), (0, 0, "ㄱ".into()));
        assert_eq!(one("가", "각", 1), (0, 1, "각".into()));
        assert_eq!(one("aaa", "aaaa", 2), (1, 1, "a".into()));
        assert_eq!(one("aaa", "aa", 1), (1, 2, "".into()));
        assert_eq!(one("one two", "one", 3), (3, 7, "".into()));
        assert_eq!(one("one two", "1 two", 1), (0, 3, "1".into()));
        assert_eq!(one("same", "same", 2), (2, 2, "".into()));
        // Not everyone knows the caret.
        assert_eq!(change("ab c", "ab d c", None), (2, 2, " d".into()));
        assert_eq!(change("처음", "마지막", None), (0, 2, "마지막".into()));
        // Two signs that begin with the same half.
        assert_eq!(one("😀", "😁", 2), (0, 2, "😁".into()));
        assert_eq!(one("a😀b", "ab", 1), (1, 3, "".into()));
    }
}
