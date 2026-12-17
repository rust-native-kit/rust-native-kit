use super::*;
use rnkit_core::Ids;
use std::cell::Cell;

#[test]
fn dropping_a_tracker_unsubscribes_from_a_live_source() {
    let owner = StateScope::default();
    let value = owner.build(|| state(|| 1));
    let hits = Rc::new(Cell::new(0));
    let calls = hits.clone();
    let mut tracker = Tracker::new(
        Ids::default().binding(),
        Rc::new(move |_| calls.set(calls.get() + 1)),
    );
    assert_eq!(tracker.evaluate(|| value.get() + value.get()), 2);
    assert_eq!(tracker.dependency_count(), 1);
    value.inc();
    assert_eq!(hits.get(), 1);
    drop(tracker);
    value.inc();
    assert_eq!(
        hits.get(),
        1,
        "detached tracker still received a notification"
    );
    assert_eq!(value.get(), 3);
}

#[test]
fn nested_builders_restore_the_outer_owner() {
    let outer = StateScope::default();
    let inner = StateScope::default();
    let (first, second, third) = outer.build(|| {
        (
            state(|| 123),
            inner.build(|| state(|| "inner")),
            state(String::new),
        )
    });
    assert_eq!(outer.state_count(), 2);
    drop(inner);
    assert!(!second.is_alive());
    assert!(first.is_alive() && third.is_alive());
    drop(outer);
    assert!(!first.is_alive() && !third.is_alive());
}

#[test]
fn nested_reads_are_tracked_by_their_own_binding() {
    let scope = StateScope::default();
    let (a, b) = scope.build(|| (state(|| 1), state(|| 2)));
    let ids = Ids::default();
    let mut outer = Tracker::new(ids.binding(), Rc::new(|_| panic!("wrong binding notified")));
    let mut inner = Tracker::new(ids.binding(), Rc::new(|_| {}));
    assert_eq!(
        outer.evaluate(|| a.get() + inner.evaluate(|| b.get()) + a.get()),
        4
    );
    assert_eq!(outer.dependency_count(), 1);
    assert_eq!(inner.dependency_count(), 1);
    b.inc();
}

#[test]
fn state_writes_require_completed_borrows_even_for_other_values() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let owner = StateScope::default();
    let (a, b) = owner.build(|| (state(|| 1), state(|| 2)));
    assert!(catch_unwind(AssertUnwindSafe(|| a.with(|_| b.set(3)))).is_err());
    assert!(catch_unwind(AssertUnwindSafe(|| a.update(|_| b.inc()))).is_err());
    assert_eq!(a.with(|a| b.with(|b| a + b)), 3);
    b.set(4);
    assert_eq!(b.get(), 4);
}

#[test]
fn large_subscriptions_keep_order_through_middle_removal_and_compaction() {
    let owner = StateScope::default();
    let state = owner.build(|| state(|| 1));
    let hits = Rc::new(RefCell::new(vec![]));
    let ids = Ids::default();
    let mut listeners = Vec::new();
    for n in 0..1024 {
        let log = hits.clone();
        let mut listener = Tracker::new(ids.binding(), Rc::new(move |_| log.borrow_mut().push(n)));
        listener.evaluate(|| state.get());
        listeners.push((n, listener));
        if n % 73 == 0 {
            listeners.retain(|(k, _)| k % 3 != 1);
            state.inc();
            assert_eq!(
                hits.take(),
                listeners.iter().map(|(id, _)| *id).collect::<Vec<_>>()
            );
        }
    }
    while !listeners.is_empty() {
        let mid = listeners.len() / 2;
        listeners.remove(mid);
        state.inc();
        assert_eq!(
            hits.take(),
            listeners.iter().map(|(id, _)| *id).collect::<Vec<_>>()
        );
    }
}

#[test]
fn large_changing_dependencies_deduplicate_and_unsubscribe_both_ways() {
    let scope = StateScope::default();
    let values = scope.build(|| (0..4096).map(|_| state(|| 1)).collect::<Vec<_>>());
    let hits = Rc::new(Cell::new(0));
    let seen = hits.clone();
    let mut tracker = Tracker::new(
        Ids::default().binding(),
        Rc::new(move |_| seen.set(seen.get() + 1)),
    );
    for range in [0..3000, 1500..4096, 5..7, 0..4096, 0..0] {
        tracker.evaluate(|| {
            for value in &values[range.clone()] {
                value.get();
                value.get();
            }
        });
        assert_eq!(tracker.dependency_count(), range.len());
        for v in &values {
            v.inc();
        }
        assert_eq!(hits.replace(0), range.len());
    }
}
