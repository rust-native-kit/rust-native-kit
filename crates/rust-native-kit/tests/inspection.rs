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
        doubled: Derived<i32>,
    }
    impl Model for ReportModel {
        fn create() -> Self {
            let value = state(|| 0);
            let doubled = derived(move || value.get() * 2);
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
