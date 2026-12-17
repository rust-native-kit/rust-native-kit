#[path = "../examples/support/controls.rs"]
mod controls;
use controls::Controls;
use rnkit_renderer::commands::Commands;
use rnkit_vm_reader::{Command, Reader, encode};

#[test]
fn renders_guest_commands_atomically_and_ignores_detached_buttons() {
    let mut guest = Reader::default();
    let ops = guest.dispatch(0);
    let first = encode(&ops);
    let next = ops
        .iter()
        .find_map(|op| match op {
            Command::Text(id, text) if &**text == "Next page" => Some(*id),
            _ => None,
        })
        .unwrap();
    let mut renderer = Commands::default();
    let mut tree = Controls::default();
    assert!(Controls::accepts(&first));
    assert!(tree.apply(&mut renderer, &first, true));
    let find = |ops: &[Command]| {
        ops.iter()
            .find_map(|op| match op {
                Command::Text(id, text) if &**text == "Next page" => Some(*id),
                _ => None,
            })
            .unwrap()
    };
    let button = find(&renderer.take());
    let button = renderer.button(button).unwrap();
    assert_eq!(tree.button(button), Some(next));
    let patch = encode(&guest.dispatch(next));
    let before = renderer.snapshot();
    for bad in [vec![], first.clone(), [patch.clone(), vec![0xff]].concat()] {
        assert!(!tree.apply(&mut renderer, &bad, bad.is_empty()));
        assert_eq!(before, renderer.snapshot());
        assert!(renderer.take().is_empty());
    }
    let second = encode(&guest.reconnect().unwrap());
    for bad in [
        [first.clone(), first.clone()].concat(),
        second[..second.len() - 1].to_vec(),
    ] {
        assert!(!tree.apply(&mut renderer, &bad, true));
        assert_eq!(before, renderer.snapshot());
    }
    assert!(tree.apply(&mut renderer, &patch, false));
    assert!(
        renderer
            .take()
            .iter()
            .any(|op| matches!(op, Command::Text(_, s) if &**s=="2 / 12"))
    );
    assert!(tree.apply(&mut renderer, &second, true));
    assert_eq!(tree.button(button), None);
    let fresh = find(&renderer.take());
    assert_eq!(tree.button(renderer.button(fresh).unwrap()), Some(next));
    tree.clear(&mut renderer);
    assert!(renderer.snapshot().is_empty());
}
