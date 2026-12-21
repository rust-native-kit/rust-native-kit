#![cfg(all(feature = "live", debug_assertions))]
use rnkit_inspect_protocol::{Call, Fault, Params, Probe, Report, Stage, VERSION};
use rnkit_test::TestRenderer;
use rust_native::{Runtime, prelude::*};

#[component]
fn counter_cell() -> impl View {
    let value = state(|| 0_u32);
    row! {
        text(move||value.get().to_string()),
        button("private-label").on_press(move||{value.inc();value.inc();}),
        button("no-change").on_press(move||value.set(value.get())),
    }
}
#[screen]
fn board() -> impl View {
    let secret = state(|| String::from("private-user-value"));
    col! {counter_cell(),counter_cell(),counter_cell(),text_field().placeholder("private-hint").value(secret)}
}
fn session() -> Params {
    let Report::Session { run, .. } = request("session.open", Params::default()).unwrap() else {
        panic!()
    };
    Params {
        run: Some(run),
        ..Default::default()
    }
}
fn request(method: &str, params: Params) -> Result<Report, Fault> {
    let call = Call::new(4, method, params);
    let probe = Probe {
        version: VERSION,
        build: "fixture".to_owned(),
        sequence: 2,
        call,
    };
    let answer = rnkit_inspect::handle(probe, "fixture");
    let json = answer.reply.encode();
    assert!(
        !json.contains("private-") && !json.contains("/Users/") && !json.contains("C:\\\\"),
        "{json}"
    );
    match answer.reply.result {
        Some(value) => Ok(value),
        None => Err(answer.reply.error.unwrap()),
    }
}

#[test]
fn second_instance_explains_updates_coalescing_and_skipped_writes() {
    let mut app = Runtime::new(TestRenderer::default());
    app.mount(board());
    let p = session();
    let w = Params {
        window: Some(app.window().number()),
        ..p.clone()
    };
    let Report::Tree { nodes, .. } = request("tree.snapshot", w.clone()).unwrap() else {
        panic!()
    };
    let parts = nodes
        .iter()
        .filter(|n| {
            n.component
                .as_deref()
                .is_some_and(|s| s.ends_with("::counter_cell"))
        })
        .collect::<Vec<_>>();
    assert_eq!(parts.len(), 3);
    assert_eq!(nodes.iter().filter(|n| n.parent.is_none()).count(), 1);
    let col = nodes.iter().find(|n| n.kind == "col").unwrap();
    assert_eq!(col.parent, Some(col.scope));
    assert_eq!(col.control_parent, None);
    for part in &parts {
        assert_eq!(part.parent, Some(col.id));
        let row = nodes
            .iter()
            .find(|n| n.kind == "row" && n.scope == part.id)
            .unwrap();
        assert_eq!(row.parent, Some(part.id));
        assert_eq!(row.control_parent, Some(col.id));
    }
    let current = nodes
        .iter()
        .find(|n| n.kind == "text" && n.scope == parts[1].id)
        .unwrap();
    let v = Params {
        view: Some(current.id),
        ..w.clone()
    };
    let Report::View { owner, .. } = request("view.inspect", v.clone()).unwrap() else {
        panic!()
    };
    assert_eq!(owner.as_ref(), Some(parts[1]));
    let Report::Dependencies { bindings, .. } = request("state.dependencies", v).unwrap() else {
        panic!()
    };
    assert_eq!(bindings.len(), 1);
    assert_eq!(bindings[0].property, "text");
    assert_eq!(bindings[0].dependencies, 1);
    let state = u64::from_str_radix(&bindings[0].reads[0].state, 16).unwrap();
    request("profile.start", p.clone()).unwrap();
    let middle = app.renderer().buttons("private-label").nth(1).unwrap();
    app.take_stats();
    assert!(app.press(middle));
    assert_eq!(app.renderer().labels(), ["0", "2", "0"]);
    let stats = app.take_stats();
    let Report::Trace {
        events,
        gap,
        profile,
        ..
    } = request("trace.since", p.clone()).unwrap()
    else {
        panic!()
    };
    assert_eq!(gap, None);
    let counts = profile.counts;
    assert_eq!(
        (
            counts.inputs,
            counts.writes,
            counts.scheduled,
            counts.coalesced
        ),
        (1, 2, 1, 1)
    );
    assert_eq!(
        (counts.calculations, counts.applied, counts.unchanged),
        (1, 1, 0)
    );
    assert_eq!((counts.builds, counts.created, counts.removed), (0, 0, 0));
    assert_eq!(counts.calculations, stats.calculations as u64);
    assert_eq!(counts.applied, stats.writes as u64);
    assert!(events.iter().all(|e| e.action == events[0].seq));
    assert_eq!(events[0].view, Some(middle.generation()));
    let applied = events.iter().find(|e| e.stage == Stage::Apply).unwrap();
    assert_eq!(applied.view, Some(current.id));
    assert_eq!(applied.binding, Some(bindings[0].id));
    for e in events
        .iter()
        .filter(|e| matches!(e.stage, Stage::Write | Stage::Schedule | Stage::Coalesce))
    {
        assert_eq!(e.state, Some(state));
    }
    let same = app.renderer().buttons("no-change").nth(1).unwrap();
    assert!(app.press(same));
    let Report::Stopped { profile } = request("profile.stop", p.clone()).unwrap() else {
        panic!()
    };
    assert_eq!(profile.counts.unchanged, 1);
    assert_eq!(profile.counts.applied, 1);
    assert!(app.press(middle));
    let Report::Trace { profile: after, .. } = request("trace.since", p).unwrap() else {
        panic!()
    };
    assert_eq!(after, profile);
}

