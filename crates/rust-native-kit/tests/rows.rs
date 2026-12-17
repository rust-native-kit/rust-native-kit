use rnkit_list::{Source, bind_row, unbind_row};
use rnkit_test::TestRenderer;
use rust_native::{Host, Kind, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[model]
struct Message {
    likes: u32,
}

#[derive(Default)]
struct Probe {
    builds: Cell<usize>,
    disposed: Cell<usize>,
    local: Cell<Option<State<u32>>>,
    temporary: Cell<Option<State<u32>>>,
    persisted: Cell<Option<State<u32>>>,
}

#[screen]
fn messages(log: Rc<Probe>) -> impl View {
    let first = model_by::<Message>(0u64);
    let selected = state(|| 0u64);
    let rows = list(0..100_000u64)
        .key(|n| *n)
        .row_height(72)
        .render(move |n| {
            log.builds.set(log.builds.get() + 1);
            let id = *n;
            let local = state(|| 0u32);
            let likes = model_by::<Message>(id).likes;
            let temporary = scoped_model_by::<Message>(("row", id)).likes;
            log.local.set(Some(local));
            log.persisted.set(Some(likes));
            log.temporary.set(Some(temporary));
            let observer = log.clone();
            on_dispose(move || observer.disposed.set(observer.disposed.get() + 1));
            row! {
                col!{
                    text(move||local.get().to_string()),
                    text(move||likes.get().to_string()),
                    text(move||selected.get().to_string()),
                },
                button("Pick").on_press(move||{local.inc();likes.inc();selected.set(id);}),
            }
        });
    col! {
        rows,
        text(move||first.likes.get().to_string()),
        text(move||selected.get().to_string()),
        button("Reset").on_press(move||{first.likes.set(0);selected.set(0);})
    }
}

type Tree = Rc<Host<TestRenderer>>;
fn host() -> Tree {
    Rc::new(Host::new(|_| TestRenderer::default()))
}
fn bind(token: u64, i: usize) -> (u64, Tree) {
    let view = host();
    let lease = bind_row(token, i, |row| {
        view.mount(row);
        let live = view.clone();
        Some(Box::new(move || live.close()))
    });
    assert_ne!(lease, 0);
    (lease, view)
}
fn labels(tree: &Tree) -> Vec<String> {
    tree.with_runtime(|ui| {
        ui.renderer()
            .labels()
            .into_iter()
            .map(String::from)
            .collect()
    })
}
fn press(tree: &Tree, name: &str) {
    tree.with_runtime(|ui| {
        let id = ui.renderer().buttons(name).next().unwrap();
        assert!(ui.press(id));
    })
}

#[test]
fn row_recycling_separates_local_state_from_keyed_and_screen_state() {
    let screen = host();
    let log = Rc::new(Probe::default());
    screen.mount(messages(log.clone()));
    let mount = screen.with_runtime(|ui| {
        ui.renderer_mut().take_changes();
        let Kind::Native(hook) = &ui.renderer().controls()[1].kind else {
            panic!()
        };
        hook.get::<Source>().unwrap().mount()
    });
    let token = mount.token();
    assert_eq!(log.builds.get(), 0);
    assert_eq!(bind_row(token, 100_000, |_| panic!()), 0);
    let (_, second) = bind(token, 1);
    let (slot, first) = bind(token, 0);
    let stale = first.with_runtime(|ui| ui.renderer().buttons("Pick").next().unwrap());
    let local = log.local.get().unwrap();
    let temporary = log.temporary.get().unwrap();
    let persistent = log.persisted.get().unwrap();
    second.with_runtime(|ui| ui.take_stats());
    press(&first, "Pick");
    assert_eq!(labels(&screen), ["1", "0"]);
    assert_eq!(second.with_runtime(|ui| ui.take_stats().writes), 0);
    press(&second, "Pick");
    assert_eq!(labels(&screen), ["1", "1"]);
    assert_eq!(labels(&first), ["1", "1", "1"]);
    unbind_row(token, slot);
    assert!(first.is_closed());
    assert!(!local.is_alive() && !temporary.is_alive());
    assert!(persistent.is_alive());
    assert_eq!(log.disposed.get(), 1);
    let (_, replacement) = bind(token, 0);
    unbind_row(token, slot);
    assert!(!replacement.with_runtime(|ui| ui.press(stale)));
    assert_eq!(labels(&replacement), ["0", "1", "1"]);
    press(&screen, "Reset");
    assert_eq!(labels(&replacement), ["0", "0", "0"]);
    assert_eq!(labels(&second), ["1", "1", "0"]);
    assert_eq!(log.builds.get(), 3);
    drop(mount);
    assert_eq!(log.disposed.get(), 3);
    assert!(second.is_closed() && replacement.is_closed());
    assert_eq!(bind_row(token, 0, |_| panic!()), 0);
    screen.close();
    assert!(!persistent.is_alive());
}

#[test]
fn default_height_applies_to_inserts_and_recycling_can_reenter_cleanup() {
    let rows = list(1..3u64)
        .key(|n| *n)
        .row_height(92)
        .render(|id| text(id.to_string()));
    let source = rows.source();
    let mut mount = source.mount();
    let token = mount.token();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let events = changes.clone();
    mount.listen(move |c| events.borrow_mut().push(c));
    let handle = rows.handle();
    handle.prepend([0]).unwrap();
    handle.append([3]).unwrap();
    assert_eq!(source.extent(), 368);
    assert!(matches!(
        changes.borrow()[0],
        rnkit_list::Change::Prepend { extent: 92, .. }
    ));
    let (first, tree) = bind(token, 0);
    let next = bind_row(token, 1, |_| {
        Some(Box::new(move || unbind_row(token, first)))
    });
    unbind_row(token, next);
    assert!(tree.is_closed());
    let invalid = list([0]).key(|n| *n).row_height(0).try_render(|_| "");
    assert!(matches!(invalid, Err(ListError::InvalidHeight)));
    let labels = list([1]).key(|n| *n).render(|_| "only text").source();
    let mount = labels.mount();
    assert_eq!(bind_row(mount.token(), 0, |_| panic!()), 0);
    assert_eq!(labels.text(0).as_deref(), Some("only text"));
}

#[screen]
fn mounted_count() -> impl View {
    let count = state(|| 0i32);
    col! {
        list(0..100_000u64).key(|n|*n).render(move|n|{
            on_appear(move||count.inc());
            on_dispose(move||count.dec());
            text(n.to_string())
        }),
        text(move||count.get().to_string())
    }
}

#[test]
fn row_lifecycle_updates_the_parent_without_accumulating_subscriptions() {
    let screen = host();
    screen.mount(mounted_count());
    let mount = screen.with_runtime(|ui| {
        let Kind::Native(hook) = &ui.renderer().controls()[1].kind else {
            panic!()
        };
        hook.get::<Source>().unwrap().mount()
    });
    for i in 0..100 {
        let (slot, cell) = bind(mount.token(), i * 900);
        assert_eq!(labels(&screen), ["1"]);
        unbind_row(mount.token(), slot);
        assert_eq!(labels(&screen), ["0"]);
        assert_eq!(
            cell.with_runtime(|ui| ui.live_counts()),
            rust_native::LiveCounts::default()
        );
    }
    assert_eq!(screen.with_runtime(|ui| ui.live_counts().subscriptions), 1);
}

#[test]
fn a_cycle_across_two_embedded_hosts_is_detected_in_the_parent_event() {
    #[screen]
    fn views(runs: Rc<Cell<u32>>) -> impl View {
        let first = state(|| 0);
        let second = state(|| 0);
        col! {
            list(0..2u64).key(|v|*v).render(move|n|{
                let (read,write)=if *n==0 {(first,second)}else{(second,first)};
                let runs=runs.clone();
                effect(move||{
                    let n=read.get();
                    // Keep this regression finite if the cycle detector fails.
                    if n>0 && n<=200{
                        runs.set(runs.get()+1);
                        write.set(n+1);
                    }
                });
                text(n.to_string())
            }),
            button("Start").on_press(move||first.set(1))
        }
    }
    let screen = host();
    let runs = Rc::new(Cell::new(0));
    screen.mount(views(runs.clone()));
    let mount = screen.with_runtime(|ui| {
        let Kind::Native(hook) = &ui.renderer().controls()[1].kind else {
            panic!()
        };
        hook.get::<Source>().unwrap().mount()
    });
    let (a, _) = bind(mount.token(), 0);
    let (b, _) = bind(mount.token(), 1);
    let problem =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| press(&screen, "Start")));
    unbind_row(mount.token(), a);
    unbind_row(mount.token(), b);
    screen.close();
    let message = problem
        .expect_err("missed cross-host cycle")
        .downcast::<String>()
        .unwrap();
    assert!(
        message.contains("reactive cycle") && message.contains("rows.rs"),
        "{message}"
    );
    assert!(runs.get() <= 128);
}
