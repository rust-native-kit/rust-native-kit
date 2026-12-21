#![cfg(not(target_arch = "wasm32"))]
use rnkit_test::TestRenderer;
use rust_native::{Runtime, dispatch, prelude::*};
use std::{
    cell::{Cell, RefCell},
    future::poll_fn,
    rc::Rc,
    task::{Poll, Waker},
};

type Ui = Runtime<TestRenderer>;
fn runtime() -> Ui {
    dispatch::install(|| true);
    Ui::new(TestRenderer::default())
}
fn deliver(ui: &mut Ui) {
    for _ in 0..3 {
        dispatch::drain();
        ui.flush();
    }
}
#[derive(Default, Clone)]
struct Reply(Rc<RefCell<Answer>>);
#[derive(Default)]
struct Answer {
    waker: Option<Waker>,
    value: Option<Result<String, u32>>,
}
impl Reply {
    async fn receive(self) -> Result<String, u32> {
        poll_fn(|cx| {
            let mut inner = self.0.borrow_mut();
            if let Some(value) = inner.value.take() {
                return Poll::Ready(value);
            }
            inner.waker = Some(cx.waker().clone());
            Poll::Pending
        })
        .await
    }
    fn send(&self, value: Result<String, u32>) {
        let wake = {
            let mut inner = self.0.borrow_mut();
            inner.value = Some(value);
            inner.waker.take().expect("request was polled")
        };
        wake.wake();
    }
}
type Request = Resource<String, String, u32>;
type Requests = Rc<RefCell<Vec<(String, Reply)>>>;
type Search = Rc<Cell<Option<(State<String>, Request)>>>;

#[screen]
fn search(output: Search, requests: Requests) -> impl View {
    let query = state(|| "one".to_owned());
    let result = resource(
        move || query.with(|q| q.trim().to_owned()),
        move |q| {
            let r = Reply::default();
            requests.borrow_mut().push((q, r.clone()));
            r.receive()
        },
    );
    output.set(Some((query, result)));
    text(move || {
        result.with(|state| match state {
            AsyncState::Ready(s) => s.clone(),
            AsyncState::Failed(n) => format!("error {n}"),
            AsyncState::Pending => "loading".to_owned(),
            AsyncState::Idle => "idle".to_owned(),
            AsyncState::Interrupted(e) => panic!("{e}"),
        })
    })
}
#[test]
fn equal_keys_are_shared_a_stale_response_cannot_win_and_retry_coalesces() {
    let requests = Requests::default();
    let output = Search::default();
    let mut ui = runtime();
    ui.mount(search(output.clone(), requests.clone()));
    let (text, result) = output.get().unwrap();
    assert_eq!(ui.renderer().labels(), ["loading"]);
    assert!(requests.borrow().is_empty());
    deliver(&mut ui);
    assert_eq!(requests.borrow().len(), 1);
    text.set("one ".into());
    ui.flush();
    deliver(&mut ui);
    assert_eq!(requests.borrow().len(), 1);
    text.set("two".into());
    text.set("three".into());
    ui.flush();
    deliver(&mut ui);
    assert_eq!(requests.borrow().len(), 2);
    assert_eq!(requests.borrow()[1].0, "three");
    requests.borrow()[1].1.send(Ok("new".to_owned()));
    deliver(&mut ui);
    assert_eq!(ui.renderer().labels(), ["new"]);
    requests.borrow()[0].1.send(Ok("obsolete".to_owned()));
    deliver(&mut ui);
    assert_eq!(ui.renderer().labels(), ["new"]);
    result.reload();
    result.reload();
    ui.flush();
    deliver(&mut ui);
    assert_eq!(requests.borrow().len(), 3);
    assert!(result.is_pending());
    requests.borrow()[2].1.send(Err(404));
    deliver(&mut ui);
    assert_eq!(result.get(), AsyncState::Failed(404));
    assert_eq!(ui.renderer().labels(), ["error 404"]);
    assert!(!result.cancel());
    result.reload();
    ui.flush();
    deliver(&mut ui);
    assert!(result.cancel());
    requests.borrow()[3].1.send(Ok("cancelled".into()));
    deliver(&mut ui);
    assert_eq!(ui.renderer().labels(), ["idle"]);
    result.reload();
    ui.flush();
    deliver(&mut ui);
    ui.unmount();
    assert!(!result.is_alive());
    result.reload();
    requests.borrow()[4].1.send(Ok("removed".into()));
    deliver(&mut ui);
    assert_eq!(ui.live_counts(), Default::default());
}