#[test]
fn remount_invalidates_handles_pages_and_new_runs() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(board());
    let p = session();
    let base = Params {
        window: Some(ui.window().number()),
        ..p.clone()
    };
    let Report::Tree {
        revision,
        nodes,
        next,
        ..
    } = request(
        "tree.snapshot",
        Params {
            limit: Some(2),
            ..base.clone()
        },
    )
    .unwrap()
    else {
        panic!()
    };
    assert_eq!(next, Some(nodes[1].id));
    let page = Params {
        limit: Some(3),
        after: next,
        revision: Some(revision),
        ..base.clone()
    };
    let Report::Tree { nodes: more, .. } = request("tree.snapshot", page.clone()).unwrap() else {
        panic!()
    };
    assert_eq!(more.len(), 3);
    assert!(more[0].id > nodes[1].id);
    ui.mount(board());
    assert_eq!(request("tree.snapshot", page), Err(Fault::stale_tree()));
    assert_eq!(
        request(
            "view.inspect",
            Params {
                view: Some(nodes[1].id),
                ..base.clone()
            }
        ),
        Err(Fault::stale_view())
    );
    assert_eq!(
        request(
            "window.list",
            Params {
                run: Some("other".into()),
                ..Default::default()
            }
        ),
        Err(Fault::stale_run())
    );
    ui.unmount();
    assert_eq!(request("tree.snapshot", base), Err(Fault::stale_window()));
    let Report::Windows { windows, .. } = request("window.list", p).unwrap() else {
        panic!()
    };
    assert!(windows.is_empty());
}
#[test]
fn ring_overflow_and_unavailable_time_are_explicit() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(board());
    let p = session();
    let Report::Started { profile } = request(
        "profile.start",
        Params {
            capacity: Some(3),
            ..p.clone()
        },
    )
    .unwrap() else {
        panic!()
    };
    let id = ui.renderer().buttons("private-label").next().unwrap();
    ui.press(id);
    let Report::Trace {
        profile: after,
        gap,
        events,
        next,
    } = request(
        "trace.since",
        Params {
            limit: Some(1),
            after: Some(profile.since),
            ..p.clone()
        },
    )
    .unwrap()
    else {
        panic!()
    };
    assert!(after.dropped > 0);
    assert_eq!(gap, Some(after.dropped));
    assert_eq!(next, Some(events[0].seq));
    let Report::Trace { gap, events, .. } = request(
        "trace.since",
        Params {
            after: next,
            ..p.clone()
        },
    )
    .unwrap() else {
        panic!()
    };
    assert_eq!(gap, None);
    assert_eq!(events.len(), 2);
    request("profile.stop", p.clone()).unwrap();
    request(
        "profile.start",
        Params {
            duration_ms: Some(1),
            ..p.clone()
        },
    )
    .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(3));
    ui.press(id);
    let Report::Trace {
        profile, events, ..
    } = request("trace.since", p).unwrap()
    else {
        panic!()
    };
    assert!(!profile.active);
    assert!(events.is_empty());
}

