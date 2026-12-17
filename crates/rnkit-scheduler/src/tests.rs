use super::*;
use rnkit_core::Ids;

#[test]
fn coalescing_preserves_order_and_allows_rescheduling() {
    let ids = Ids::default();
    let (a, b, c) = (ids.binding(), ids.binding(), ids.binding());
    let queue = Queue::default();
    let mark = queue.notifier();
    for id in [b, a, b, c, a] {
        mark(id);
    }
    assert_eq!(queue.pending(), 3);
    queue.retain(|id| id != a);
    mark(a);
    assert_eq!(queue.pop(), Some(b));
    mark(b);
    assert_eq!(queue.pop(), Some(c));
    assert_eq!(queue.pop(), Some(a));
    assert_eq!(queue.pop(), Some(b));
    assert_eq!(queue.pop(), None);
    drop(queue);
    mark(a);
}

#[test]
fn embedded_host_is_scheduled_once_until_its_queue_is_drained() {
    let ids = Ids::default();
    let (a, b) = (ids.binding(), ids.binding());
    let queue = Queue::default();
    let calls = Rc::new(std::cell::Cell::new(0));
    let observed = calls.clone();
    let mark = queue.notifier_with(move || observed.set(observed.get() + 1));
    for id in [a, a, b] {
        mark(id)
    }
    assert_eq!(queue.pop(), Some(a));
    mark(a);
    assert_eq!(calls.get(), 1);
    assert_eq!(queue.pop(), Some(b));
    assert_eq!(queue.pop(), Some(a));
    mark(b);
    assert_eq!(calls.get(), 2);
    drop(queue);
    mark(a);
    assert_eq!(calls.get(), 2);
}

#[test]
fn parent_selectors_precede_late_children_and_ordinary_writes() {
    let ids = Ids::default();
    let (a, b, c) = (ids.binding(), ids.binding(), ids.binding());
    let queue = Queue::default();
    let count = Rc::new(std::cell::Cell::new(0));
    let notify = || {
        let n = count.clone();
        move || n.set(n.get() + 1)
    };
    let change = queue.selector_notifier_with(notify());
    let update = queue.notifier_with(notify());
    update(c);
    change(b);
    change(b);
    change(a);
    assert_eq!(count.get(), 1);
    assert_eq!(queue.pending(), 3);
    assert_eq!(queue.pop_selector(), Some(a));
    queue.retain(|id| id != b);
    assert_eq!(queue.pop(), Some(c));
    assert_eq!(queue.pending(), 0);
    change(b);
    change(a);
    assert_eq!(count.get(), 2);
    assert_eq!(queue.pop(), Some(a));
    assert_eq!(queue.pop(), Some(b));
}

#[test]
fn a_request_remains_scheduled_while_peers_produce_more_updates() {
    let ids = Ids::default();
    let (a, b, c, d) = (ids.binding(), ids.binding(), ids.binding(), ids.binding());
    let queue = Queue::default();
    let calls = Rc::new(std::cell::Cell::new(0));
    let wake = || {
        let calls = calls.clone();
        move || calls.set(calls.get() + 1)
    };
    let request = queue.request_notifier_with(wake());
    let update = queue.notifier_with(wake());
    request(b);
    request(a);
    update(c);
    assert_eq!(queue.pop(), Some(c));
    request(a);
    request(b);
    request(d);
    update(c);
    assert!(queue.has_updates());
    assert_eq!(queue.pop(), Some(c));
    assert_eq!(queue.pop(), None);
    assert!(!queue.has_updates());
    assert_eq!(queue.pending(), 3);
    assert_eq!(calls.get(), 1);
    queue.retain(|id| id != a);
    request(a);
    assert_eq!(queue.pop_request(), Some(b));
    assert_eq!(queue.pop_request(), Some(d));
    assert_eq!(queue.pop_request(), Some(a));
    assert_eq!(queue.pop_request(), None);
    assert_eq!(queue.pending(), 0);
    request(a);
    assert_eq!(calls.get(), 2);
    drop(queue);
    request(d);
    assert_eq!(calls.get(), 2);
}
