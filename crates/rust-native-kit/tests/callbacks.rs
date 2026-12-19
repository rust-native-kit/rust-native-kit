#![cfg(not(target_arch = "wasm32"))]
//! A callback hands values from any thread to the screen that made it.
use rnkit_test::TestRenderer;
use rust_native::dispatch;
use rust_native::{Runtime, prelude::*};
use std::{
    cell::RefCell,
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
        assert!(Instant::now() < deadline, "the callback never arrived");
        thread::park_timeout(Duration::from_millis(8));
    }
}

type Made = Rc<RefCell<Option<Callback<u32>>>>;

#[screen]
fn counter(made: Made) -> impl View {
    let seen = state(Vec::<u32>::new);
    made.replace(Some(callback(move |n: u32| seen.update(|all| all.push(n)))));
    text(move || format!("{:?}", seen.get()))
}

#[test]
fn values_from_another_thread_arrive_in_order_until_the_screen_is_gone() {
    install();
    let made = Made::default();
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(counter(made.clone()));
    let tell = made.borrow().clone().unwrap();
    assert!(!tell.is_closed());

    let worker = tell.clone();
    let sent = thread::spawn(move || (1..=3).all(|n| worker.call(n)));
    assert!(sent.join().unwrap());
    spin(|| {
        ui.flush();
        ui.renderer().labels() == ["[1, 2, 3]"]
    });

    // The screen ends, and whoever still holds the callback hears it.
    ui.unmount();
    assert!(tell.is_closed());
    assert!(!tell.call(4));
}
