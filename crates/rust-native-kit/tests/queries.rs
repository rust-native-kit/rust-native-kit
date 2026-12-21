#![cfg(all(feature = "query", not(target_arch = "wasm32")))]
use rnkit_test::TestRenderer;
use rust_native::{Runtime, dispatch, prelude::*};
use std::{
    cell::{Cell, RefCell},
    future::{pending, poll_fn},
    rc::Rc,
    task::{Context, Poll, Waker},
    time::Duration,
};

type Cache = QueryCache<u8, u32, u8>;
type Read = Query<u8, u32, u8>;
type UI = Runtime<TestRenderer>;
#[derive(Default, Clone)]
struct Pending(Rc<RefCell<(Option<u32>, Option<Waker>)>>);
impl Pending {
    async fn receive(self) -> Result<u32, u8> {
        poll_fn(|cx| {
            let mut state = self.0.borrow_mut();
            state.1 = Some(cx.waker().clone());
            if let Some(v) = state.0 {
                Poll::Ready(Ok(v))
            } else {
                Poll::Pending
            }
        })
        .await
    }
    fn reply(&self, value: u32) {
        let mut state = self.0.borrow_mut();
        state.0 = Some(value);
        if let Some(waker) = state.1.take() {
            drop(state);
            waker.wake();
        }
    }
}
#[model]
struct Data {
    #[model(handle)]
    pages: Cache,
}
#[derive(Clone, Copy)]
struct Reads {
    a: Read,
    b: Read,
    c: Read,
    cache: Cache,
}
type Results = Rc<Cell<Option<Reads>>>;
type Requests = Rc<RefCell<Vec<(u8, Pending)>>>;
#[screen]
fn board(output: Results, calls: Requests) -> impl View {
    let cache = model::<Data>().pages;
    let read = move |key: u8| {
        let calls = calls.clone();
        cache.query(
            move || key,
            move |key| {
                let pending = Pending::default();
                calls.borrow_mut().push((key, pending.clone()));
                pending.receive()
            },
        )
    };
    let a = read(1);
    output.set(Some(Reads {
        a,
        b: read(1),
        c: read(2),
        cache,
    }));
    text(move || format!("{:?}", a.get()))
}
fn deliver(ui: &mut UI) {
    for _ in 0..5 {
        dispatch::drain();
        ui.flush();
    }
}
fn mounted() -> (UI, Reads, Requests) {
    dispatch::install(|| true);
    let mut ui = UI::new(TestRenderer::default());
    let calls = Requests::default();
    let results = Results::default();
    ui.mount(board(results.clone(), calls.clone()));
    deliver(&mut ui);
    let reads = results.get().unwrap();
    (ui, reads, calls)
}
#[test]
fn equal_keys_share_until_the_last_waiter_cancels() {
    let (mut ui, reads, calls) = mounted();
    assert_eq!(calls.borrow().len(), 2);
    assert!(reads.a.cancel());
    calls.borrow()[0].1.reply(33);
    calls.borrow()[1].1.reply(11);
    deliver(&mut ui);
    assert_eq!(reads.b.get(), AsyncState::Ready(33));
    assert_eq!(reads.c.get(), AsyncState::Ready(11));
    assert_eq!(reads.cache.peek(&1), Some(33));
    reads.cache.invalidate(&1);
    deliver(&mut ui);
    assert_eq!(calls.borrow().len(), 3);
    assert_eq!(reads.c.get(), AsyncState::Ready(11));
    assert!(reads.a.cancel() && reads.b.cancel());
    assert_eq!(Rc::strong_count(&calls.borrow()[2].1.0), 1);
    assert!(reads.cache.peek(&1).is_none());
}
#[test]
fn logout_or_newer_data_wins_even_when_old_request_completes_last() {
    let (mut ui, reads, calls) = mounted();
    reads.cache.set(1, 90);
    deliver(&mut ui);
    calls.borrow()[0].1.reply(5);
    deliver(&mut ui);
    assert_eq!(reads.a.get(), AsyncState::Ready(90));
    assert_eq!(reads.b.get(), AsyncState::Ready(90));
    reads.cache.clear();
    deliver(&mut ui);
    assert_eq!(calls.borrow().len(), 4);
    assert_eq!(reads.a.get(), AsyncState::Pending);
    assert!(reads.cache.peek(&1).is_none());
    calls.borrow()[1].1.reply(80);
    deliver(&mut ui);
    assert_eq!(reads.c.get(), AsyncState::Pending);
}
#[test]
fn optimistic_failure_cancellation_and_confirmed_updates() {
    let (_ui, reads, _) = mounted();
    let c = reads.cache;
    c.set(1, 2);
    let mut cx = Context::from_waker(Waker::noop());
    let mut update = Box::pin(c.optimistic(1, 3, pending()));
    assert!(update.as_mut().poll(&mut cx).is_pending());
    assert_eq!(c.peek(&1), Some(3));
    drop(update);
    assert_eq!(c.peek(&1), Some(2));
    let mut update = Box::pin(c.optimistic(1, 4, async { Err(6) }));
    assert_eq!(update.as_mut().poll(&mut cx), Poll::Ready(Err(6)));
    assert_eq!(c.peek(&1), Some(2));
    let mut update = Box::pin(c.optimistic(1, 5, pending()));
    assert!(update.as_mut().poll(&mut cx).is_pending());
    c.set(1, 7);
    drop(update);
    assert_eq!(c.peek(&1), Some(7));
}
type Focus = Rc<Cell<Option<(State<bool>, Read, Pager<u8, u8, u8>, Cache)>>>;
#[screen]
fn focused(output: Focus) -> impl View {
    let active = state(|| true);
    let calls = Rc::new(Cell::new(0));
    let result = Cache::new(Duration::ZERO)
        .query(
            || 1,
            move |_| {
                calls.set(calls.get() + 1);
                let next = calls.get();
                async move { Ok(next) }
            },
        )
        .refresh_on_focus(move || active.get());
    let failed = Cell::new(false);
    let pages = pager(move |cursor| {
        let fail = cursor == Some(1) && !failed.replace(true);
        async move {
            if fail {
                return Err(9);
            }
            Ok(QueryPage {
                items: vec![cursor.unwrap_or(0)],
                next: Some(1),
            })
        }
    });
    output.set(Some((
        active,
        result,
        pages,
        Cache::bounded(Duration::from_secs(5), 2),
    )));
    view()
}
#[test]
fn expiry_focus_lru_and_cursor_retry() {
    dispatch::install(|| true);
    let output = Focus::default();
    let mut ui = UI::new(TestRenderer::default());
    ui.mount(focused(output.clone()));
    deliver(&mut ui);
    let (active, result, pages, c) = output.get().unwrap();
    assert_eq!(result.get(), AsyncState::Ready(1));
    active.set(false);
    deliver(&mut ui);
    active.set(true);
    deliver(&mut ui);
    assert_eq!(result.get(), AsyncState::Ready(2));
    c.set(1, 3);
    c.set(2, 4);
    c.set(3, 5);
    assert_eq!(c.peek(&1), None);
    assert_eq!(c.peek(&2), Some(4));
    assert!(pages.load_more());
    assert!(!pages.load_more());
    deliver(&mut ui);
    assert!(pages.load_more());
    deliver(&mut ui);
    assert_eq!(pages.status(), AsyncState::Failed(9));
    assert_eq!(pages.rows().as_ref(), &[0]);
    assert!(pages.load_more());
    deliver(&mut ui);
    assert_eq!(pages.rows().as_ref(), &[0, 1]);
    assert!(!pages.load_more());
    pages.reset();
    assert_eq!(pages.status(), AsyncState::Idle);
    assert!(pages.rows().is_empty());
    assert!(pages.has_more());
}
