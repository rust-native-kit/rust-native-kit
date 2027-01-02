//! Built-in controls constructed with the same View contract as app components.
use rnkit_view::{
    Action, Alignment, Attributes, DecorationExt, Face, IntoEnabled, IntoFace, IntoLength,
    IntoText, Layer, Node, PaddingExt, PressParts, PressState, Prop, SizeExt, SurfaceExt, View,
};
use rnkit_view::{Font, FontWeight, Hook, IntoColor, NativeHook, TextAlign, TextStyle};

#[must_use]
pub struct Text {
    value: Prop<String>,
    style: Option<Prop<TextStyle>>,
    font: Option<Font>,
    attributes: Attributes,
}
impl Text {
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn new(content: impl IntoText) -> Self {
        Self {
            value: content.into_text(),
            style: None,
            font: None,
            attributes: Attributes::at_caller(),
        }
    }
    /// The family of a font that the app or one of its packages brings, as
    /// listed under `fonts` in Cargo.toml, or of one that the system has.
    /// Size and weight stay with `font_size` and `font_weight`.
    pub fn font(mut self, family: impl Into<String>) -> Self {
        self.font.get_or_insert_default().family = Some(family.into());
        self
    }
    /// Points from one baseline to the next. Without it the font decides.
    pub fn line_height(mut self, points: u16) -> Self {
        self.font.get_or_insert_default().line_height = points;
        self
    }
    /// Points added between two letters. A negative number moves them closer.
    pub fn letter_spacing(mut self, points: f32) -> Self {
        let hundredths = (points * 100.0).round().clamp(-32_000.0, 32_000.0);
        self.font.get_or_insert_default().letter_spacing = hundredths as i16;
        self
    }
    /// Draw a line under the letters.
    pub fn underline(mut self) -> Self {
        self.font.get_or_insert_default().underline = true;
        self
    }
    /// Draw a line through the letters. A screen reader does not tell of it,
    /// so say in the words around it that they are gone.
    pub fn strikethrough(mut self) -> Self {
        self.font.get_or_insert_default().strikethrough = true;
        self
    }
    /// Mark this text as a document heading without changing its typography.
    /// The level is one through six, with one representing the page title.
    pub fn heading(mut self, level: u8) -> Self {
        self.attributes.heading(level);
        self
    }
    pub fn foreground(mut self, color: impl IntoColor) -> Self {
        self.attributes.foreground = Some(color.into_color());
        self
    }
    /// Space around the words, inside a background or border.
    pub fn padding(mut self, value: impl IntoLength) -> Self {
        self.attributes.pad(value);
        self
    }
}
/// Accept a constant label style or a calculation tracked like the title.
pub trait IntoTextStyle {
    #[doc(hidden)]
    fn into_text_style(self) -> Prop<TextStyle>;
}
impl IntoTextStyle for TextStyle {
    fn into_text_style(self) -> Prop<TextStyle> {
        Prop::Fixed(self)
    }
}
impl IntoTextStyle for rnkit_reactive::State<TextStyle> {
    fn into_text_style(self) -> Prop<TextStyle> {
        Prop::Dynamic(Box::new(move || self.get()))
    }
}
impl IntoTextStyle for rnkit_reactive::Memo<TextStyle> {
    fn into_text_style(self) -> Prop<TextStyle> {
        Prop::Dynamic(Box::new(move || self.get()))
    }
}
impl<F: Fn() -> TextStyle + 'static> IntoTextStyle for F {
    fn into_text_style(self) -> Prop<TextStyle> {
        Prop::Dynamic(Box::new(self))
    }
}