#[test]
fn replacing_a_pending_action_ignores_even_an_already_queued_reply() {
    type Action = AsyncAction<Reply, String, u32>;
    #[screen]
    fn form(slot: Rc<Cell<Option<Action>>>) -> impl View {
        let save = async_action(Reply::receive);
        slot.set(Some(save));
        button("save").enabled(move || !save.is_pending())
    }
    let slot = Rc::new(Cell::new(None));
    let mut ui = runtime();
    ui.mount(form(slot.clone()));
    let save = slot.get().unwrap();
    assert_eq!(save.get(), AsyncState::Idle);
    let a = Reply::default();
    let b = Reply::default();
    assert!(save.run(a.clone()));
    assert!(!save.run(b.clone()));
    deliver(&mut ui);
    a.send(Ok("old".into()));
    assert!(save.restart(b.clone()));
    deliver(&mut ui);
    assert!(save.is_pending());
    b.send(Ok("latest".into()));
    deliver(&mut ui);
    assert_eq!(save.get(), AsyncState::Ready("latest".into()));
    ui.unmount();
    assert!(!save.is_alive());
    assert!(!save.run(Reply::default()));
    assert!(!save.cancel());
}

#[test]
fn restarting_an_action_from_inside_its_own_poll_rejects_the_old_result() {
    type Slot = Rc<Cell<Option<AsyncAction<u32, u32, ()>>>>;
    #[screen]
    fn self_replace(slot: Slot, seen: Rc<RefCell<Vec<u32>>>) -> impl View {
        let other = slot.clone();
        let action = async_action(move |n| {
            let action = other.get().unwrap();
            async move {
                if n == 1 {
                    assert!(action.restart(2));
                }
                Ok(n)
            }
        });
        slot.set(Some(action));
        effect(move || {
            if let AsyncState::Ready(n) = action.get() {
                seen.borrow_mut().push(n);
            }
        });
        button("start").on_press(move || {
            action.run(1);
        })
    }
    let mut ui = runtime();
    let seen = Rc::new(RefCell::new(vec![]));
    let slot = Slot::default();
    ui.mount(self_replace(slot.clone(), seen.clone()));
    let id = ui.renderer().buttons("start").next().unwrap();
    ui.press(id);
    deliver(&mut ui);
    assert_eq!(seen.take(), [2]);
    assert_eq!(slot.get().unwrap().get(), AsyncState::Ready(2));
}

#[test]
fn results_need_no_clone_or_display_and_executor_failure_is_distinct() {
    struct Data(usize);
    struct Failure;
    type Slot = Rc<Cell<Option<AsyncAction<bool, Data, Failure>>>>;
    #[screen]
    fn sample(slot: Slot) -> impl View {
        let load = async_action(|fail: bool| async move {
            assert!(!fail, "request panic");
            Ok::<_, Failure>(Data(41))
        });
        slot.set(Some(load));
        text("ok")
    }
    let slot = Slot::default();
    let mut ui = runtime();
    ui.mount(sample(slot.clone()));
    let handle = slot.get().unwrap();
    assert!(handle.run(true));
    deliver(&mut ui);
    handle.with(|out| assert!(matches!(out,AsyncState::Interrupted(msg) if msg=="request panic")));
    assert!(handle.run(false));
    deliver(&mut ui);
    handle.with(|out| assert!(matches!(out, AsyncState::Ready(Data(41)))));
}