#[test]
fn a_component_explains_derived_edges_cleanup_and_the_real_native_write_count() {
    #[derive(Clone, Copy)]
    struct ReportModel {
        value: State<i32>,
        doubled: Memo<i32>,
    }
    impl Model for ReportModel {
        fn create() -> Self {
            let value = state(|| 0);
            let doubled = memo(move || value.get() * 2);
            Self { value, doubled }
        }
    }
    #[component]
    fn row_item() -> impl View {
        let model = scoped_model_by::<ReportModel>(9);
        effect(move || {
            let _ = model.doubled.get();
        });
        col! {
            text(move||format!("private-{}",model.doubled.get())),
            button("+").on_press(move||model.value.inc())
        }
    }
    #[screen]
    fn scene() -> impl View {
        let remaining = state(|| 2);
        col! {
            button("remove").on_press(move||remaining.dec()),
            when(move||remaining.get()>1,row_item),
            when(move||remaining.get()>0,row_item)
        }
    }
    let mut ui = Runtime::new(TestRenderer::default());
    let root = ui.mount(scene());
    let params = session();
    let win = Params {
        window: Some(ui.window().number()),
        ..params.clone()
    };
    let dependencies = |view| {
        let Report::Dependencies { bindings, .. } = request(
            "state.dependencies",
            Params {
                view: Some(view),
                ..win.clone()
            },
        )
        .unwrap() else {
            panic!()
        };
        bindings
    };
    let bindings = dependencies(root.generation());
    assert_eq!(bindings.len(), 1);
    assert_eq!(bindings[0].property, "derived");
    let result = bindings[0].output.clone().unwrap();
    let remove = ui.renderer().buttons("remove").next().unwrap();
    ui.press(remove);
    assert_eq!(dependencies(root.generation()), bindings);
    let Report::Tree { nodes, .. } = request("tree.snapshot", win.clone()).unwrap() else {
        panic!()
    };
    let item = nodes
        .iter()
        .find(|n| {
            n.component
                .as_ref()
                .is_some_and(|s| s.ends_with("::row_item"))
        })
        .unwrap();
    let effect = dependencies(item.id);
    assert_eq!(effect.len(), 1);
    assert_eq!(effect[0].property, "effect");
    assert_eq!(effect[0].reads[0].state, result);
    let label = nodes.iter().find(|n| n.kind == "text").unwrap();
    assert_eq!(dependencies(label.id)[0].reads[0].state, result);
    request("profile.start", params.clone()).unwrap();
    let increment = ui.renderer().buttons("+").next().unwrap();
    ui.press(increment);
    let Report::Stopped { profile } = request("profile.stop", params).unwrap() else {
        panic!()
    };
    assert_eq!(profile.counts.calculations, 3);
    assert_eq!(profile.counts.applied, 1);
    ui.press(remove);
    assert!(dependencies(root.generation()).is_empty());
    assert_eq!(ui.live_counts().subscriptions, 2);
}