impl Text {
    /// Set the complete label style. Subsequent modifiers override its fields.
    pub fn text_style(mut self, style: impl IntoTextStyle) -> Self {
        self.style = Some(style.into_text_style());
        self
    }
    fn modify(mut self, change: impl Fn(TextStyle) -> TextStyle + 'static) -> Self {
        self.style = Some(match self.style {
            Some(Prop::Dynamic(read)) => Prop::Dynamic(Box::new(move || change(read()))),
            Some(Prop::Fixed(base)) => Prop::Fixed(change(base)),
            None => Prop::Fixed(change(TextStyle::default())),
        });
        self
    }
    pub fn font_size(mut self, size: impl rnkit_view::IntoLength) -> Self {
        match size.into_length() {
            Prop::Fixed(n) => self.modify(move |s| s.font_size(n)),
            Prop::Dynamic(read) => {
                let base = self.style.take();
                self.style = Some(Prop::Dynamic(Box::new(move || {
                    let style = match &base {
                        Some(Prop::Dynamic(get)) => get(),
                        Some(Prop::Fixed(s)) => *s,
                        None => TextStyle::default(),
                    };
                    style.font_size(read())
                })));
                self
            }
        }
    }
    pub fn font_weight(self, weight: FontWeight) -> Self {
        self.modify(move |s| s.font_weight(weight))
    }
    pub fn bold(self) -> Self {
        self.modify(TextStyle::bold)
    }
    pub fn lines(self, limit: u16) -> Self {
        self.modify(move |s| s.lines(limit))
    }
    pub fn ellipsis(self) -> Self {
        self.modify(TextStyle::ellipsis)
    }
    /// Place the text inside a taller label. This does not move the label.
    pub fn vertical_align(self, alignment: rnkit_view::Position) -> Self {
        self.modify(move |s| s.vertical_align(alignment))
    }
    pub fn text_align(self, alignment: TextAlign) -> Self {
        self.modify(move |s| s.text_align(alignment))
    }
}
impl SizeExt for Text {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl SurfaceExt for Text {}
impl DecorationExt for Text {}
impl PaddingExt for Text {}
impl View for Text {
    fn into_node(mut self) -> Node {
        let frame = self.attributes.surface();
        let styled = self.style.is_some();
        if let Some(style) = self.style {
            let hook = match style {
                Prop::Fixed(value) => NativeHook::Once(Hook::new(value)),
                Prop::Dynamic(read) => NativeHook::bound(read, |style| Hook::new(*style)),
            };
            // Explicit platform hooks may refine the common style afterwards.
            self.attributes.native.insert(0, hook);
        }
        if let Some(font) = self.font {
            // After the style, which the hosts read the size from.
            self.attributes
                .native
                .insert(usize::from(styled), NativeHook::Once(Hook::new(font)));
        }
        let text = Node::Text {
            value: self.value,
            attributes: self.attributes,
        };
        match frame {
            Some(attributes) => Node::Overlay {
                children: vec![Layer::from(text)],
                alignment: Alignment::Center,
                attributes,
            },
            None => text,
        }
    }
}
#[cfg_attr(debug_assertions, track_caller)]
pub fn text(content: impl IntoText) -> Text {
    Text::new(content)
}

/// The platform's own button. It shows a title, or any view that has no
/// control of its own inside.
#[must_use]
pub struct Button {
    face: Face,
    label: Option<Prop<String>>,
    enabled: Prop<bool>,
    press: Option<Box<dyn Fn()>>,
    change: Option<Box<dyn Fn(PressState)>>,
    attributes: Attributes,
}
impl Button {
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn new<Kind>(face: impl IntoFace<Kind>) -> Self {
        Self {
            face: face.into_face(),
            label: None,
            enabled: Prop::Fixed(true),
            press: None,
            change: None,
            attributes: Attributes::at_caller(),
        }
    }
    /// The name for screen readers and UI tests. Without one it is the title or
    /// the text inside. Give one to a button that shows only an icon.
    pub fn label(mut self, name: impl IntoText) -> Self {
        self.label = Some(name.into_text());
        self
    }
    /// Reports each change of the press, hover and focus.
    pub fn on_interaction(mut self, change: impl Fn(PressState) + 'static) -> Self {
        self.change = Some(Box::new(change));
        self
    }
    pub fn pressed(
        self,
        style: impl FnOnce(rnkit_view::ButtonColors) -> rnkit_view::ButtonColors,
    ) -> Self {
        self.style(|s| s.pressed(style))
    }
    pub fn hovered(
        self,
        style: impl FnOnce(rnkit_view::ButtonColors) -> rnkit_view::ButtonColors,
    ) -> Self {
        self.style(|s| s.hovered(style))
    }
    pub fn disabled(
        self,
        style: impl FnOnce(rnkit_view::ButtonColors) -> rnkit_view::ButtonColors,
    ) -> Self {
        self.style(|s| s.disabled(style))
    }
    pub fn focused(
        self,
        style: impl FnOnce(rnkit_view::ButtonColors) -> rnkit_view::ButtonColors,
    ) -> Self {
        self.style(|s| s.focused(style))
    }
    /// Apply a reusable appearance without changing the button's action.
    pub fn style(
        mut self,
        style: impl FnOnce(rnkit_view::ButtonStyle) -> rnkit_view::ButtonStyle,
    ) -> Self {
        self.attributes = rnkit_view::ButtonStyle::apply(self.attributes, style);
        self
    }
    /// A button that is off looks faint. `disabled` or an `opacity` of your own
    /// takes the place of that.
    pub fn enabled(mut self, enabled: impl IntoEnabled) -> Self {
        self.enabled = enabled.into_enabled();
        self
    }
    pub fn foreground(mut self, color: impl IntoColor) -> Self {
        self.attributes.foreground = Some(color.into_color());
        self
    }
    /// Space around the title. It is a part of the press area. A button with a
    /// background, border, gradient or shadow starts with 16 at the sides and
    /// 10 above and below.
    pub fn padding(mut self, value: impl IntoLength) -> Self {
        self.attributes.pad(value);
        self
    }
    pub fn on_press<A: Action>(mut self, press: impl Fn() -> A + 'static) -> Self {
        self.press = Some(Box::new(move || press().execute()));
        self
    }
}
impl SizeExt for Button {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl SurfaceExt for Button {}
impl DecorationExt for Button {}
impl PaddingExt for Button {}
impl View for Button {
    fn into_node(mut self) -> Node {
        if !matches!(self.enabled, Prop::Fixed(true)) {
            self.attributes.dim_when_disabled();
        }
        let title = match self.face {
            Face::View(content) => {
                return PressParts {
                    label: self.label,
                    content: *content,
                    attributes: self.attributes,
                    enabled: self.enabled,
                    press: self.press,
                    change: self.change,
                }
                .into_node();
            }
            // A title that reports its press shows itself as a view.
            Face::Title(title) if self.change.is_some() => {
                let text = Text {
                    value: title,
                    style: None,
                    font: None,
                    attributes: Attributes::default(),
                };
                return PressParts {
                    label: self.label,
                    content: text.into_node(),
                    attributes: self.attributes,
                    enabled: self.enabled,
                    press: self.press,
                    change: self.change,
                }
                .into_node();
            }
            Face::Title(title) => title,
        };
        let frame = self.attributes.button_frame();
        if let Some(label) = self.label {
            self.attributes.name(label);
        }
        let button = Node::Button {
            custom: None,
            title,
            enabled: self.enabled,
            press: self.press,
            attributes: self.attributes,
        };
        match frame {
            Some(attributes) => Node::Overlay {
                children: vec![Layer::from(button)],
                alignment: Alignment::Center,
                attributes,
            },
            None => button,
        }
    }
}
/// A button. Put text in it, an `icon`, or a `row!` or `col!` of both.
#[cfg_attr(debug_assertions, track_caller)]
pub fn button<Kind>(face: impl IntoFace<Kind>) -> Button {
    Button::new(face)
}
