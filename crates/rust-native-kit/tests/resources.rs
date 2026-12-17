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
