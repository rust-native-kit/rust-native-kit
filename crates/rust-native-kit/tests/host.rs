use rust_native::EventSink;
use rust_native::{Host, Kind, LiveCounts, Renderer, ViewId, prelude::*};
use std::{cell::Cell, rc::Rc};

struct Reentrant {
    sink: EventSink,
    button: Option<ViewId>,
}

impl Renderer for Reentrant {
    fn create(&mut self, id: ViewId, _parent: Option<ViewId>, kind: Kind, _: rust_native::Layout) {
        if kind == Kind::Button {
            self.button = Some(id);
        }
    }
    fn configure(&mut self, _: ViewId, _: usize, _: &rust_native::Hook) {}
    fn set_translation(&mut self, _: ViewId, _: Point) {}
    fn scroll_to(&mut self, _: ViewId, _: rust_native::ScrollTarget) {}
    fn set_paint(&mut self, _: ViewId, _: rust_native::Paint) {}
    fn set_text(&mut self, _: ViewId, text: &str) {
        // Model a platform setter that triggers native input immediately.
        if text == "1" {
            self.sink.press(self.button.unwrap());
        }
        if text == "2" {
            self.sink.close();
            self.sink.press(self.button.unwrap());
        }
    }
    fn set_level(&mut self, _: ViewId, _: u16) {}
    fn set_enabled(&mut self, _: ViewId, _: bool) {}
    fn remove(&mut self, _: ViewId) {
        self.sink.press(self.button.unwrap());
    }
}

#[screen]
fn nested(calls: Rc<Cell<usize>>) -> impl View {
    let n = state(|| 0);
    col! {
        button("press").on_press(move || {
            calls.set(calls.get() + 1);
            n.inc();
        }),
        text(move || n.get().to_string()),
    }
}

#[test]
fn reentrant_callbacks_run_in_order_and_close_cancels_late_input() {
    let calls = Rc::new(Cell::new(0));
    let host = Host::new(|sink| Reentrant { sink, button: None });
    host.mount(nested(calls.clone()));
    let (sink, id) = host.with_runtime(|ui| {
        let adapter = ui.renderer();
        (adapter.sink.clone(), adapter.button.unwrap())
    });
    sink.press(id);
    assert_eq!(calls.get(), 2);
    assert!(host.is_closed());
    assert_eq!(
        host.with_runtime(|ui| ui.live_counts()),
        LiveCounts::default()
    );
    sink.press(id);
    drop(host);
    sink.press(id);
    assert_eq!(calls.get(), 2);
}