/// A tool reads what the screen shows, and presses like a person does.
#[test]
fn the_screen_tells_its_texts_colors_and_places() {
    use rnkit_platform::{EventSink, screen};
    use std::{cell::RefCell, rc::Rc};

    struct Host(Rc<RefCell<Vec<u64>>>);
    impl screen::Window for Host {
        fn size(&self) -> [f32; 2] {
            [390., 800.]
        }
        fn frame(&self, view: u64) -> Option<[f32; 4]> {
            Some([view as f32, 10., 100., 44.04])
        }
        fn picture(&self, deliver: screen::Deliver) {
            deliver(Some(screen::Picture {
                format: "png",
                bytes: b"picture".to_vec(),
            }))
        }
        fn events(&self) -> EventSink {
            let presses = self.0.clone();
            EventSink::new(move |event| {
                if let rnkit_platform::Event::Press(id) = event {
                    presses.borrow_mut().push(id.generation());
                }
            })
        }
    }
    #[screen]
    fn page() -> impl View {
        let saved = state(|| false);
        button(row! { text(move || if saved.get() { "Saved" } else { "Save" }) }.gap(8))
            .background(Color::rgb(1, 2, 3))
            .foreground(Color::WHITE)
            .radius(12)
            .padding_x(20)
            .padding_y(10)
            .on_press(move || saved.set(true))
    }
    let mut app = Runtime::new(TestRenderer::default());
    app.mount(page());
    let window = app.window().number();
    let presses = Rc::default();
    let shown = screen::show(window, Host(Rc::clone(&presses)));
    let p = Params {
        window: Some(window),
        ..session()
    };
    let read = || {
        let Report::Screen { parts, width, .. } = request("screen.read", p.clone()).unwrap() else {
            panic!()
        };
        assert_eq!(width, 390.);
        parts
    };
    let parts = read();
    let find = |kind: &str| parts.iter().find(|part| part.node.kind == kind).unwrap();
    let button = find("pressable").node.id;
    assert_eq!(find("pressable").rect.unwrap()[3], 44.);
    assert_eq!(find("pressable").look.text.as_deref(), Some("Save"));
    let surface = &find("stack").look;
    assert_eq!(surface.background, Some(0x010203));
    assert_eq!(
        (surface.radius, surface.padding),
        (12, Some([10, 20, 10, 20]))
    );
    assert_eq!(find("row").look.gap, 8);
    assert_eq!(find("text").look.foreground, Some(0xffffff));
    // The first binding belongs to the color, which no state changes here.
    let reads = |part: &rnkit_inspect_protocol::Part| {
        part.bindings.iter().map(|b| b.reads.len()).sum::<usize>()
    };
    assert_eq!(reads(find("text")), 1);

    let one = Params {
        view: Some(button),
        ..p.clone()
    };
    assert_eq!(
        request("input.press", one.clone()).unwrap(),
        Report::Pressed {}
    );
    assert_eq!(*presses.borrow(), [button]);
    let buttons = app.renderer().buttons("Save").next().unwrap();
    app.press(buttons);
    let after = read();
    assert!(
        after
            .iter()
            .any(|part| part.look.text.as_deref() == Some("Saved"))
    );

    let Report::Image { data, format, .. } = request("screen.image", p.clone()).unwrap() else {
        panic!()
    };
    assert_eq!((format.as_str(), data.as_str()), ("png", "cGljdHVyZQ=="));
    drop(shown);
    assert_eq!(
        request("screen.image", p).unwrap_err().message,
        "STALE_WINDOW"
    );
}

#[test]
#[cfg(feature = "network")]
fn network_read_is_scoped_bounded_and_body_free() {
    use rnkit_network::{NetworkSpan, Operation, Outcome, Protocol};
    let mut params = session();
    NetworkSpan::new(Protocol::Http, Operation::Post)
        .label("https://somewhere/SECRET")
        .finish(Outcome::Rejected, Some(403));
    let Report::Network { page } = request("network.since", params.clone()).unwrap() else {
        panic!()
    };
    assert!(
        page.events
            .iter()
            .any(|e| e.status == Some(403) && e.label.is_none())
    );
    params.limit = Some(0);
    assert!(request("network.since", params.clone()).is_err());
    params.limit = None;
    params.run = Some("expired".into());
    assert!(request("network.since", params).is_err());
}
