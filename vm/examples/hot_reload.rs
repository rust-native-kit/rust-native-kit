//! Consume the actual guest binaries produced by check-dev.py in one window.
#[cfg(target_os = "macos")]
#[path = "../src/bin/host/mod.rs"]
mod host;

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("AppKit requires macOS.");
}

#[cfg(target_os = "macos")]
fn main() {
    use objc2::{
        MainThreadMarker, Message,
        rc::{Retained, autoreleasepool},
    };
    use objc2_app_kit::{NSApplication, NSButton, NSTextField, NSView};
    use rnkit_macos::{AppKit, send_button_action};
    use rnkit_platform::{Event, EventSink};
    use rnkit_vm::Module;
    use std::{cell::Cell, path::PathBuf, rc::Rc};

    fn visit(view: &NSView, f: &mut impl FnMut(&NSView)) {
        f(view);
        let children = view.subviews();
        for i in 0..children.count() {
            visit(&children.objectAtIndex(i), f);
        }
    }

    fn button(view: &NSView, name: &str) -> Option<Retained<NSButton>> {
        let mut found = None;
        visit(view, &mut |v| {
            if let Some(b) = v.downcast_ref::<NSButton>()
                && b.title().to_string() == name
            {
                assert!(
                    found.replace(b.retain()).is_none(),
                    "duplicate button {name}"
                );
            }
        });
        found
    }

    fn page(view: &NSView, n: u8) {
        let mut labels = vec![];
        visit(view, &mut |v| {
            if let Some(label) = v.downcast_ref::<NSTextField>() {
                labels.push(label.stringValue().to_string());
            }
        });
        assert_eq!(labels, [format!("{n} / 12")]);
    }

    let folder = PathBuf::from(std::env::args_os().nth(1).expect("run vm/check-dev.py"));
    let load = |name: &str| {
        let module =
            Module::compile(&std::fs::read(folder.join(format!("{name}.wasm"))).unwrap()).unwrap();
        #[cfg(feature = "hybrid")]
        let module = {
            let module = module.with_native(rnkit_vm_hybrid::READER);
            let (matched, total) = module.native_coverage();
            eprintln!("{name}: {matched}/{total} functions eligible for native execution");
            if name == "initial" {
                assert!(matched > 0, "set RNKIT_HYBRID_WASM to initial.wasm");
            }
            module
        };
        module
    };
    autoreleasepool(|_| {
        NSApplication::sharedApplication(MainThreadMarker::new().unwrap()).finishLaunching();
        let event = Rc::new(Cell::new(None));
        let queue = event.clone();
        let mut renderer = AppKit::new(
            "RNKit VM test",
            EventSink::new(move |e| {
                if let Event::Press(id) = e {
                    queue.set(Some(id));
                }
            }),
        );
        let root = renderer.window().contentView().unwrap();
        let mut session = host::Session::default();
        let press = |session: &mut host::Session, renderer: &mut AppKit, name: &str| {
            assert!(send_button_action(&button(&root, name).unwrap()));
            let id = event.take().unwrap();
            session.event(renderer, Event::Press(id)).unwrap();
            id
        };
        session.install(&mut renderer, load("initial")).unwrap();
        page(&root, 1);
        press(&mut session, &mut renderer, "Next page");
        let stale = press(&mut session, &mut renderer, "Next page");
        page(&root, 3);
        session.install(&mut renderer, load("added")).unwrap();
        session.event(&mut renderer, Event::Press(stale)).unwrap();
        page(&root, 3);
        press(&mut session, &mut renderer, "Next page");
        page(&root, 5);
        let before = button(&root, "처음").unwrap();
        let broken = Module::compile(&wat::parse_str(r#"(module (memory 1) (func (export "run_event") (param i64)(result i64) unreachable))"#).unwrap()).unwrap();
        assert!(session.install(&mut renderer, broken).is_err());
        assert!(std::ptr::eq(&*before, &*button(&root, "처음").unwrap()));
        page(&root, 5);
        press(&mut session, &mut renderer, "처음");
        page(&root, 1);
        press(&mut session, &mut renderer, "Next page");
        session.install(&mut renderer, load("removed")).unwrap();
        page(&root, 3);
        assert!(button(&root, "처음").is_none());
        press(&mut session, &mut renderer, "Next page");
        page(&root, 4);
        session.install(&mut renderer, load("retyped")).unwrap();
        page(&root, 7);
        session.install(&mut renderer, load("keyed")).unwrap();
        page(&root, 2);
        press(&mut session, &mut renderer, "Next page");
        session.install(&mut renderer, load("moved")).unwrap();
        page(&root, 3);
        session.install(&mut renderer, load("version")).unwrap();
        page(&root, 8);
        session.install(&mut renderer, load("rich")).unwrap();
        press(&mut session, &mut renderer, "Reset");
        session.install(&mut renderer, load("restyled")).unwrap();
        press(&mut session, &mut renderer, "Clear");
        session.install(&mut renderer, load("pages")).unwrap();
        press(&mut session, &mut renderer, "Open");
        press(&mut session, &mut renderer, "Back");
        assert!(button(&root, "Back").is_none());
        session.install(&mut renderer, load("collection")).unwrap();
        let has_row = |name: &str| {
            let mut found = false;
            visit(&root, &mut |v| {
                if let Some(label) = v.downcast_ref::<NSTextField>() {
                    found |= label.stringValue().to_string() == name;
                }
            });
            found
        };
        assert!(has_row("Row 0") && !has_row("Row 79"));
        press(&mut session, &mut renderer, "Append");
        assert!(has_row("Row 80") && !has_row("Row 0"));

        // Exercise text input, marked edits, toggles, sliders and scrolling via
        // the same Event -> guest -> renderer boundary with observable IDs.
        use rnkit_platform::Edit;
        use rnkit_renderer::{
            Kind, LevelSpec,
            commands::{Command, Commands},
        };
        let mut input = host::Session::default();
        let mut tree = Commands::default();
        input.install(&mut tree, load("rich")).unwrap();
        let find = |matches: fn(&Kind) -> bool| {
            tree.snapshot()
                .into_iter()
                .find_map(|c| match c {
                    Command::Create(key, _, kind, _) if matches(&kind) => tree.view(key),
                    _ => None,
                })
                .unwrap()
        };
        let field = find(|k| matches!(k, Kind::TextField(_)));
        let toggle = find(|k| matches!(k, Kind::Level(LevelSpec::Switch)));
        let slider = find(|k| matches!(k, Kind::Level(LevelSpec::Slider { .. })));
        let scroll = find(|k| matches!(k, Kind::Scroll(_)));
        input
            .event(&mut tree, Event::Edit(field, Edit::Composing))
            .unwrap();
        input
            .event(
                &mut tree,
                Event::Edit(field, Edit::Commit("안녕하세요".into())),
            )
            .unwrap();
        input.event(&mut tree, Event::Adjust(toggle, 1)).unwrap();
        input.event(&mut tree, Event::Adjust(slider, 42)).unwrap();
        input
            .event(&mut tree, Event::Scroll(scroll, 300, 300))
            .unwrap();
        let check =
            |t: &Commands| {
                assert!(t.snapshot().iter().any(
                    |c| matches!(c,Command::Text(_,value) if &**value=="안녕하세요 true 42 true")
                ))
            };
        check(&tree);
        input.install(&mut tree, load("restyled")).unwrap();
        input
            .window(
                &mut tree,
                rnkit_layout::WindowMetrics {
                    size: rnkit_layout::WindowSize {
                        width: 737.,
                        height: 520.,
                    },
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(
            tree.snapshot()
                .iter()
                .any(|c| matches!(c,Command::Text(_,value) if &**value=="Width 737"))
        );
        check(&tree);
        println!(
            "AppKit passed: rows and scroll, input and state handoff,  rich controls, style change, navigation push/pop,  checked keyed moves, version and type resets, preserved page, changed handler, added/removed button, rejected unsupported screen and ignored stale action"
        );
    });
}
