//! A button with any view inside. The platform's own button still handles the
//! press, the keyboard and screen readers.
use super::{
    Alignment, Attributes, ButtonRules, IntoColor, IntoText, Layer, NativeHook, Node, Prop, View,
};
use rnkit_reactive::state;
use rnkit_style::{Color, LinearGradient, Paint};
use std::rc::Rc;

/// Transient interaction state. An activation is delivered separately through on_press.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct PressState {
    pub pressed: bool,
    pub hovered: bool,
    pub focused: bool,
}

#[doc(hidden)]
pub struct PressContent {
    pub child: Node,
    pub change: Option<Box<dyn Fn(PressState)>>,
}

/// What a button shows: its title, or a view.
#[doc(hidden)]
pub enum Face {
    Title(Prop<String>),
    View(Box<Node>),
}
/// `button` takes text, a closure that returns text, or any view. `Kind` only
/// keeps the two apart and is never written out.
pub trait IntoFace<Kind> {
    #[doc(hidden)]
    fn into_face(self) -> Face;
}
#[doc(hidden)]
pub struct TitleKind;
#[doc(hidden)]
pub struct ViewKind;
impl<T: IntoText> IntoFace<TitleKind> for T {
    fn into_face(self) -> Face {
        Face::Title(self.into_text())
    }
}
impl<V: View> IntoFace<ViewKind> for V {
    fn into_face(self) -> Face {
        Face::View(Box::new(self.into_node()))
    }
}

/// Everything that a button with a view inside was declared with.
#[doc(hidden)]
pub struct PressParts {
    pub label: Option<Prop<String>>,
    pub content: Node,
    pub attributes: Attributes,
    pub enabled: Prop<bool>,
    pub press: Option<Box<dyn Fn()>>,
    pub change: Option<Box<dyn Fn(PressState)>>,
}

type Shared<T> = Rc<dyn Fn() -> T>;
fn share<T: Clone + 'static>(prop: Prop<T>) -> Shared<T> {
    match prop {
        Prop::Fixed(value) => Rc::new(move || value.clone()),
        Prop::Dynamic(read) => read.into(),
    }
}

/// Gives the color of the button to every text and icon without its own.
fn inherit(node: &mut Node, ink: &Shared<Color>) {
    let color = |attributes: &mut Attributes| {
        if attributes.foreground.is_none() {
            let ink = ink.clone();
            attributes.foreground = Some(Prop::Dynamic(Box::new(move || ink())));
        }
    };
    match node {
        Node::Text { attributes, .. }
        | Node::Native {
            attributes,
            tinted: true,
            ..
        } => color(attributes),
        Node::Stack { children, .. } => {
            for child in children {
                inherit(child, ink);
            }
        }
        Node::Overlay { children, .. } => {
            for child in children {
                inherit(&mut child.node, ink);
            }
        }
        Node::Scope { build, .. } => {
            let ink = ink.clone();
            let inner = std::mem::replace(build, Box::new(|_| unreachable!()));
            *build = Box::new(move |dismiss| {
                let mut node = inner(dismiss);
                inherit(&mut node, &ink);
                node
            });
        }
        _ => {}
    }
}

/// The texts inside, in order. They name the button for screen readers.
fn words(node: &mut Node, all: &mut Vec<Shared<String>>) {
    match node {
        Node::Text { value, .. } => {
            let shared = share(std::mem::replace(value, Prop::Fixed(String::new())));
            let read = shared.clone();
            *value = Prop::Dynamic(Box::new(move || read()));
            all.push(shared);
        }
        Node::Stack { children, .. } => {
            for child in children {
                words(child, all);
            }
        }
        Node::Overlay { children, .. } => {
            for child in children {
                words(&mut child.node, all);
            }
        }
        _ => {}
    }
}
/// A button with fixed texts needs no subscription for its name.
fn name(content: &mut Node) -> Prop<String> {
    fn fixed(node: &Node, all: &mut Vec<String>) -> bool {
        match node {
            Node::Text { value, .. } => match value {
                Prop::Fixed(text) => {
                    all.push(text.clone());
                    true
                }
                Prop::Dynamic(_) => false,
            },
            Node::Stack { children, .. } => children.iter().all(|child| fixed(child, all)),
            Node::Overlay { children, .. } => children.iter().all(|child| fixed(&child.node, all)),
            _ => true,
        }
    }
    let mut texts = Vec::new();
    if fixed(content, &mut texts) {
        return Prop::Fixed(texts.join(" "));
    }
    let mut all = Vec::new();
    words(content, &mut all);
    Prop::Dynamic(Box::new(move || {
        let texts: Vec<_> = all.iter().map(|read| read()).collect();
        texts.join(" ")
    }))
}

