//! Native single-line and multiline editing. The native control owns focus, selection and marked text.
mod choice;
mod level;
pub use choice::{Checkbox, Picker, checkbox, date_picker, radio, select, time_picker};
pub use level::{
    IntoLevel, Progress, Slider, Spinner, Switch, ValueControl, progress, slider, spinner, switch,
};
pub use rnkit_platform::Edit;
use rnkit_reactive::{State, Tracker};
use rnkit_view::IntoColor;
use rnkit_view::{
    Alignment, Attributes, DecorationExt, Hook, IntoLength, Layer, NativeHook, Node, PaddingExt,
    SizeExt, SurfaceExt, View,
};
use rnkit_view::{CommandHandle, CommandReceiver, FieldCommand, command_handle};
use std::{
    cell::{Cell, OnceCell},
    ops::Range,
    rc::Rc,
};

/// A weak, UI-thread handle to a single native input. Removed or hidden
/// controls cannot take focus away from the active screen.
#[derive(Clone, Copy)]
pub struct TextFieldHandle(CommandHandle<FieldCommand>);
impl TextFieldHandle {
    /// Request native focus. Keyboard visibility follows platform policy.
    pub fn focus(self) {
        self.0.send(FieldCommand::Focus);
    }
    /// Release focus only if this field still owns it.
    pub fn blur(self) {
        self.0.send(FieldCommand::Blur);
    }
    /// Focus and select the committed value. Never replace an active composition.
    pub fn select_all(self) {
        self.0.send(FieldCommand::SelectAll);
    }
    /// Read which part of the value is chosen, in bytes. An empty range is the
    /// caret. It is `None` while nobody has been in the field. A word that the
    /// keyboard still puts together is finished first, so the value has it.
    ///
    /// ```ignore
    /// let field = input.handle();
    /// button("Name").on_press(move || field.selection(move |at| {
    ///     let at = at.unwrap_or(draft.with(|text| text.len()..text.len()));
    ///     draft.update(|text| text.replace_range(at.clone(), "{name}"));
    ///     field.select(at.start + 6..at.start + 6);
    /// }))
    /// ```
    pub fn selection(self, read: impl FnOnce(Option<Range<usize>>) + 'static) {
        self.0.pass(Hook::new(Ask(Cell::new(Some(Box::new(read))))));
    }
    /// Choose a part of the value, in bytes. An empty range places the caret.
    /// The focus stays where it is, and a running composition too.
    pub fn select(self, range: Range<usize>) {
        self.0.pass(Hook::new(Choose(range)));
    }
    pub fn is_attached(self) -> bool {
        self.0.is_attached()
    }
    pub fn motion(self) -> rnkit_view::MotionTarget {
        self.0.motion()
    }
}

type Read = Box<dyn FnOnce(Option<Range<usize>>)>;
struct Ask(Cell<Option<Read>>);
struct Choose(Range<usize>);

/// Where a place in UTF-16 is in bytes.
fn bytes(text: &str, units: usize) -> usize {
    let mut passed = 0;
    for (at, c) in text.char_indices() {
        if passed >= units {
            return at;
        }
        passed += c.len_utf16();
    }
    text.len()
}
fn units(text: &str, bytes: usize) -> u32 {
    let text = &text[..text.floor_char_boundary(bytes)];
    u32::try_from(text.encode_utf16().count()).unwrap_or(u32::MAX)
}

#[derive(Default)]
#[must_use]
pub struct TextField {
    multiline: bool,
    secret: bool,
    style: Option<rnkit_view::TextStyle>,
    family: Option<String>,
    handle: OnceCell<(TextFieldHandle, CommandReceiver)>,
    placeholder: Rc<str>,
    value: Option<State<String>>,
    change: Option<Box<dyn Fn(String)>>,
    submit: Option<rnkit_view::SubmitHandler>,
    attributes: Attributes,
}

/// One line of the default 17-unit text, with room for tall scripts.
const LINE: u16 = 22;

