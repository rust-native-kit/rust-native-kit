use super::*;
use rnkit_platform::device::Response;
use rnkit_renderer::{
    Kind, Layout,
    commands::{Command, Commands},
};
use rnkit_task::{
    Callback,
    calls::{self, Function, Run},
};

#[test]
fn guest_clocks_report_unix_and_monotonic_nanoseconds() {
    use rnkit_vm_engine::Value;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    let wasm = wat::parse_str(
        r#"(module
        (import "rnkit_clock" "system" (func $wall (result i64)))
        (import "rnkit_clock" "steady" (func $tick (result i64)))
        (func (export "wall") (result i64) call $wall)
        (func (export "tick") (result i64) call $tick)
    )"#,
    )
    .unwrap();
    let module = Module::compile(&wasm).unwrap();
    let mut guest = module.link(limits(), apis(&module).unwrap()).unwrap();
    let mut read = |name| match guest.call(name, &[]).unwrap() {
        Some(Value::I64(value)) => value as u64,
        other => panic!("unexpected clock response {other:?}"),
    };
    let wall = || {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64
    };
    let start = wall();
    let system = read("wall");
    assert!((start..=wall()).contains(&system));
    let tick = read("tick");
    assert!(tick < system);
    std::thread::sleep(Duration::from_millis(2));
    assert!(read("tick") >= tick + 1_000_000);
}

thread_local! {
    static SENT: RefCell<Option<Callback<u32>>> = const { RefCell::new(None) };
}

#[cfg(all(feature = "dev", debug_assertions))]
#[test]
fn only_the_first_install_reads_the_restart_handoff() {
    let batch =
        rnkit_vm_bridge::encode(vec![Command::Create(1, 0, Kind::Button, Layout::default())]);
    let data = batch
        .iter()
        .map(|b| format!("\\{b:02x}"))
        .collect::<String>();
    let descriptor = (batch.len() as u64) << 32;
    // Increment the byte restored by prepare_state on every first render.
    let wasm = wat::parse_str(format!(
        r#"(module
        (memory 1) (data (i32.const 0) "{data}")
        (func (export "prepare_state") (param i32) (result i32) i32.const 4096)
        (func (export "run_event") (param i64) (result i64)
            i32.const 4096 i32.const 4096 i32.load8_u i32.const 1 i32.add i32.store8
            i64.const {descriptor})
        (func (export "save_state") (result i64) i64.const 4294971392)
    )"#
    ))
    .unwrap();
    let image = Module::compile(&wasm).unwrap().image().unwrap();
    let mut renderer = Commands::default();
    let mut app = Preview::default();
    app.restore(vec![7]);
    assert!(app.stage(&[]).is_err());
    app.stage(&image).unwrap();
    assert_eq!(app.snapshot(), None);
    app.install(&mut renderer).unwrap();
    assert_eq!(app.snapshot(), Some(vec![8]));
    assert!(app.initial.is_none());
    app.stage(&image).unwrap();
    assert_eq!(app.snapshot(), Some(vec![8]));
    app.install(&mut renderer).unwrap();
    assert_eq!(app.snapshot(), Some(vec![9]));
    app.close(&mut renderer);
}

static WATCH: Function = Function::new(
    "watch",
    Run::Now(|input| {
        SENT.replace(Some(calls::decode(input)?));
        calls::encode(&())
    }),
);

fn watching(trap: bool) -> Vec<u8> {
    let commands =
        rnkit_vm_bridge::encode(vec![Command::Create(1, 0, Kind::Button, Layout::default())]);
    let data = commands
        .iter()
        .map(|b| format!("\\{b:02x}"))
        .collect::<String>();
    let descriptor = (commands.len() as u64) << 32;
    let end = if trap {
        "unreachable".into()
    } else {
        format!("i64.const {descriptor}")
    };
    // Every instance reuses listener number seven. Start the stream before
    // the screen either returns the first batch or fails.
    let wasm = wat::parse_str(format!(
        r#"(module
        (import "rnkit_api" "watch" (func $watch (param i32 i32 i64) (result i32)))
        (memory 1) (data (i32.const 0) "{data}") (data (i32.const 4096) "\07")
        (func (export "run_event") (param i64) (result i64)
            i32.const 4096 i32.const 1 i64.const 0 call $watch drop {end})
    )"#
    ))
    .unwrap();
    Module::compile(&wasm).unwrap().image().unwrap()
}

