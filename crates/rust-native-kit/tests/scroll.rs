use rnkit_test::{Change, TestRenderer};
use rust_native::{
    Axis, Command, Connections, Kind, LiveCounts, Runtime, ScrollTarget, encode, prelude::*,
};
use std::{cell::Cell, rc::Rc};

#[test]
fn plain_viewport_has_no_subscriptions_or_implicit_state() {
    let mut ui = Runtime::new(TestRenderer::default());
    let plain = scroll_view(text("All")).web(|_| panic!("browser hook ran on a native target"));
    ui.mount(plain);
    let controls = ui.renderer().controls();
    let Kind::Scroll(spec) = &controls[0].kind else {
        panic!()
    };
    assert_eq!(spec.axis, Axis::Vertical);
    assert!(spec.indicators && !spec.observe);
    assert_eq!(controls[1].parent, Some(controls[0].id));
    let id = controls[0].id;
    let counts = ui.live_counts();
    assert_eq!(
        (counts.states, counts.bindings, counts.subscriptions),
        (0, 0, 0)
    );
    assert!(!ui.scrolled(id, 20, 30));
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[test]
fn overscroll_duplicate_reports_and_zero_travel_do_not_repeat_edge_actions() {
    let mut ui = Runtime::new(TestRenderer::default());
    let changes = Rc::new(Cell::new(0));
    let log = changes.clone();
    let starts = Rc::new(Cell::new(0));
    let start = starts.clone();
    let ends = Rc::new(Cell::new(0));
    let end = ends.clone();
    ui.mount(
        scroll_view(text("Notes"))
            .on_scroll(move |m| {
                assert!(m.offset <= m.max_offset);
                assert!((0.0..=1.0).contains(&m.progress()));
                if m.max_offset == 0 {
                    assert_eq!(m.progress(), 0.);
                }
                log.set(log.get() + 1);
            })
            .on_reach_start(move || start.set(start.get() + 1))
            .on_reach_end(move || end.set(end.get() + 1)),
    );
    let id = ui.renderer().controls()[0].id;
    for (offset, max) in [
        (0, 0),
        (0, 50),
        (25, 50),
        (50, 50),
        (60, 50),
        (80, 80),
        (40, 80),
        (80, 80),
        (0, 80),
        (0, 80),
    ] {
        assert!(ui.scrolled(id, offset, max));
    }
    assert_eq!((changes.get(), starts.get(), ends.get()), (8, 1, 2));
    ui.unmount();
    assert!(!ui.scrolled(id, 1, 20));
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[screen]
fn jump(saved: Rc<Cell<Option<ScrollHandle>>>) -> impl View {
    let count = state(|| 0_u32);
    let pane = scroll_view(text(move || count.get().to_string())).on_scroll(|_| {});
    let handle = pane.handle();
    saved.set(Some(pane.handle()));
    col! {pane, button("Jump").on_press(move || {
        handle.scroll_to(12);
        handle.scroll_to_end();
        count.inc();
    })}
}

#[test]
fn handle_coalesces_moves_after_content_and_survives_repeated_destinations() {
    let saved = Rc::new(Cell::new(None));
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(jump(saved.clone()));
    let nodes = ui.renderer().controls();
    let (pane, label, button) = (nodes[1].id, nodes[2].id, nodes[3].id);
    ui.renderer_mut().take_changes();
    for n in 1..=2 {
        assert!(ui.scrolled(pane, 10, 100));
        assert!(ui.press(button));
        assert_eq!(
            ui.renderer_mut().take_changes(),
            [
                Change::Text(label, n.to_string()),
                Change::Scroll(pane, ScrollTarget::End)
            ]
        );
    }
    let handle = saved.get().unwrap();
    handle.scroll_to_start();
    ui.flush();
    assert_eq!(
        ui.renderer_mut().take_changes(),
        [Change::Scroll(pane, ScrollTarget::Offset(0))]
    );
    ui.unmount();
    assert_eq!(
        ui.renderer_mut()
            .take_changes()
            .iter()
            .filter(|change| matches!(change, Change::Remove(_)))
            .count(),
        4
    );
    handle.scroll_to(200);
    ui.flush();
    assert!(ui.renderer_mut().take_changes().is_empty());
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[test]
fn native_flags_and_reconnect_keep_the_actual_position_of_unobserved_views() {
    let hosts = Connections::default();
    let (first, ops) = hosts.open(
        scroll_view(text("Bar"))
            .viewport(200, 42)
            .horizontal()
            .indicators(false)
            .macos(|s| s.elasticity(false))
            .ios(|s| {
                s.bounces(false)
                    .directional_lock(false)
                    .delays_content_touches(false)
                    .can_cancel_content_touches(false)
            })
            .android(|s| {
                s.over_scroll_mode(OverScrollMode::Never)
                    .nested_scrolling(true)
            })
            .windows(|s| s.chaining(false)),
    );
    let Command::Create(id, _, Kind::Scroll(spec), layout) = ops[0] else {
        panic!()
    };
    assert_eq!((layout.min_width, layout.min_height), (200, 42));
    assert!(!spec.ios.delays_content_touches && !spec.ios.can_cancel_content_touches);
    assert!(!spec.ios.bounces && !spec.ios.directional_lock && !spec.macos.elasticity);
    let bytes = encode(&ops);
    assert_eq!(bytes[0], 12);
    assert_eq!(&bytes[21..23], &[1 | 8 | 96, 0]);
    assert!(!hosts.save_scroll(first, id + 1, 1));
    assert!(hosts.save_scroll(first, id, 100));
    assert!(hosts.save_scroll(first, id, 65));
    let (second, restored) = hosts.reconnect(first).unwrap();
    let (last, tree) = restored.split_last().unwrap();
    assert_eq!(ops, tree);
    assert_eq!(last, &Command::Scroll(id, ScrollTarget::Offset(65)));
    assert!(!hosts.save_scroll(first, id, 5));
    assert!(hosts.scrolled(first, id, 1, 5).is_none());
    assert!(hosts.close(second));
    let request = encode(&[Command::Scroll(id, ScrollTarget::End)]);
    assert_eq!(request[0], 13);
    assert_eq!(&request[9..], &(-1_i64).to_le_bytes());
}

#[screen]
fn feed(loads: Rc<Cell<u32>>) -> impl View {
    let loading = state(|| false);
    col! {
        scroll_view(text("News")).refresh(
            move || loading.get(),
            move || {
                loads.set(loads.get() + 1);
                loading.set(true);
            },
        ),
        button("Done").on_press(move || loading.set(false)),
    }
}

#[test]
fn a_pull_loads_again_and_the_view_shows_work_until_the_app_says_done() {
    use rust_native::PULLED;
    let loads = Rc::new(Cell::new(0));
    let ports = Connections::default();
    let (key, tree) = ports.open(feed(loads.clone()));
    let shows = |commands: &[Command]| -> Vec<(u64, bool)> {
        commands
            .iter()
            .filter_map(|op| match op {
                Command::Refreshing(id, on) => Some((*id, *on)),
                _ => None,
            })
            .collect()
    };
    let pane = tree
        .iter()
        .find_map(|op| match op {
            Command::Create(id, _, Kind::Scroll(spec), _) => {
                // A view that can be pulled tells the app about it.
                assert!(spec.observe);
                Some(*id)
            }
            _ => None,
        })
        .unwrap();
    let done = tree
        .iter()
        .find_map(|op| match op {
            Command::Create(id, _, Kind::Button, _) => Some(*id),
            _ => None,
        })
        .unwrap();
    // The view can be pulled from the start and shows no work yet.
    assert_eq!(shows(&tree), [(pane, false)]);
    // A position does not load anything.
    ports.scrolled(key, pane, 0, 40);
    assert_eq!(loads.get(), 0);
    let pulled = ports.scrolled(key, pane, PULLED, PULLED).unwrap();
    assert_eq!(loads.get(), 1);
    assert_eq!(shows(&pulled), [(pane, true)]);
    let ended = ports.press(key, done).unwrap();
    assert_eq!(shows(&ended), [(pane, false)]);
    // Opcode 36 carries one byte.
    let bytes = encode(&[Command::Refreshing(pane, true)]);
    assert_eq!(bytes.last(), Some(&1));
}

#[screen]
fn inbox(loads: Rc<Cell<u32>>) -> impl View {
    let loading = state(|| false);
    list(0..5u64)
        .key(|id| *id)
        .render(|id| format!("Mail {id}"))
        .refresh(
            move || loading.get(),
            move || {
                loads.set(loads.get() + 1);
                loading.set(true);
            },
        )
}

#[test]
fn a_list_can_be_pulled_and_shows_work_while_it_loads() {
    use rust_native::Refreshing;
    let loads = Rc::new(Cell::new(0));
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(inbox(loads.clone()));
    let showing = |ui: &Runtime<TestRenderer>| {
        ui.renderer().controls()[0]
            .hooks
            .iter()
            .find_map(|hook| hook.get::<Refreshing>().map(|shown| shown.0))
    };
    let Kind::Native(create) = &ui.renderer().controls()[0].kind else {
        panic!("a list is a view of the platform")
    };
    let source = create.get::<rnkit_list::Source>().unwrap().clone();
    assert!(source.can_pull());
    assert_eq!(showing(&ui), Some(false));
    // The platform tells of the pull from its own gesture.
    source.pull();
    ui.flush();
    assert_eq!(loads.get(), 1);
    assert_eq!(showing(&ui), Some(true));
    // A list without `.refresh` cannot be pulled.
    let plain = list(0..2u64).key(|id| *id).render(|id| format!("{id}"));
    assert!(!plain.source().can_pull());
}

thread_local! {
    static CHOSEN: Cell<Option<State<u32>>> = const { Cell::new(None) };
}

#[screen]
fn rows() -> impl View {
    let chosen = state(|| 0);
    CHOSEN.set(Some(chosen));
    scroll_view(col! {
        view().size(1).scroll_to_start_on(move || chosen.get() / 10),
        view().size(2).reveal(move || chosen.get() == 1),
        view().size(3).hold_scroll(move || chosen.get() == 2),
    })
}

#[test]
fn a_view_asks_the_scroll_view_around_it_only_when_something_changes() {
    use rust_native::Around::{Rest, Show, Start, Still};
    let host = Connections::default();
    let (key, first) = host.open(rows());
    let asks = |commands: &[Command]| {
        let ask = |command: &Command| match command {
            Command::Around(id, ask) => Some((*id, *ask)),
            _ => None,
        };
        commands.iter().filter_map(ask).collect::<Vec<_>>()
    };
    let start = asks(&first);
    let [top, row, held] = [start[0].0, start[1].0, start[2].0];
    assert_eq!(start, [(top, Start), (row, Rest), (held, Rest)]);
    let chosen = CHOSEN.get().unwrap();
    let next = |value| {
        chosen.set(value);
        asks(&host.flush(key).unwrap())
    };
    assert_eq!(next(1), [(row, Show)]);
    assert_eq!(next(2), [(row, Rest), (held, Still)]);
    assert_eq!(next(3), [(held, Rest)]);
    assert_eq!(next(4), []);
    assert_eq!(next(10), [(top, Start)]);
}
