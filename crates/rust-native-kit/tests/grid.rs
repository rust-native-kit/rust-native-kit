use rnkit_list::{Change, bind_row, unbind_row};
use rnkit_test::TestRenderer;
use rust_native::{Command, Host, Kind, Layout, Runtime, encode, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[component]
fn entry(n: u64) -> impl View {
    button(text(n.to_string())).label("open")
}

#[test]
fn in_flow_grid_sizes_the_interactive_root_without_a_wrapper() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(
        grid(1..=5)
            .columns(4)
            .cell_size(45, 52)
            .column_gap(4)
            .row_gap(7)
            .render(|&n| entry(n)),
    );
    let nodes = ui.renderer().controls();
    assert_eq!(nodes[0].layout.gap, 7);
    assert_eq!(nodes[1].layout.gap, 4);
    assert_eq!(nodes.len(), 14);
    for control in nodes
        .iter()
        .filter(|c| matches!(c.kind, Kind::Pressable { .. }))
    {
        let layout = control.layout;
        assert!(layout.fixed_width && layout.fixed_height);
        assert_eq!((layout.min_width, layout.min_height), (45, 52));
    }
    assert_eq!(nodes.last().unwrap().layout.min_width, 3 * 45 + 2 * 4);
    assert_eq!(ui.renderer().labels(), ["1", "2", "3", "4", "5"]);
}

#[test]
fn keyed_grid_defers_cell_creation_and_correctly_fills_the_partial_tail() {
    let renders = Rc::new(Cell::new(0));
    let seen = renders.clone();
    let grid = grid(1..=100_000u64)
        .columns(3)
        .key(|n| *n)
        .gap(8)
        .cell_size(80, 60)
        .render(move |n| {
            seen.set(seen.get() + 1);
            entry(*n)
        });
    let handle = grid.handle();
    let source = grid.source();
    let mut mount = source.mount();
    let token = mount.token();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let log = changes.clone();
    mount.listen(move |c| log.borrow_mut().push(c));
    assert_eq!(renders.get(), 0);
    assert_eq!(source.len(), 33_334);
    assert_eq!(source.width, 256);
    assert_eq!(source.at(67), 0);
    assert_eq!(source.at(68), 1);
    assert_eq!(source.at(u64::MAX), source.len());
    assert_eq!(source.extent(), 33_334 * 68);
    assert_eq!(source.key(33_333), Some(100_000));
    assert_eq!(source.key(usize::MAX), None);
    assert_eq!(source.height(0), 68);
    assert_eq!(source.height(33_333), 68);
    assert_eq!(source.height(source.len()), 0);
    assert_eq!(source.height(usize::MAX), 0);
    let bind = |expected: &[&str]| {
        let view = Rc::new(Host::new(|_| TestRenderer::default()));
        let slot = bind_row(token, 33_333, |row| {
            view.mount(row);
            view.with_runtime(|ui| assert_eq!(ui.renderer().labels(), expected));
            let open = view.clone();
            Some(Box::new(move || open.close()))
        });
        assert_ne!(slot, 0);
        unbind_row(token, slot);
        assert!(view.is_closed());
    };
    bind(&["100000"]);
    assert_eq!(renders.get(), 1);
    assert_eq!(
        handle.append([100001, 1, 100002]),
        Err(ListError::Duplicate(1))
    );
    assert_eq!(handle.replace(1, 2), Err(ListError::KeyChanged));
    assert_eq!(
        handle.scroll_to_key(100001),
        Err(ListError::Missing(100001))
    );
    assert!(changes.borrow().is_empty());
    handle.append([100001, 100002, 100003]).unwrap();
    handle.scroll_to_key(100002).unwrap();
    bind(&["100000", "100001", "100002"]);
    assert_eq!(renders.get(), 4);
    assert_eq!(
        *changes.borrow(),
        [
            Change::Append {
                count: 1,
                follow: Follow::Never
            },
            Change::Update {
                index: 33_333,
                top: 33_333 * 68,
                delta: 0,
                preserve: true
            },
            Change::Scroll {
                index: 33_333,
                end: false
            }
        ]
    );
    drop((source, grid, mount));
    assert_eq!(handle.append([4]), Err(ListError::Detached));
}

#[test]
fn invalid_geometry_and_duplicate_keys_are_rejected_even_when_empty() {
    for g in [
        grid(1..1).columns(0),
        grid(1..1).cell_size(0, 10),
        grid(1..1).columns(2000).cell_size(48, 10),
        grid(1..1).row_gap(u16::MAX),
    ] {
        assert!(matches!(
            g.try_render(|_| text("x")),
            Err(ListError::InvalidGrid)
        ));
    }
    assert!(matches!(
        grid([1, 2, 1]).key(|n| *n).try_render(|_| text("x")),
        Err(ListError::Duplicate(1))
    ));
}

#[test]
fn dimensions_survive_command_encoding_with_and_without_overlay_insets() {
    for (width, height) in [(true, false), (false, true), (true, true)] {
        for placement in [None, Some(Alignment::BottomEnd)] {
            let mut layout = Layout {
                min_width: 128,
                min_height: 54,
                fixed_width: width,
                fixed_height: height,
                placement,
                ..Default::default()
            };
            if placement.is_some() {
                layout.insets.end = 17;
            }
            let bytes = encode(&[Command::Create(
                4,
                3,
                Kind::TextField("hint".into()),
                layout,
            )]);
            assert_eq!(bytes[0], 0xf9);
            assert_eq!(bytes[25], layout.flags());
            assert_eq!(&bytes[26..34], &layout.insets.word().to_le_bytes());
            assert_eq!(&bytes[38..], b"hint");
        }
    }
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(view().size(72).min_width(64));
    let l = ui.renderer().controls()[0].layout;
    assert_eq!(
        (l.fixed_width, l.fixed_height, l.min_width, l.min_height),
        (false, true, 64, 72)
    );
}
