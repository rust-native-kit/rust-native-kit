//! Optional vector surfaces. The native adapters consume one retained drawing
//! and receive a subscription only when the caller asks for input.
mod drawing;
pub use drawing::{Drawing, Element, Op, Path};
use rnkit_core::Hook;
use rnkit_view::{
    Alignment, Attributes, Layer, Native, NativeHook, Node, SizeExt, SurfaceExt, View,
};
use std::rc::Rc;

#[doc(hidden)]
#[derive(Clone, Debug)]
pub struct Surface {
    pub width: u16,
    pub height: u16,
    pub interactive: bool,
    pub alt: String,
}

/// Latest drawing retained by the renderer, including across host reconnections.
#[doc(hidden)]
#[derive(Clone)]
pub struct Scene(pub Rc<Drawing>);

type Draw = Box<dyn Fn(&mut Drawing)>;

#[must_use]
pub struct Canvas {
    attributes: Attributes,
    draw: Option<Draw>,
    alt: String,
}

#[cfg_attr(debug_assertions, track_caller)]
pub fn canvas() -> Canvas {
    Canvas {
        attributes: Attributes::at_caller(),
        draw: None,
        alt: String::new(),
    }
    .dimensions(256, 180)
}

impl Canvas {
    pub fn alt(mut self, label: impl Into<String>) -> Self {
        self.alt = label.into();
        self
    }
    /// The closure only runs again when one of its observed values changes.
    pub fn draw(mut self, draw: impl Fn(&mut Drawing) + 'static) -> Self {
        self.draw = Some(Box::new(draw));
        self
    }
}
impl rnkit_view::GestureExt for Canvas {
    const PROVIDES_POINTERS: bool = true;
}
impl SizeExt for Canvas {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl SurfaceExt for Canvas {}

impl Canvas {
    /// Return the native drawing for a #[native_view] factory. Dimensions
    /// here set its coordinate space. Apply layout to the returned view
    /// at the call site so the VM can position it like the native build.
    pub fn into_native(self) -> Native {
        let (surface, attributes) = self.finish();
        let mut native = Native::new(surface);
        native.attributes().native = attributes.native;
        native
    }

    fn finish(mut self) -> (Hook, Attributes) {
        let layout = &mut self.attributes.layout;
        let width = layout.min_width.max(1);
        let height = layout.min_height.max(1);
        layout.min_width = width;
        layout.min_height = height;
        let surface = Surface {
            width,
            height,
            alt: self.alt,
            interactive: self
                .attributes
                .native
                .iter()
                .any(|h| matches!(h, NativeHook::Pointer(_))),
        };
        if let Some(draw) = self.draw {
            self.attributes.native.insert(
                0,
                NativeHook::bound(
                    move || {
                        let mut list = Drawing::new(width, height);
                        draw(&mut list);
                        list
                    },
                    |scene| Hook::new(Scene(scene)),
                ),
            );
        }
        (Hook::new(surface), self.attributes)
    }
}

impl View for Canvas {
    fn into_node(self) -> Node {
        let (create, mut attributes) = self.finish();
        let around = attributes.translucent();
        let view = Node::Native {
            tinted: false,
            create,
            attributes,
        };
        match around {
            Some(attributes) => Node::Overlay {
                children: vec![Layer::from(view)],
                alignment: Alignment::Center,
                attributes,
            },
            None => view,
        }
    }
}

/// A host-local copy of the last immutable drawing. The adapter only needs to
/// rebuild the tail starting at the first path that has changed. This works
/// for both appending and undoing a stroke. No copies of the point data.
#[doc(hidden)]
#[derive(Default)]
pub struct Cache(Option<Rc<Drawing>>);
impl Cache {
    pub fn replace<'a>(&mut self, scene: &'a Scene) -> (usize, &'a [Element]) {
        let mut paths = 0;
        let mut end = 0;
        let next = scene.0.elements();
        if let Some(old) = self.0.replace(scene.0.clone()) {
            for (i, (a, b)) in old.elements().iter().zip(next).enumerate() {
                if a != b {
                    break;
                }
                if matches!(a.op, Op::Fill | Op::Stroke) {
                    paths += 1;
                    end = i + 1;
                }
            }
        }
        (paths, &next[end..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_style::Color;
    #[test]
    fn replaces_only_complete_paths_after_the_unchanged_prefix() {
        let mut d = Drawing::new(100, 100);
        d.fill_circle(32., 48., 20., Color::WHITE);
        let paper = Scene(Rc::new(d.clone()));
        let mut cache = Cache::default();
        assert_eq!(cache.replace(&paper).0, 0);
        d.line((0., 0.), (1., 1.), Color::WHITE, 2.);
        let pencil = Scene(Rc::new(d.clone()));
        let (keep, tail) = cache.replace(&pencil);
        assert_eq!((keep, tail.len()), (1, 3));
        let mut replacement = (*paper.0).clone();
        replacement.line((0., 0.), (1., 1.), Color::WHITE, 4.);
        let changed = Scene(Rc::new(replacement));
        let (keep, tail) = cache.replace(&changed);
        assert_eq!((keep, tail.len(), tail[0].op), (1, 3, Op::Move));
        assert_eq!(cache.replace(&paper), (1, &[][..]));
        assert_eq!(
            cache.replace(&Scene(Rc::new(Drawing::new(100, 100)))),
            (0, &[][..])
        );
    }
}
