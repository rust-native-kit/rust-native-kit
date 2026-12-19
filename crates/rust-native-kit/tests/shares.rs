use rust_native::{Command, Connections, Kind, encode, prelude::*};

#[component]
fn card() -> impl View {
    text("Name").dimensions(30, 44)
}

#[component]
fn nested() -> impl View {
    card().width(45)
}

#[test]
fn stack_uses_native_weights_across_component_scopes_without_extra_views() {
    let host = Connections::default();
    let (key, commands) = host.open(
        row! {
            nested().height(56).grow(2),
            spacer(),
            card().min_width(0).grow(0),
        }
        .gap(6)
        .width(300),
    );
    let views: Vec<_> = commands
        .iter()
        .filter_map(|op| match op {
            Command::Create(_, _, kind, layout) => Some((kind, *layout, op)),
            _ => None,
        })
        .collect();
    assert_eq!(views.len(), 4);
    let [(_, root, _), (kind, a, op), (_, space, _), (_, b, _)] = views[..] else {
        panic!()
    };
    assert!(root.weighted && root.fixed_width);
    assert_eq!(root.flags(), 128 | 16);
    assert_eq!(root.gap, 6);
    assert!(matches!(kind, Kind::Text));
    assert_eq!((a.min_width, a.min_height, a.grow), (45, 56, 2));
    assert!(!a.fixed_width && a.fixed_height);
    assert_eq!(space.grow, 1);
    assert_eq!((b.min_width, b.min_height, b.grow), (0, 44, 0));
    assert!(!b.fixed_width && b.fixed_height);
    let packet = encode(std::slice::from_ref(op));
    assert_eq!(packet[0], 0xf3);
    assert_eq!(packet[25], 64 | 32);
    assert_eq!(&packet[26..], &2_u64.to_le_bytes());
    let (new, snapshot) = host.reconnect(key).unwrap();
    assert_eq!(encode(&snapshot), encode(&commands));
    assert!(host.close(new));
}

#[test]
fn nested_weighted_containers_keep_both_flags_and_plain_stacks_keep_their_small_header() {
    let host = Connections::default();
    let (key, commands) = host.open(
        view()
            .child(row! {spacer(),text("End")}.grow(3))
            .child(col! {}),
    );
    let Command::Create(_, _, _, inner) = &commands[1] else {
        panic!()
    };
    assert_eq!(inner.flags(), 128 | 64);
    assert_eq!(inner.child_word(), 3);
    let last = commands.last().unwrap();
    assert_eq!(last.wire_tag(), 1);
    assert_eq!(encode(std::slice::from_ref(last)).len(), 25);
    assert!(host.close(key));
}

// A filled view uses the reserved low nibble of the flags, followed by
// placement + fill axes. Earlier non-filled records remain byte-for-byte stable.
#[test]
fn filling_and_placement_survive_the_packed_transport_and_reconnect() {
    let host = Connections::default();
    let (key, commands) = host.open(
        stack! {
            nested().fill_width().at(Alignment::BottomEnd).inset().start(7).bottom(12),
            text_field().placeholder("Here").fill().at(Alignment::Top),
            text("Fixed").fill().dimensions(81,32),
            text("Minimum").min_width(10).fill().min_height(15),
        }
        .fill(),
    );
    let views: Vec<_> = commands
        .iter()
        .filter_map(|c| match c {
            Command::Create(_, _, _, layout) => Some((*layout, encode(std::slice::from_ref(c)))),
            _ => None,
        })
        .collect();
    let [(root, r), (layer, a), (input, b), (fixed, f), (minimum, _)] = views.as_slice() else {
        panic!()
    };
    assert_eq!(root.fill_bits(), 3);
    assert_eq!(&r[25..27], &[15, 48]);
    assert!(layer.fill_width && !layer.fill_height && layer.fixed_height);
    assert_eq!(layer.min_width, 0);
    assert_eq!(layer.min_height, 44);
    assert_eq!(&a[25..27], &[32 | 15, 16 | 9]);
    assert_eq!(&a[27..], &layer.insets.word().to_le_bytes());
    assert_eq!(input.fill_bits(), 3);
    assert_eq!(&b[25..27], &[15, 48 | 2]);
    assert_eq!(&b[35..39], &4u32.to_le_bytes());
    assert_eq!(&b[39..], b"Here");
    assert_eq!(fixed.fill_bits(), 0);
    assert_eq!(f.len(), 34);
    assert_eq!(minimum.fill_bits(), 1);
    assert_eq!((minimum.min_width, minimum.min_height), (10, 15));
    let (new, restored) = host.reconnect(key).unwrap();
    assert_eq!(encode(&restored), encode(&commands));
    assert!(host.close(new));
}

#[test]
fn growth_owns_the_main_axis_and_extended_opcodes_keep_their_placeholders() {
    let host = Connections::default();
    let (key, commands) = host.open(col! {text_area().placeholder("Notes").fill().grow(2)}.fill());
    let op = commands
        .iter()
        .find(|op| matches!(op, Command::Create(_, _, Kind::TextArea(_), _)))
        .unwrap();
    let Command::Create(_, _, _, layout) = op else {
        unreachable!()
    };
    assert!(layout.fill_width && !layout.fill_height);
    assert_eq!(layout.grow, 2);
    let record = encode(std::slice::from_ref(op));
    assert_eq!(record[0], 15);
    assert_eq!(record[9], 20);
    assert_eq!(&record[26..28], &[64 | 15, 16]);
    assert_eq!(&record[28..36], &2u64.to_le_bytes());
    assert_eq!(&record[40..], b"Notes");
    assert!(host.close(key));
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Home,
}

#[screen]
fn first() -> impl View {
    text("first")
}

#[screen]
fn scaffold() -> impl View {
    tab_scaffold(tabs().tab(Tab::Home, first()), |_| {
        TabItem::new("Home", "Home", BarIcon::new("icon.png", "house"))
    })
}

// WinUI builds a column as a grid only when the column says that a child
// takes the space that is left. Without it the tab bar follows the content.
#[test]
fn pages_of_a_tab_scaffold_grow_inside_a_column_that_knows_it() {
    let host = Connections::default();
    let (_, commands) = host.open(scaffold());
    let mut stacks = std::collections::HashMap::new();
    let mut growing = 0;
    for op in &commands {
        let Command::Create(id, parent, kind, layout) = op else {
            continue;
        };
        if matches!(kind, Kind::Stack(_)) {
            stacks.insert(*id, layout.weighted);
        }
        if layout.grow > 0 {
            growing += 1;
            assert_eq!(
                stacks.get(parent),
                Some(&true),
                "view {id} grows in a stack that is not weighted"
            );
        }
    }
    assert!(growing >= 2, "the deck and the pages inside it grow");
}
