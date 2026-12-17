//! Exercise complete screen events without retaining a guest memory pointer.
use rnkit_vm::{
    Limits, Module,
    screen::{Error, Screen},
};
use rnkit_vm_reader::{Command, Reader, encode};

pub fn verify(module: &Module) {
    let mut native = Reader::default();
    let first = native.dispatch(0);
    let find = |label: &str| {
        first
            .iter()
            .find_map(|op| match op {
                Command::Text(id, s) if &**s == label => Some(*id),
                _ => None,
            })
            .expect("missing reader control")
    };
    let next = find("Next page");
    let previous = find("Previous page");
    let initial = encode(&first);
    let accept = |bytes: &[u8]| bytes == initial;
    let mut reader = Screen::open(module, Limits::default(), accept).unwrap();
    let mut other = Screen::open(module, Limits::default(), accept).unwrap();
    let controls = reader.attachment();
    let second = other.attachment();
    assert_eq!(reader.press(&second, next), Err(Error::StaleAttachment));
    assert_eq!(reader.press(&controls, 0), Err(Error::ReservedId));
    for id in [previous, next, next, u64::MAX] {
        assert_eq!(
            reader.press(&controls, id).unwrap(),
            encode(&native.dispatch(id))
        );
    }
    // Two controls can have identical IDs in different windows. Window two
    // is still on the first page and has an independent memory and event loop.
    assert_eq!(other.press(&second, previous).unwrap(), &[]);
    assert_eq!(other.commands().unwrap(), &[]);
    let snapshot = native.reconnect().unwrap();
    assert!(
        snapshot
            .iter()
            .any(|op| matches!(op, Command::Text(_,s) if &**s=="3 / 12"))
    );
    assert_eq!(reader.reconnect().unwrap(), encode(&snapshot));
    assert_eq!(reader.press(&controls, next), Err(Error::StaleAttachment));
    let current = reader.attachment();
    // The candidate can be valid bytecode with an incompatible screen.
    assert_eq!(reader.replace(module, |_| false), Err(Error::InvalidBatch));
    assert_eq!(reader.commands().unwrap(), encode(&snapshot));
    for id in [next; 10].into_iter().chain([previous; 12]) {
        assert_eq!(
            reader.press(&current, id).unwrap(),
            encode(&native.dispatch(id))
        );
    }
    reader.replace(module, accept).unwrap();
    assert_eq!(reader.commands().unwrap(), initial);
    assert_eq!(reader.press(&current, next), Err(Error::StaleAttachment));
    let fresh = reader.attachment();
    assert_eq!(
        reader.press(&fresh, next).unwrap(),
        other.press(&second, next).unwrap()
    );
}
