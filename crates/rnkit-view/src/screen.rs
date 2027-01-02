//! Words under a clock cannot be read. The outermost container of a screen
//! therefore keeps its content clear of the bars of the system, until the
//! screen takes care of them itself.
use crate::{Attributes, Layer, NativeHook, Node, environment};
use rnkit_core::Hook;
use rnkit_layout::{ContentLayout, Insets};
use rnkit_reactive::{State, state};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[derive(Default)]
struct Edges {
    taken: Cell<bool>,
    kept: RefCell<Vec<State<bool>>>,
}

thread_local! {
    static OPENING: RefCell<Vec<Rc<Edges>>> = const { RefCell::new(Vec::new()) };
}

/// The screen that is being built looks after its edges itself.
pub(crate) fn take_edges() {
    OPENING.with_borrow(|open| {
        if let Some(edges) = open.last() {
            edges.taken.set(true);
        }
    });
}

/// Build one screen and everything that it starts with.
#[doc(hidden)]
pub fn open_screen<T>(build: impl FnOnce() -> T) -> T {
    struct Opened;
    impl Drop for Opened {
        fn drop(&mut self) {
            let edges = OPENING.with_borrow_mut(Vec::pop);
            if let Some(edges) = edges
                && edges.taken.get()
                && !std::thread::panicking()
            {
                for kept in edges.kept.take() {
                    let _ = kept.try_set(false);
                }
            }
        }
    }
    OPENING.with_borrow_mut(|open| open.push(Rc::default()));
    let _opened = Opened;
    build()
}

/// Keep the content of a screen inside the safe area. Backgrounds and layers
/// that fill the screen still reach its edges.
#[doc(hidden)]
pub fn inside_safe_area(node: Node) -> Node {
    if let Node::Stack { attributes, .. }
    | Node::Scroll { attributes, .. }
    | Node::Overlay { attributes, .. } = &node
        && attributes.edge_to_edge
    {
        take_edges();
        return node;
    }
    match node {
        Node::Scope { kind, name, build } => Node::Scope {
            kind,
            name,
            build: Box::new(move |dismiss| inside_safe_area(build(dismiss))),
        },
        Node::Stack {
            axis,
            children,
            mut attributes,
        } => {
            keep(&mut attributes);
            Node::Stack {
                axis,
                children,
                attributes,
            }
        }
        Node::Scroll {
            content,
            spec,
            events,
            request,
            attributes,
        } => Node::Scroll {
            content: Box::new(inside_safe_area(*content)),
            spec,
            events,
            request,
            attributes,
        },
        Node::Overlay {
            mut children,
            alignment,
            mut attributes,
        } => {
            if children.iter().any(reaches_edges) {
                children = children
                    .into_iter()
                    .map(|mut layer| {
                        if reaches_edges(&layer) {
                            layer.node = inside_safe_area(layer.node);
                        }
                        layer
                    })
                    .collect();
            } else {
                keep(&mut attributes);
            }
            Node::Overlay {
                children,
                alignment,
                attributes,
            }
        }
        other => other,
    }
}

fn reaches_edges(layer: &Layer) -> bool {
    match &layer.node {
        // What it is shows only once it is built.
        Node::Scope { .. } => true,
        Node::Level { attributes, .. }
        | Node::Text { attributes, .. }
        | Node::TextField { attributes, .. }
        | Node::Button { attributes, .. }
        | Node::Scroll { attributes, .. }
        | Node::Native { attributes, .. }
        | Node::Stack { attributes, .. }
        | Node::Overlay { attributes, .. } => {
            attributes.layout.fill_width && attributes.layout.fill_height
        }
    }
}

fn keep(attributes: &mut Attributes) {
    let layout = &attributes.layout;
    if attributes.intrinsic || layout.fixed_width || layout.fixed_height {
        return;
    }
    // Pages and the branches of a region are screens of their own.
    for hook in &mut attributes.native {
        match hook {
            NativeHook::Pages(pages) => {
                pages.inset = true;
                return;
            }
            NativeHook::Region(selector) => {
                selector.2 = true;
                return;
            }
            _ => {}
        }
    }
    // Nothing to keep clear of, and nothing to allocate.
    if !rnkit_reactive::ModelScope::provided::<crate::WindowContext>()
        .is_some_and(|window| window.known())
    {
        return;
    }
    let Some(kept) = OPENING.with_borrow(|open| {
        let edges = open.last()?;
        if edges.taken.get() {
            return None;
        }
        let kept = state(|| true);
        edges.kept.borrow_mut().push(kept);
        Some(kept)
    }) else {
        return;
    };
    let window = environment();
    let before = attributes.native.iter().position(|hook| match hook {
        NativeHook::Once(hook) => hook.get::<ContentLayout>().is_some(),
        NativeHook::Bound(read) => rnkit_reactive::untracked(read)
            .get::<ContentLayout>()
            .is_some(),
        _ => false,
    });
    let before = before.map(|index| attributes.native.remove(index));
    let plain = ContentLayout {
        padding: Insets::all(std::mem::take(&mut attributes.layout.padding)),
        gap: attributes.layout.gap,
        ..Default::default()
    };
    attributes.native.insert(
        0,
        NativeHook::bound(
            move || {
                let mut content = match &before {
                    Some(NativeHook::Once(hook)) => *hook.get::<ContentLayout>().unwrap(),
                    Some(NativeHook::Bound(read)) => *read().get::<ContentLayout>().unwrap(),
                    _ => plain,
                };
                if kept.get() {
                    window.clear_of_bars([true; 3], &mut content.padding);
                }
                content
            },
            |content| Hook::new(*content),
        ),
    );
}
