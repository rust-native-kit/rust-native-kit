use rust_native::{Command, Connections, Kind, LevelSpec, encode, prelude::*};
use std::{cell::Cell, rc::Rc};

#[screen]
fn mixer(calls: Rc<Cell<usize>>) -> impl View {
    let on = state(|| true);
    let n = state(|| 30_u16);
    col! {
        switch("Audio").value(on),
        slider("Volume").range(10..=100).value(n).enabled(move||on.get())
            .on_change(move|value|{
                calls.set(calls.get()+1);
                if value<=80{n.set(value);}
            }),
        progress("Level").value(n).max(64),
    }
}
#[test]
fn accepted_inputs_skip_echo_rejected_inputs_restore_value_and_snapshot() {
    let ports = Connections::default();
    let calls = Rc::new(Cell::new(0));
    let (id, tree) = ports.open(mixer(calls.clone()));
    let get = |code| tree.iter().find(|op| op.opcode() == code).unwrap().id();
    let (toggle, slider, bar) = (get(16), get(17), get(18));
    assert!(ports.adjust(id, bar, 0).is_none());
    assert!(ports.adjust(id, toggle, 2).is_none());
    assert!(ports.adjust(id, slider, 0).is_none());
    assert_eq!(
        ports.adjust(id, slider, 42).unwrap(),
        [Command::Level(bar, 42)]
    );
    assert!(ports.adjust(id, slider, 42).unwrap().is_empty());
    assert_eq!(calls.get(), 1);
    assert_eq!(
        ports.adjust(id, slider, 81).unwrap(),
        [Command::Level(slider, 42)]
    );
    assert_eq!(
        ports.adjust(id, slider, 77).unwrap(),
        [Command::Level(bar, 64)]
    );
    assert_eq!(
        ports.adjust(id, toggle, 0).unwrap(),
        [Command::Enabled(slider, false)]
    );
    assert!(ports.adjust(id, slider, 50).is_none());
    let (new, snapshot) = ports.reconnect(id).unwrap();
    assert!(snapshot.contains(&Command::Level(slider, 77)));
    assert!(snapshot.contains(&Command::Level(toggle, 0)));
    assert!(snapshot.contains(&Command::Enabled(slider, false)));
    assert_eq!(calls.get(), 3);
    assert!(ports.adjust(id, toggle, 1).is_none());
    assert_eq!(
        ports.adjust(new, toggle, 1).unwrap(),
        [Command::Enabled(slider, true)]
    );
    assert!(ports.close(new));
    assert!(ports.adjust(new, slider, 20).is_none());
}

#[test]
fn uncontrolled_native_value_survives_reconnect_and_uses_unsigned_ticks() {
    let ports = Connections::default();
    let (id, tree) = ports.open(slider("Large").range(48000..=u16::MAX).initial(60000));
    let control = tree[0].id();
    assert!(ports.adjust(id, control, 65000).unwrap().is_empty());
    let (new, snapshot) = ports.reconnect(id).unwrap();
    assert!(snapshot.contains(&Command::Level(control, 65000)));
    let bytes = encode(&snapshot[..1]);
    assert_eq!(bytes.len(), 35);
    assert_eq!(bytes[0], 15);
    assert_eq!(bytes[9], 17);
    assert_eq!(&bytes[22..24], &u16::MAX.to_le_bytes());
    assert_eq!(&bytes[24..26], &48000_u16.to_le_bytes());
    assert!(matches!(
        tree[0],
        Command::Create(
            _,
            _,
            Kind::Level(LevelSpec::Slider {
                min: 48000,
                max: u16::MAX
            }),
            _
        )
    ));
    assert!(ports.close(new));
}

#[test]
fn static_progress_never_adds_a_binding_or_accepts_input() {
    let mut ui = rust_native::Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(progress("Upload").value(128).max(100));
    let bar = &ui.renderer().controls()[0];
    assert_eq!(bar.level, 100);
    assert_eq!(ui.live_counts().bindings, 0);
    assert!(!ui.adjust(bar.id, 24));
}

#[test]
fn a_spinner_is_the_activity_indicator_of_the_platform_and_takes_no_input() {
    let ports = Connections::default();
    let (id, tree) = ports.open(col! {
        spinner(),
        spinner().large().tint(Color::rgb(255, 106, 31)).label("Loading messages"),
    });
    let rings: Vec<_> = tree
        .iter()
        .filter_map(|op| match op {
            Command::Create(view, _, Kind::Level(LevelSpec::Busy { large }), layout) => Some((
                *view,
                *large,
                layout.min_width,
                layout.min_height,
                op.opcode(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(rings.len(), 2);
    assert_eq!((rings[0].1, rings[0].2, rings[0].3), (false, 24, 24));
    assert_eq!((rings[1].1, rings[1].2, rings[1].3), (true, 40, 40));
    assert_eq!(rings[0].4, 34);
    assert!(!LevelSpec::Busy { large: false }.interactive());
    // Nothing a person does to it reaches the app.
    assert!(ports.adjust(id, rings[0].0, 1).is_none());
    assert!(
        tree.iter()
            .any(|op| matches!(op, Command::Paint(view, _) if *view == rings[1].0))
    );
}