#[test]
fn failed_and_superseded_guests_release_only_their_own_callbacks() {
    calls::add(&WATCH);
    calls::serve();
    let mut preview = Preview::default();
    let mut renderer = Commands::default();
    let good = watching(false);
    let bad = watching(true);
    preview.stage(&good).unwrap();
    preview.install(&mut renderer).unwrap();
    let original = SENT.take().unwrap();
    for _ in 0..3 {
        assert!(preview.stage(&bad).is_err());
        assert!(preview.stopped());
        assert!(!SENT.take().unwrap().call(12));
        assert!(original.call(3));
        rnkit_dispatch::drain();
        assert_eq!(
            host::answers(),
            [(7, Response::Bytes(calls::encode(&3u32).unwrap()))]
        );
    }
    preview.stage(&good).unwrap();
    let superseded = SENT.take().unwrap();
    preview.stage(&good).unwrap();
    let newest = SENT.take().unwrap();
    assert!(superseded.is_closed());
    assert!(!original.is_closed());
    assert!(newest.call(9));
    rnkit_dispatch::drain();
    assert!(host::answers().is_empty());
    preview.install(&mut renderer).unwrap();
    assert!(original.is_closed());
    assert_eq!(
        host::answers(),
        [(7, Response::Bytes(calls::encode(&9u32).unwrap()))]
    );
    preview.close(&mut renderer);
    assert!(newest.is_closed());
}

#[test]
fn an_invalid_replacement_keeps_the_host_but_an_unsupported_command_can_fall_back() {
    use rnkit_core::Hook;
    use rnkit_platform::api::ViewRequest;
    let image = |commands| {
        let batch = rnkit_vm_bridge::encode(commands);
        let data = batch
            .iter()
            .map(|b| format!("\\{b:02x}"))
            .collect::<String>();
        let descriptor = (batch.len() as u64) << 32;
        let wasm = wat::parse_str(format!(
            r#"(module
                (memory 1) (data (i32.const 0) "{data}")
                (func (export "run_event") (param i64) (result i64) i64.const {descriptor})
            )"#
        ))
        .unwrap();
        Module::compile(&wasm).unwrap().image().unwrap()
    };
    let mut preview = Preview::default();
    let mut renderer = Commands::default();
    let good = image(vec![Command::Create(1, 0, Kind::Button, Layout::default())]);
    preview.stage(&good).unwrap();
    preview.install(&mut renderer).unwrap();
    let original = preview.native(1).unwrap();
    renderer.take();
    let sheet = |id| {
        let request = ViewRequest {
            factory: "sheet@1".into(),
            key: "paper".into(),
            args: vec![],
        };
        Command::Create(id, 0, Kind::Native(Hook::new(request)), Layout::default())
    };
    let duplicate = image(vec![sheet(1), sheet(2)]);
    assert!(
        preview
            .stage(&duplicate)
            .unwrap_err()
            .contains("duplicate native view key")
    );
    assert!(preview.stopped());
    assert_eq!(preview.native(1), Some(original));
    assert!(renderer.take().is_empty());

    let unsupported = image(vec![Command::Create(
        1,
        0,
        Kind::Native(Hook::new(())),
        Layout::default(),
    )]);
    assert!(
        preview
            .stage(&unsupported)
            .unwrap_err()
            .contains("requires a native host")
    );
    assert!(!preview.stopped());
    assert_eq!(preview.native(1), Some(original));
    preview.stage(&good).unwrap();
    preview.install(&mut renderer).unwrap();
    assert_ne!(preview.native(1), Some(original));
    preview.close(&mut renderer);
}

#[test]
fn unmounted_native_views_must_already_match_the_host() {
    static VIEW: Function = Function::new(
        "demo/src/lib.rs:toggle@1#known",
        Run::View(|_, _| panic!("linking must not construct a view")),
    );
    calls::add(&VIEW);
    calls::serve();
    let with_factory = |name: &str| {
        let wasm = wat::parse_str(format!(
            r#"(module
            (import "rnkit_view" "{name}" (func $require))
            (func (export "later") call $require)
        )"#
        ))
        .unwrap();
        Module::compile(&wasm).unwrap()
    };
    let module = with_factory("demo/src/lib.rs:toggle@1#known");
    let mut instance = module.link(limits(), apis(&module).unwrap()).unwrap();
    assert_eq!(instance.call("later", &[]).unwrap(), None);
    for key in [
        "demo/src/lib.rs:toggle@2#known",
        "demo/src/lib.rs:toggle@1#changed",
    ] {
        let error = apis(&with_factory(key)).err().unwrap();
        assert!(error.starts_with(rnkit_platform::api::CHANGED));
        assert!(error.contains("src/lib.rs:toggle@"));
    }
    assert!(rnkit_platform::api::resolve("demo/src/lib.rs:toggle@1#known").is_none());
}