impl PressParts {
    pub fn into_node(self) -> Node {
        let Self {
            label,
            mut content,
            mut attributes,
            enabled,
            press,
            mut change,
        } = self;
        let (enabled, is_enabled): (_, Shared<bool>) = match enabled {
            Prop::Fixed(on) => (Prop::Fixed(on), Rc::new(move || on)),
            Prop::Dynamic(read) => {
                let read: Shared<bool> = read.into();
                let same = read.clone();
                (Prop::Dynamic(Box::new(move || read())), same)
            }
        };
        let label = match label {
            Some(label) => label,
            None => name(&mut content),
        };
        let mut ink = attributes.foreground.take().map(share);
        let has_states = attributes
            .native
            .iter()
            .any(|hook| matches!(hook, NativeHook::ButtonRules(_)));
        if has_states {
            // The button itself draws nothing. Read its state here, so that a
            // press can change the text and icons inside as well.
            let input = state(PressState::default);
            let base = ink
                .take()
                .map(|ink| Prop::Dynamic(Box::new(move || ink()) as Box<_>));
            attributes.foreground = base;
            let rules = attributes.take_button_rules().expect("button rules");
            attributes.settle_motion(&is_enabled, input);
            ink = paint(&mut attributes, rules, is_enabled, input);
            let listener = change.take();
            change = Some(Box::new(move |next| {
                input.set(next);
                if let Some(listener) = &listener {
                    listener(next);
                }
            }));
        }
        if let Some(ink) = ink {
            inherit(&mut content, &ink);
        }
        attributes.button_padding();
        let content = match attributes.take_surface() {
            Some(surface) => Node::Overlay {
                children: vec![Layer::from(content)],
                alignment: Alignment::Center,
                attributes: surface,
            },
            None => content,
        };
        Node::Button {
            title: label,
            custom: Some(Box::new(PressContent {
                child: content,
                change,
            })),
            enabled,
            press,
            attributes,
        }
    }
}

/// Turn the states of a button into values that follow `input`.
fn paint(
    attributes: &mut Attributes,
    rules: Box<ButtonRules>,
    enabled: Shared<bool>,
    input: rnkit_reactive::State<PressState>,
) -> Option<Shared<Color>> {
    let found = rules.parts();
    let rules = Rc::new(rules);
    let (same, on) = (rules.clone(), enabled.clone());
    let resolve: Shared<Paint> = Rc::new(move || rules.resolve(enabled(), input.get()));
    if found.radius {
        // A border follows the corners as well, with or without a background.
        attributes.radius = Some(Prop::Dynamic(Box::new(move || {
            same.corners(on(), input.get())
        })));
    }
    if found.background {
        let fill = resolve.clone();
        if found.base_background {
            attributes.background =
                Some((move || fill().background.unwrap_or(Color::WHITE)).into_color());
        } else {
            // Nothing lies behind the content until a state brings a color.
            attributes.optional_fill(move || {
                fill()
                    .background
                    .map(|color| LinearGradient::new(color, color))
            });
        }
    }
    found.foreground.then(|| {
        let dark = crate::environment::environment();
        let read: Shared<Color> = Rc::new(move || {
            resolve().foreground.unwrap_or_else(|| {
                if dark.dark() {
                    Color::WHITE
                } else {
                    Color::rgb(0, 0, 0)
                }
            })
        });
        read
    })
}

impl Attributes {
    /// Replace conditional motion by a value that reads the state directly.
    fn settle_motion(&mut self, enabled: &Shared<bool>, input: rnkit_reactive::State<PressState>) {
        if self.has_motion() {
            let enabled = enabled.clone();
            self.motion().settle(move || (enabled(), input.get()));
        }
    }
}
