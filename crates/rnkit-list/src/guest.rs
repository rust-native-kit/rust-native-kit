//! Keep row closures inside the VM. The native scroll view owns movement,
//! while the guest mounts a bounded slice around the visible page.
use super::{Change, Listener, Source};
use rnkit_reactive::state;
use rnkit_view::{
    Attributes, Node, Prop, SizeExt, Stack, View, col, component, scroll_view, switch_view, view,
};
use std::{cell::Cell, rc::Rc};

fn space(mut rows: Stack, mut length: u64) -> Stack {
    while length > 0 {
        let part = length.min(u16::MAX as u64);
        rows = rows.child(view().height(part as u16));
        length -= part;
    }
    rows
}

fn rows(source: &Source, page: u32) -> Stack {
    let h = u64::from(source.viewport_height);
    let offset = u64::from(page) * h;
    let first = source.at(offset.saturating_sub(h));
    let last = source
        .at(offset + 3 * h)
        .saturating_add(1)
        .min(source.len());
    let mut rows = space(col! {}, source.top(first));
    for index in first..last {
        let data = source.data.clone();
        let row = component("ListRow", move || {
            if let Some(label) = data.text(index) {
                Node::Text {
                    value: Prop::Fixed(label),
                    attributes: Attributes::default(),
                }
            } else {
                data.render(index).expect("requested row")
            }
        })
        .dimensions(
            source.width,
            source.height(index).clamp(1, u16::MAX as u64) as u16,
        );
        rows = rows.child(row);
    }
    space(rows, source.extent().saturating_sub(source.top(last)))
}

pub(super) fn viewport(source: Source, attributes: Attributes) -> Node {
    component("VMList", move || {
        let height = u32::from(source.viewport_height);
        let current = Rc::new(Cell::new(0u32));
        let page = state(|| (0u32, 0u64));
        let render = source.clone();
        let visible = switch_view(move || page.get(), move |(index, _)| rows(&render, index));
        let offset = current.clone();
        let mut scroll = scroll_view(visible).on_scroll(move |metrics| {
            offset.set(metrics.offset);
            let next = metrics.offset / height;
            if page.get().0 != next {
                page.update(|s| s.0 = next);
            }
        });
        *scroll.attributes() = attributes;
        // The scroll view of the platform has the pull. The hook that says
        // whether the list loads came with the attributes.
        if let Some(load) = source.pulled.clone() {
            scroll = scroll.on_pull(move || load());
        }
        let handle = scroll.handle();
        let updates = source.clone();
        let listener: Rc<Listener> = Rc::new(move |change| {
            let previous = current.get();
            let target = updates
                .scroll_offset(change, previous.into(), height.into())
                .round() as u32;
            current.set(target);
            page.update(|(index, revision)| {
                *index = target / height;
                if !matches!(change, Change::Scroll { .. }) {
                    *revision = revision.wrapping_add(1);
                }
            });
            if target != previous {
                handle.scroll_to(target);
            }
        });
        source.data.listen(Rc::downgrade(&listener));
        rnkit_lifecycle::on_dispose(move || drop(listener));
        scroll
    })
    .into_node()
}