#[screen]
fn owner(output: Rc<Cell<Option<TaskQueue>>>, show: State<bool>) -> impl View {
    let saves = task_queue();
    output.set(Some(saves));
    when(move || show.get(), move || text("sheet"))
}

#[test]
fn ordered_writes_outlive_the_child_and_clear_only_waiting_jobs() {
    #[screen]
    fn root(
        output: Rc<Cell<Option<TaskQueue>>>,
        shown: Rc<Cell<Option<State<bool>>>>,
    ) -> impl View {
        let show = state(|| true);
        shown.set(Some(show));
        owner(output, show)
    }
    let mut ui = runtime();
    let output = Rc::new(Cell::new(None));
    let shown = Rc::new(Cell::new(None));
    ui.mount(root(output.clone(), shown.clone()));
    let saves = output.get().unwrap();
    let first = Reply::default();
    let waiting = first.clone();
    saves.push(async move { waiting.receive().await.map(|_| ()) });
    let cleared = Rc::new(Cell::new(false));
    let ran = cleared.clone();
    saves.push(async move {
        ran.set(true);
    });
    deliver(&mut ui);
    assert!(saves.is_pending());
    assert_eq!(saves.revision(), 2);
    shown.get().unwrap().set(false);
    deliver(&mut ui);
    saves.clear();
    let last = Rc::new(Cell::new(false));
    let done = last.clone();
    saves.push(async { Err::<(), _>("retry") });
    saves.push(async move {
        done.set(true);
    });
    deliver(&mut ui);
    assert!(!last.get());
    first.send(Ok(String::new()));
    deliver(&mut ui);
    assert_eq!(saves.error().as_deref(), Some("retry"));
    assert!(!cleared.get());
    assert!(last.get());
    assert!(!saves.is_pending());
    ui.unmount();
    assert!(!saves.push(async {}));
}

#[test]
fn shutting_down_the_queue_drops_both_active_and_queued_work() {
    #[screen]
    fn root(output: Rc<Cell<Option<TaskQueue>>>) -> impl View {
        output.set(Some(task_queue()));
        view()
    }
    let mut ui = runtime();
    let output = Rc::new(Cell::new(None));
    ui.mount(root(output.clone()));
    let queue = output.get().unwrap();
    let held = Rc::new(());
    for _ in 0..2 {
        let value = held.clone();
        queue.push(async move {
            std::future::pending::<()>().await;
            drop(value);
        });
    }
    deliver(&mut ui);
    assert_eq!(Rc::strong_count(&held), 3);
    ui.unmount();
    assert_eq!(Rc::strong_count(&held), 1);
    assert!(!queue.is_pending());
}

#[model]
struct Saves {
    #[model(handle)]
    writes: TaskQueue,
    committed: usize,
}

#[test]
fn model_first_read_by_a_child_binding_keeps_its_queue_after_dismissal() {
    #[component]
    fn child() -> impl View {
        text(|| model::<Saves>().committed.get().to_string())
    }
    #[screen]
    fn parent() -> impl View {
        let show = state(|| true);
        col! {
            when(move || show.get(), child),
            button("dismiss").on_press(move || {
                show.set(false);
                let saves = model::<Saves>();
                saves.writes.push(async { model::<Saves>().committed.set(1); });
            }),
            when(move || !show.get(), child),
        }
    }
    let mut ui = runtime();
    ui.mount(parent());
    assert_eq!(ui.renderer().labels(), ["0"]);
    let button = ui.renderer().buttons("dismiss").next().unwrap();
    ui.press(button);
    deliver(&mut ui);
    assert_eq!(ui.renderer().labels(), ["1"]);
    ui.unmount();
    assert_eq!(ui.live_counts(), rust_native::LiveCounts::default());
}
