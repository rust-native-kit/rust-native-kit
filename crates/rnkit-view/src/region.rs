//! Conditional subtrees. Selection and construction run in separate scopes:
//! state read by a child never becomes an accidental dependency of its key.
use crate::{Attributes, NativeHook, Node, SizeExt, SurfaceExt, View};
use rnkit_layout::Axis;
use std::rc::Rc;

type Child = Rc<dyn Fn() -> Node>;

#[doc(hidden)]
pub enum Selection {
    Keep,
    Empty,
    Replace(Box<dyn FnOnce() -> Node>),
}

#[doc(hidden)]
pub struct Selector(Box<dyn FnMut() -> Selection>);
impl Selector {
    pub fn select(&mut self) -> Selection {
        self.0()
    }
}

/// A stable native container. Its child is built on first selection and when
/// its key changes. Put state outside this region if it must survive a change.
#[must_use]
pub struct Region {
    attributes: Attributes,
    selector: Selector,
}

/// Rebuild only this region when the selected key changes. The key can be
/// an enum, a record id or a window size class.
#[cfg_attr(debug_assertions, track_caller)]
pub fn keyed<K: PartialEq + Clone + 'static, V: View>(
    key: impl Fn() -> K + 'static,
    build: impl Fn(K) -> V + 'static,
) -> Region {
    let mut previous = None;
    let build = Rc::new(build);
    Region {
        attributes: Attributes::at_caller(),
        selector: Selector(Box::new(move || {
            let next = key();
            if previous.as_ref() == Some(&next) {
                return Selection::Keep;
            }
            previous = Some(next.clone());
            let build = build.clone();
            Selection::Replace(Box::new(move || build(next).into_node()))
        })),
    }
}

/// A conditional region has no child until its condition is true or an
/// alternate builder is provided. The surrounding stack keeps its gap.
#[must_use]
pub struct Conditional {
    attributes: Attributes,
    condition: Box<dyn Fn() -> bool>,
    yes: Child,
    no: Option<Child>,
}

#[cfg_attr(debug_assertions, track_caller)]
pub fn when<V: View>(
    condition: impl Fn() -> bool + 'static,
    build: impl Fn() -> V + 'static,
) -> Conditional {
    Conditional {
        attributes: Attributes::at_caller(),
        condition: Box::new(condition),
        yes: Rc::new(move || build().into_node()),
        no: None,
    }
}

impl Conditional {
    pub fn otherwise<V: View>(mut self, build: impl Fn() -> V + 'static) -> Self {
        self.no = Some(Rc::new(move || build().into_node()));
        self
    }
}

impl View for Conditional {
    fn into_node(self) -> Node {
        let Self {
            attributes,
            condition,
            yes,
            no,
        } = self;
        let mut previous = None;
        Region {
            attributes,
            selector: Selector(Box::new(move || {
                let next = condition();
                if previous.replace(next) == Some(next) {
                    return Selection::Keep;
                }
                let Some(build) = (if next { Some(yes.clone()) } else { no.clone() }) else {
                    return Selection::Empty;
                };
                Selection::Replace(Box::new(move || build()))
            })),
        }
        .into_node()
    }
}

impl View for Region {
    fn into_node(self) -> Node {
        let mut attributes = self.attributes;
        attributes.native.push(NativeHook::Region(self.selector));
        Node::Stack {
            axis: Axis::Vertical,
            attributes,
            children: Vec::new(),
        }
    }
}
impl SizeExt for Region {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl SurfaceExt for Region {}
impl SizeExt for Conditional {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl SurfaceExt for Conditional {}
