use rnkit_test::TestRenderer;
use rust_native::{LiveCounts, Runtime, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[derive(Debug, PartialEq, Eq)]
struct Sticker(String);

type Saved = Rc<RefCell<Option<Navigation<Sticker>>>>;

#[screen(result = Sticker)]
fn picker(handles: Saved, title: String) -> impl View {
    let nav = navigation();
    handles.replace(Some(nav.clone()));
    button(title).on_press(move || nav.finish(Sticker("star".into())))
}

fn require_picker(_: &impl Screen<Output = Sticker>) {}
fn require_plain(_: &impl Screen<Output = ()>) {}

#[screen]
fn plain() -> impl View {
    text("plain")
}

#[test]
fn a_typed_request_runs_once_only_after_the_event() {
    let mut ui = Runtime::new(TestRenderer::default());
    let handles = Saved::default();
    let view = picker(handles.clone(), "choose".into());
    require_picker(&view);
    require_plain(&plain());
    assert!(handles.borrow().is_none());
    let received = Rc::<RefCell<Vec<Option<Sticker>>>>::default();
    let out = received.clone();
    ui.mount(view.on_result(move |selected| out.borrow_mut().push(selected)));
    let nav = handles.take().unwrap();
    let delayed = nav.finish(Sticker("old".into()));
    let button = ui.renderer().buttons("choose").next().unwrap();
    ui.batch(|ui| {
        assert!(ui.press(button));
        assert!(!nav.finish(Sticker("duplicate".into())).send());
        assert!(received.borrow().is_empty());
    });
    assert_eq!(received.borrow().as_slice(), [Some(Sticker("star".into()))]);
    assert_eq!(ui.live_counts(), LiveCounts::default());
    ui.mount(picker(handles, "new".into()));
    assert!(!delayed.send());
    ui.flush();
    assert!(ui.renderer().buttons("new").next().is_some());
    assert!(!ui.press(button));
}

#[test]
fn cancellation_returns_none_and_invalidates_the_handle_before_calling_back() {
    let mut ui = Runtime::new(TestRenderer::default());
    let handles = Saved::default();
    let called = Rc::new(Cell::new(false));
    let result = called.clone();
    ui.mount(
        picker(handles.clone(), "choose".into()).on_result(move |value| {
            assert_eq!(value, None);
            assert!(
                !handles
                    .take()
                    .unwrap()
                    .finish(Sticker("late".into()))
                    .send()
            );
            result.set(true);
        }),
    );
    ui.unmount();
    assert!(called.get());
}

#[screen(result = usize)]
fn automatic() -> impl View {
    let nav = navigation();
    on_appear(move || assert!(nav.finish(42).send()));
    text("done")
}

#[test]
fn finish_during_appearance_does_not_leave_a_dangling_root() {
    let mut ui = Runtime::new(TestRenderer::default());
    let received = Rc::new(Cell::new(None));
    let result = received.clone();
    let id = ui.mount(automatic().on_result(move |value| result.set(value)));
    assert_eq!(received.get(), Some(42));
    assert!(!ui.unmount_scope(id));
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[test]
fn external_action_can_extend_a_button_without_a_router_dependency() {
    struct Request(Rc<Cell<usize>>);
    impl Action for Request {
        fn execute(self) {
            self.0.set(self.0.get() + 1);
        }
    }
    trait Extra {
        fn perform(self, count: Rc<Cell<usize>>) -> Self;
    }
    impl Extra for Button {
        fn perform(self, count: Rc<Cell<usize>>) -> Self {
            self.on_press(move || Request(count.clone()))
        }
    }
    let mut ui = Runtime::new(TestRenderer::default());
    let count = Rc::<Cell<usize>>::default();
    ui.mount(button("press").perform(count.clone()));
    let button = ui.renderer().buttons("press").next().unwrap();
    assert!(ui.press(button));
    assert_eq!(count.get(), 1);
}
