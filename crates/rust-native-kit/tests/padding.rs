use rnkit_renderer::ContentLayout;
use rust_native::{Command, Connections, Kind, encode, prelude::*};

#[test]
fn asymmetric_padding_precedes_decoration_and_children_on_reconnect() {
    let host = Connections::default();
    let (key, initial) = host.open(
        col! {
            text("abc").grow(1),
            stack!{text("inside")}.padding(3).padding_x(17)
        }
        .align(Align::End)
        .padding(5)
        .padding_y(13)
        .border(2, Color::WHITE)
        .padding_edges(1, 2, 3, 4),
    );
    let id = initial[0].id();
    let all = ContentLayout {
        gap: 0,
        padding: rust_native::Insets {
            start: 3,
            top: 4,
            end: 5,
            bottom: 6,
        },
        align: Align::End,
    };
    assert!(
        matches!(initial[0],Command::Create(_,_,Kind::Stack(_),layout) if layout.padding==0 && layout.weighted)
    );
    assert_eq!(initial[1], Command::Content(id, all));
    assert!(matches!(initial[2], Command::Decoration(..)));
    assert_eq!(
        encode(&initial[1..2]),
        [
            &[15][..],
            &id.to_le_bytes(),
            &[27, 3, 0, 4, 0, 5, 0, 6, 0, 3]
        ]
        .concat()
    );
    assert!(initial.iter().any(|c|matches!(c,Command::Content(other,item) if *other!=id && item.padding.word()==0x0003_0011_0003_0011)));
    let (key, snapshot) = host.reconnect(key).unwrap();
    assert_eq!(initial, snapshot);
    assert!(host.close(key));
}
#[test]
fn back_to_uniform_padding_needs_no_extra_configuration() {
    let host = Connections::default();
    let (key, ops) = host.open(
        row! {
            view().padding_x(2).padding_y(2),
            stack!{}.padding_edges(1,2,3,4).padding(2)
        }
        .align(Align::End)
        .align(Align::Center)
        .padding_y(5)
        .padding(2),
    );
    assert_eq!(ops.len(), 3);
    assert!(
        ops.iter()
            .all(|c| matches!(c,Command::Create(_,_,_,l) if l.padding==2))
    );
    assert!(host.close(key));
}
#[test]
fn edges_saturate_independently() {
    let host = Connections::default();
    let (key, ops) = host.open(
        view()
            .padding_edges(u16::MAX, 0, 2, 1)
            .border(3, Color::WHITE),
    );
    assert!(matches!(ops[1],Command::Content(_,ref c) if c.padding.word()==0x0004_0005_0003_ffff));
    assert!(host.close(key));
}

#[screen]
fn resizable() -> impl View {
    let size = state(|| 12_u16);
    col!{
        text("Title").text_style(move||TextStyle::new().lines(2)).font_size(move||size.get()).bold(),
        button("Resize").on_press(move||size.set(20)),
        button("Remove gap").on_press(move||size.set(0)),
        row!{text("constant")}.gap(move||size.get()).gap(7).padding(move||size.get()).padding(4)
    }.gap(move||size.get()).padding(move||size.get()).padding_y(10).align(Align::Start).border(2,Color::WHITE)
}

#[test]
fn changing_spacing_and_type_keeps_controls_and_reconnects_with_current_values() {
    let host = Connections::default();
    let (key, ops) = host.open(resizable());
    let root = ops[0].id();
    let find = |label: &str| {
        ops.iter()
            .find_map(|op| match op {
                Command::Text(id, title) if title.as_ref() == label => Some(*id),
                _ => None,
            })
            .unwrap()
    };
    assert_eq!(
        ops.iter()
            .filter(|op| matches!(op, Command::Content(..)))
            .count(),
        1
    );
    let title = find("Title");
    for (name, n) in [("Resize", 20u16), ("Remove gap", 0u16)] {
        let delta = host.press(key, find(name)).unwrap();
        let spacing = ContentLayout {
            gap: n,
            align: Align::Start,
            padding: rust_native::Insets {
                start: n + 2,
                top: 12,
                end: n + 2,
                bottom: 12,
            },
        };
        assert_eq!(delta.len(), 2);
        assert!(delta.contains(&Command::Content(root, spacing)));
        assert!(delta.contains(&Command::Typography(
            title,
            TextStyle::new().font_size(n).bold().lines(2)
        )));
        let packed = encode(&[Command::Content(root, spacing)]);
        assert_eq!(
            &packed[18..],
            if n == 0 { &[1][..] } else { &[129, 20, 0][..] }
        );
        assert!(host.press(key, find(name)).unwrap().is_empty());
    }
    let (key, replay) = host.reconnect(key).unwrap();
    assert!(
        matches!(replay[1],Command::Content(id,ref s) if id==root&&s.gap==0&&s.padding.start==2&&s.padding.top==12)
    );
    assert!(host.close(key));
}

#[screen]
fn overlapping_edges(reads: std::rc::Rc<std::cell::Cell<usize>>) -> impl View {
    let size = state(|| 4u16);
    let unused = || -> u16 { panic!("an overridden getter ran") };
    col! {
        stack!{text("Edge")}
            .padding(move || {
                reads.set(reads.get() + 1);
                size.get()
            })
            .border(2, Color::WHITE),
        stack!{text("Axis")}
            .padding_edges(unused, size, unused, 10)
            .padding_x(move || size.get() * 2),
        stack!{}
            .padding(unused)
            .padding_y(unused)
            .padding_x(2)
            .padding_y(2),
        button("Change").on_press(move || size.set(8)),
    }
}

#[test]
fn bound_edges_share_reads_drop_overrides_and_only_update_their_containers() {
    let reads = std::rc::Rc::new(std::cell::Cell::new(0));
    let host = Connections::default();
    let (key, initial) = host.open(overlapping_edges(reads.clone()));
    let spacing = |ops: &[Command]| {
        ops.iter()
            .filter_map(|op| match op {
                Command::Content(id, content) => Some((*id, content.padding)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let edges = spacing(&initial);
    assert_eq!(edges.len(), 2);
    assert_eq!(edges[0].1, rust_native::Insets::all(6));
    assert_eq!(
        edges[1].1,
        rust_native::Insets {
            start: 8,
            top: 4,
            end: 8,
            bottom: 10
        }
    );
    assert_eq!(reads.get(), 1);
    let trigger = initial
        .iter()
        .find_map(|op| match op {
            Command::Text(id, value) if value.as_ref() == "Change" => Some(*id),
            _ => None,
        })
        .unwrap();
    let diff = host.press(key, trigger).unwrap();
    assert_eq!(diff.len(), 2);
    let changed = spacing(&diff);
    assert!(changed.contains(&(edges[0].0, rust_native::Insets::all(10))));
    assert!(changed.contains(&(
        edges[1].0,
        rust_native::Insets {
            start: 16,
            top: 8,
            end: 16,
            bottom: 10
        }
    )));
    assert_eq!(reads.get(), 2);
    // set invalidates even for equal inputs. Re-evaluating the getter
    // once must still produce no native operations for equal output.
    assert!(host.press(key, trigger).unwrap().is_empty());
    assert_eq!(reads.get(), 3);
    let (key, restored) = host.reconnect(key).unwrap();
    let current = spacing(&restored);
    assert_eq!(current.len(), 2);
    assert!(changed.iter().all(|c| current.contains(c)));
    assert!(host.close(key));
}