/// A native single-line editor. Without a value it retains its own text.
/// It shows text and nothing else on every platform. Add a background,
/// border, radius or padding to give it a shape.
#[cfg_attr(debug_assertions, track_caller)]
pub fn text_field() -> TextField {
    TextField {
        attributes: Attributes::at_caller(),
        ..Default::default()
    }
    .min_width(160)
    .min_height(LINE)
}

/// Native, scrollable multiline editing. The viewport is 240 by 112
/// logical units by default. Use dimensions to set another size.
#[cfg_attr(debug_assertions, track_caller)]
pub fn text_area() -> TextField {
    TextField {
        multiline: true,
        attributes: Attributes::at_caller(),
        ..Default::default()
    }
    .dimensions(240, 112)
}

impl TextField {
    /// Use a bundled or system font for the editor and its native placeholder.
    pub fn font(mut self, family: impl Into<String>) -> Self {
        self.family = Some(family.into());
        self
    }
    /// Logical font size before the user's text scale.
    pub fn font_size(mut self, size: u16) -> Self {
        self.style.get_or_insert_default().size = size.max(1);
        self
    }
    pub fn font_weight(mut self, weight: rnkit_view::FontWeight) -> Self {
        self.style.get_or_insert_default().weight = weight;
        self
    }

    /// Obtain a handle before moving the declaration into a view hierarchy.
    /// Multiple calls address the same mounted control.
    pub fn handle(&self) -> TextFieldHandle {
        self.handle
            .get_or_init(|| {
                let (handle, receiver) = command_handle();
                (TextFieldHandle(handle), receiver)
            })
            .0
    }
    pub fn placeholder(mut self, hint: impl Into<Rc<str>>) -> Self {
        self.placeholder = hint.into();
        self
    }
    /// Bind both ways unless an explicit change handler takes over writing.
    pub fn value(mut self, value: State<String>) -> Self {
        self.value = Some(value);
        self
    }
    /// Called for a committed user change. With a binding, leaving the state
    /// unchanged rejects the edit. An unbound field simply reports the edit.
    pub fn on_change(mut self, change: impl Fn(String) + 'static) -> Self {
        self.change = Some(Box::new(change));
        self
    }
    /// Show dots instead of the letters, as for a password. The keyboard does
    /// not learn what is typed. A text_area ignores this setting.
    #[doc(alias = "password")]
    #[doc(alias = "secure")]
    pub fn secret(mut self) -> Self {
        self.secret = !self.multiline;
        self
    }
    /// Handle Return or the keyboard action in a single-line field.
    /// The callback sees the last committed text, including edits accepted
    /// by an on_change filter. Marked input cannot submit. A text_area
    /// keeps its native newline behavior and ignores this setting.
    pub fn on_submit(mut self, submit: impl Fn(&str) + 'static) -> Self {
        if !self.multiline {
            self.submit = Some(Box::new(submit));
        }
        self
    }
    /// Space between the box and the text.
    pub fn padding(mut self, value: impl IntoLength) -> Self {
        self.attributes.pad(value);
        self
    }
    pub fn foreground(mut self, color: impl IntoColor) -> Self {
        self.attributes.foreground = Some(color.into_color());
        self
    }
}
impl SizeExt for TextField {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl SurfaceExt for TextField {}
impl DecorationExt for TextField {}
impl PaddingExt for TextField {}
impl View for TextField {
    fn into_node(mut self) -> Node {
        if let Some((_, receiver)) = self.handle.into_inner() {
            receiver.attach(&mut self.attributes);
        }
        if self.submit.is_some() {
            self.attributes
                .native
                .push(NativeHook::Once(Hook::new(FieldCommand::EnableSubmit)));
        }
        let frame = self.attributes.surface();
        // The editor, not its padding surface, owns the typeface. Install
        // size and weight first so hosts can select a bundled face by weight.
        if let Some(style) = self.style {
            self.attributes
                .native
                .insert(0, NativeHook::Once(Hook::new(style)));
        }
        if self.family.is_some() {
            let font = rnkit_view::Font {
                family: self.family,
                ..Default::default()
            };
            self.attributes.native.insert(
                usize::from(self.style.is_some()),
                NativeHook::Once(Hook::new(font)),
            );
        }
        let editor = Node::TextField {
            multiline: self.multiline,
            secret: self.secret,
            placeholder: self.placeholder,
            value: self.value,
            change: self.change,
            submit: self.submit,
            attributes: self.attributes,
        };
        match frame {
            Some(attributes) => Node::Overlay {
                children: vec![Layer::from(editor)],
                alignment: Alignment::Center,
                attributes,
            },
            None => editor,
        }
    }
}

/// Per-mounted-field synchronization. A composition keeps the pre-edit
/// buffer intact until the platform reports a final value.
#[doc(hidden)]
pub struct Editor {
    state: Option<State<String>>,
    change: Option<Box<dyn Fn(String)>>,
    submit: Option<rnkit_view::SubmitHandler>,
    displayed: String,
    composing: bool,
    asked: Vec<Read>,
}

impl Editor {
    pub fn new(state: Option<State<String>>, change: Option<Box<dyn Fn(String)>>) -> Self {
        Self {
            state,
            change,
            submit: None,
            displayed: String::new(),
            composing: false,
            asked: Vec::new(),
        }
    }

