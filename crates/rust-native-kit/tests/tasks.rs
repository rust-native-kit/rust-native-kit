#![cfg(not(target_arch = "wasm32"))]
use rnkit_test::TestRenderer;
use rust_native::dispatch;
use rust_native::{Runtime, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    thread,
    time::{Duration, Instant},
};

fn install() {
    let ui = thread::current();
    dispatch::install(move || {
        ui.unpark();
        true
    });
}
fn spin(mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done() {
        dispatch::drain();
        if done() {
            break;
        }
        assert!(Instant::now() < deadline, "UI task stalled");
        thread::park_timeout(Duration::from_millis(8));
    }
}
fn tap(ui: &mut Runtime<TestRenderer>, title: &str) {
    let id = ui.renderer().buttons(title).next().unwrap();
    assert!(ui.press(id));
}
type Results = Rc<RefCell<Vec<Task>>>;
#[screen]
fn example(tasks: Results) -> impl View {
    let thread = thread::current().id();
    let count = state(|| 0);
    let show = state(|| true);
    let see = tasks.clone();
    on_appear(move || {
        see.borrow_mut().push(task(async move {
            sleep(Duration::from_millis(1)).await;
            assert_eq!(thread::current().id(), thread);
            count.inc();
        }));
    });
    let actions = tasks.clone();
    col! {
        text(move||count.get().to_string()),
        button("go").on_press(move||{
            let queue=actions.clone();
            actions.borrow_mut().push(task(async move{
                let n=compute(move|v:i32|{assert_ne!(thread::current().id(),thread);v*2},10).await.unwrap();
                assert_eq!(thread::current().id(),thread);
                count.set(n);
                queue.borrow_mut().push(task(async move{count.inc()}));
            }));
        }),
        button("remove").on_press(move||show.set(false)),
        when(move||show.get(),move||{
            let copy=tasks.clone();
            button("pending").on_press(move||{
                copy.borrow_mut().push(task(async move{std::future::pending::<()>().await}));
            })
        }),
    }
}
#[test]
fn a_local_future_resumes_on_its_ui_and_inherits_the_event_owner() {
    install();
    let results = Results::default();
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(example(results.clone()));
    assert_eq!(ui.renderer().labels(), ["0"]);
    spin(|| results.borrow()[0].is_finished());
    ui.flush();
    assert_eq!(ui.renderer().labels(), ["1"]);
    tap(&mut ui, "go");
    spin(|| results.borrow().len() == 3 && results.borrow().iter().all(Task::is_finished));
    ui.flush();
    assert_eq!(ui.renderer().labels(), ["21"]);
    tap(&mut ui, "pending");
    dispatch::drain();
    assert_eq!(results.borrow()[3].status(), TaskStatus::Pending);
    tap(&mut ui, "remove");
    assert_eq!(results.borrow()[3].status(), TaskStatus::Cancelled);
    assert_eq!(results.borrow()[1].status(), TaskStatus::Completed);
}

#[screen]
fn replace(request: Rc<RefCell<Option<Latest>>>, fail: Rc<Cell<bool>>) -> impl View {
    request.replace(Some(latest()));
    task(async { Err::<(), _>("offline") }).on_error(move |s| fail.set(s == "offline"));
    text("done")
}
#[test]
fn repeated_search_supersedes_a_queued_answer_and_future_requests_stop_after_dispose() {
    install();
    let slot: Rc<RefCell<Option<Latest>>> = Rc::default();
    let error = Rc::new(Cell::new(false));
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(replace(slot.clone(), error.clone()));
    let search = slot.borrow_mut().take().unwrap();
    let answer = Rc::new(Cell::new(0));
    let first = answer.clone();
    let old = search.run(async move { first.set(1) });
    let second = answer.clone();
    let active = search.run(async move { second.set(2) });
    spin(|| active.is_finished() && error.get());
    assert_eq!(old.status(), TaskStatus::Cancelled);
    assert_eq!(answer.get(), 2);
    ui.unmount();
    let dead = search.run(async {});
    assert_eq!(dead.status(), TaskStatus::Cancelled);
}
