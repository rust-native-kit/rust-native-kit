#![cfg(feature = "compiler")]

use rnkit_vm::{
    Limits, Module, Trap,
    screen::{Error, Screen},
};

fn guest(body: &str, extra: &str) -> Module {
    let text = format!(
        r#"(module
       (memory 1) (data (i32.const 0) "A")
       (func (export "run_event") (param i64) (result i64) {body})
       {extra})"#
    );
    let module = Module::compile(&wat::parse_str(text).unwrap()).unwrap();
    Module::load(&module.image().unwrap()).unwrap()
}

const NEXT: &str = r#"
    local.get 0 i64.eqz if else
        i32.const 0 i32.const 0 i32.load8_u i32.const 1 i32.add i32.store8
    end
    i64.const 4294967296"#;

#[test]
fn a_bad_replacement_cannot_reset_or_detach_the_live_screen() {
    let candidates = [
        (
            guest(NEXT, "(func $init unreachable) (start $init)"),
            Error::Guest(Trap::Unreachable),
        ),
        (guest("unreachable", ""), Error::Guest(Trap::Unreachable)),
        (guest("i64.const 4295032832", ""), Error::InvalidBatch),
        (guest("i64.const -1", ""), Error::InvalidBatch),
        (guest("i64.const 0", ""), Error::InvalidBatch),
    ];
    let module = guest(NEXT, "");
    let mut screen = Screen::open(&module, Limits::default(), |bytes| bytes == b"A").unwrap();
    let controls = screen.attachment();
    assert_eq!(screen.press(&controls, 1).unwrap(), b"B");
    for (other, expected) in &candidates {
        assert_eq!(
            screen.replace(other, |_| panic!("not a valid first frame")),
            Err(*expected)
        );
        assert_eq!(screen.commands().unwrap(), b"B");
    }
    assert_eq!(screen.replace(&module, |_| false), Err(Error::InvalidBatch));
    assert_eq!(screen.reconnect(), Err(Error::Guest(Trap::UnknownExport)));
    assert_eq!(screen.press(&controls, 1).unwrap(), b"C");
    screen.replace(&module, |bytes| bytes == b"A").unwrap();
    assert_eq!(screen.press(&controls, 1), Err(Error::StaleAttachment));
    assert_eq!(screen.commands().unwrap(), b"A");
}

#[test]
fn a_trap_or_invalid_output_quarantines_the_guest_until_replacement() {
    for (failure, expected) in [
        ("unreachable", Error::Guest(Trap::Unreachable)),
        ("i64.const -1 return", Error::InvalidBatch),
    ] {
        let module = guest(
            &format!(
                r#"local.get 0 i64.eqz if else
            i32.const 0 i32.const 42 i32.store8 {failure} end
            i64.const 4294967296"#
            ),
            "",
        );
        let mut s = Screen::open(&module, Limits::default(), |_| true).unwrap();
        let controls = s.attachment();
        assert_eq!(s.press(&controls, 1), Err(expected));
        assert_eq!(s.commands(), Err(Error::Failed));
        assert_eq!(s.press(&controls, 1), Err(Error::Failed));
        assert_eq!(s.reconnect(), Err(Error::Failed));
        s.replace(&module, |bytes| bytes == b"A").unwrap();
        assert_eq!(s.commands().unwrap(), b"A");
    }
}

#[test]
fn reconnect_preserves_state_and_isolates_stale_callbacks() {
    let module = guest(
        NEXT,
        r#"(func (export "reconnect") (result i64) i64.const 4294967296)"#,
    );
    let mut s = Screen::open(&module, Limits::default(), |_| true).unwrap();
    let other = Screen::open(&module, Limits::default(), |_| true).unwrap();
    let first = s.attachment();
    assert_eq!(s.press(&other.attachment(), 1), Err(Error::StaleAttachment));
    assert_eq!(s.press(&first, 0), Err(Error::ReservedId));
    assert_eq!(s.press(&first, 1).unwrap(), b"B");
    assert_eq!(s.reconnect().unwrap(), b"B");
    assert_eq!(s.press(&first, 1), Err(Error::StaleAttachment));
    let current = s.attachment();
    assert_eq!(s.press(&current, 1).unwrap(), b"C");
    assert_eq!(other.commands().unwrap(), b"A");
}

#[test]
fn a_snapshot_resumes_before_mount_and_checks_both_memory_ranges() {
    let module = guest(
        NEXT,
        r#"
        (func (export "save_state") (result i64) i64.const 4294967296)
        (func (export "prepare_state") (param i32) (result i32) i32.const 0)
    "#,
    );
    let mut old = Screen::open(&module, Limits::default(), |_| true).unwrap();
    let token = old.attachment();
    old.press(&token, 1).unwrap();
    let state = old.snapshot().unwrap();
    assert_eq!(state, b"B");
    let mut new =
        Screen::resume(&module, Limits::default(), &state, |batch| batch == b"B").unwrap();
    assert_eq!(new.press(&token, 1), Err(Error::StaleAttachment));
    let malformed = guest(
        NEXT,
        r#"
        (func (export "save_state") (result i64) i64.const 4295032832)
        (func (export "prepare_state") (param i32) (result i32) i32.const -1)
    "#,
    );
    let mut other = Screen::open(&malformed, Limits::default(), |_| true).unwrap();
    assert_eq!(other.snapshot(), Err(Error::InvalidState));
    assert!(matches!(
        Screen::resume(&malformed, Limits::default(), &state, |_| true),
        Err(Error::InvalidState)
    ));
    assert!(matches!(
        Screen::resume(&module, Limits::default(), &vec![0; 256 * 1024 + 1], |_| {
            true
        }),
        Err(Error::InvalidState)
    ));
    assert_eq!(old.press(&token, 1).unwrap(), b"C");
}

#[test]
fn absent_snapshot_is_optional_but_a_trapping_export_quarantines_the_guest() {
    let module = guest(NEXT, "");
    let mut old = Screen::open(&module, Limits::default(), |_| true).unwrap();
    assert_eq!(old.snapshot(), Err(Error::Guest(Trap::UnknownExport)));
    assert_eq!(old.commands().unwrap(), b"A");
    let bad = guest(
        NEXT,
        r#"(func (export "save_state") (result i64) unreachable)"#,
    );
    let mut screen = Screen::open(&bad, Limits::default(), |_| true).unwrap();
    assert_eq!(screen.snapshot(), Err(Error::Guest(Trap::Unreachable)));
    assert_eq!(screen.commands(), Err(Error::Failed));
}