    pub fn with_submit(mut self, submit: Option<rnkit_view::SubmitHandler>) -> Self {
        self.submit = submit;
        self
    }

    pub fn submit(&self) -> bool {
        let Some(submit) = &self.submit else {
            return false;
        };
        if self.composing {
            return false;
        }
        submit(&self.displayed);
        true
    }

    /// Skipping evaluation preserves the subscription while marked text is live.
    pub fn refresh(&mut self, tracker: &mut Tracker) -> Option<&str> {
        if self.composing {
            return None;
        }
        let state = self.state?;
        let changed = tracker.evaluate(|| {
            state.with(|value| {
                if self.displayed == *value {
                    return false;
                }
                self.displayed.clone_from(value);
                true
            })
        });
        changed.then_some(&self.displayed)
    }

    /// What the control has to do for a request, if anything.
    pub fn command(&mut self, request: Hook) -> Option<Hook> {
        if let Some(Ask(read)) = request.get::<Ask>() {
            self.asked.extend(read.take());
            return Some(Hook::new(FieldCommand::Tell));
        }
        // A programmatic selection must not replace marked IME text.
        if let Some(Choose(range)) = request.get::<Choose>() {
            let place = |at| units(&self.displayed, at);
            let to = place(range.end.max(range.start));
            return (!self.composing)
                .then(|| Hook::new(FieldCommand::Select(place(range.start), to)));
        }
        let all = request.get::<FieldCommand>() == Some(&FieldCommand::SelectAll);
        (!(all && self.composing)).then_some(request)
    }

    pub fn is_composing(&self) -> bool {
        self.composing
    }
    pub fn cancel_composition(&mut self) -> bool {
        std::mem::take(&mut self.composing)
    }

    /// Return true when the model must be checked even if it did not change.
    pub fn receive(&mut self, edit: Edit, remember: impl FnOnce(&str)) -> bool {
        let next = match edit {
            Edit::Commit(next) => next,
            Edit::Composing => {
                self.composing = true;
                return false;
            }
            Edit::Selected(at) => {
                let place = |at| bytes(&self.displayed, at as usize);
                let at = at.map(|(from, to)| place(from)..place(to.max(from)));
                for read in std::mem::take(&mut self.asked) {
                    read(at.clone());
                }
                return false;
            }
        };
        let was_composing = self.cancel_composition();
        if self.displayed == next {
            // A cancelled composition can still have a deferred model update.
            return was_composing && self.state.is_some();
        }
        remember(&next);
        self.displayed.clone_from(&next);
        if let Some(change) = &self.change {
            change(next);
        } else if let Some(state) = self.state {
            state.set(next);
        }
        self.state.is_some()
    }
}
