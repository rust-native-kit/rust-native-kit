//! Weighted main-axis layout. Only the direct child and parent carry metadata.
//! No lengths, window dimensions or intrinsic metrics enter the Rust runtime.
use super::{Node, Stack, View, stack, view};
use rnkit_layout::Axis;

/// Placement in a row or column, including a component's first native view.
#[must_use]
pub struct StackItem {
    node: Node,
    weight: u16,
}

impl<V: View> From<V> for StackItem {
    fn from(view: V) -> Self {
        Self {
            node: view.into_node(),
            weight: 0,
        }
    }
}

impl StackItem {
    pub fn grow(mut self, weight: u16) -> Self {
        self.weight = weight;
        self
    }
}

/// An empty share of a row or column. Multiple spacers share space equally.
/// Use spacer().grow(2) for a double share.
#[cfg_attr(debug_assertions, track_caller)]
pub fn spacer() -> StackItem {
    view().grow(1)
}

impl Stack {
    #[doc(hidden)]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn from_items<const N: usize>(axis: Axis, items: [StackItem; N]) -> Self {
        let mut parent = stack(axis, Vec::with_capacity(N));
        for item in items {
            parent.push_item(item);
        }
        parent
    }

    pub(crate) fn push_item(&mut self, item: StackItem) {
        if item.weight == 0 {
            self.children.push(item.node);
        } else {
            self.attributes.layout.weighted = true;
            self.children
                .push(weighted(item.node, self.axis, item.weight));
        }
    }
}

fn weighted(node: Node, axis: Axis, weight: u16) -> Node {
    node.map_attributes(move |attributes| {
        // A previous explicit dimension becomes a minimum in the growing axis.
        let layout = &mut attributes.layout;
        layout.grow = weight;
        match axis {
            Axis::Horizontal => {
                attributes.allocated[0] = true;
                layout.fill_width = false;
                layout.fixed_width = false;
            }
            Axis::Vertical => {
                attributes.allocated[1] = true;
                layout.fill_height = false;
                layout.fixed_height = false;
            }
        }
    })
}
