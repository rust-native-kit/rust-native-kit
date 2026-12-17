use rust_native::{Command, Connections, encode, prelude::*};
use std::{cell::Cell, rc::Rc};

#[screen]
fn demo(builds: Rc<Cell<u32>>) -> impl View {
    builds.set(builds.get() + 1);
    let n = state(|| 0);
    row! {button("연결").on_press(move||n.inc()),text(move||n.get().to_string())}
}

#[test]
fn replacing_controls_keeps_state_and_rejects_previous_input() {
    let connections = Connections::default();
    let builds = Rc::new(Cell::new(0));
    let (id, initial) = connections.open(demo(builds.clone()));
    let button = initial.iter().find(|cmd| cmd.opcode() == 4).unwrap().id();
    let label = initial.iter().find(|cmd| cmd.opcode() == 3).unwrap().id();
    assert_eq!(
        connections.press(id, button).unwrap(),
        [Command::Text(label, "1".into())]
    );
    let (next, tree) = connections.reconnect(id).unwrap();
    assert_ne!(id, next);
    assert_eq!(builds.get(), 1);
    assert_eq!(tree.len(), initial.len());
    assert!(tree.contains(&Command::Text(label, "1".into())));
    assert!(connections.press(id, button).is_none());
    assert!(!connections.close(id));
    assert!(connections.press(next, label).is_none());
    assert_eq!(
        connections.press(next, button).unwrap(),
        [Command::Text(label, "2".into())]
    );
    assert!(connections.close(next));
    assert!(connections.reconnect(next).is_none());
}

#[test]
fn packed_records_use_utf8_bytes_and_full_width_ids() {
    let id = 0x1020304050607080;
    let bytes = encode(&[
        Command::Text(id, "애🌱".into()),
        Command::Enabled(id, true),
        Command::Remove(id),
    ]);
    assert_eq!(&bytes[0..9], &[5, 128, 112, 96, 80, 64, 48, 32, 16]);
    assert_eq!(&bytes[9..13], &7u32.to_le_bytes());
    assert_eq!(&bytes[13..20], "애🌱".as_bytes());
    assert_eq!(
        (bytes[20], bytes[29], bytes[30], bytes.len()),
        (6, 1, 7, 39)
    );
}

#[test]
fn nested_host_events_cannot_replace_an_active_session_or_steal_its_commands() {
    let ports = Rc::new(Connections::default());
    let route = Rc::new(Cell::new((0, 0)));
    let handler = {
        let weak = Rc::downgrade(&ports);
        let route = route.clone();
        move || {
            let host = weak.upgrade().unwrap();
            let (key, id) = route.get();
            assert!(host.press(key, id).is_none());
            assert!(host.reconnect(key).is_none());
            assert!(!host.save_scroll(key, id, 0));
            assert!(host.flush(key).is_none());
        }
    };
    let (key, initial) = ports.open(button("test").on_press(handler));
    let id = initial.iter().find(|op| op.opcode() == 4).unwrap().id();
    route.set((key, id));
    assert!(ports.press(key, id).is_some());
    let (next, _) = ports.reconnect(key).unwrap();
    assert!(!ports.close(key));
    assert!(ports.close(next));
}
