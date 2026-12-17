//! Measure duplicated scroll requests after updating one large group.
//! No system calls, frame scheduling or native layout are timed.
use rust_native::{
    Hook, Kind, Layout, Paint, Point, Renderer, Runtime, ScrollTarget, ViewId, prelude::*,
};
use std::{cell::RefCell, hint::black_box, rc::Rc, time::Instant};

#[derive(Default)]
struct Sink(usize);
impl Renderer for Sink {
    fn create(&mut self, _: ViewId, _: Option<ViewId>, _: Kind, _: Layout) {}
    fn configure(&mut self, _: ViewId, _: usize, _: &Hook) {}
    fn set_translation(&mut self, _: ViewId, _: Point) {}
    fn scroll_to(&mut self, _: ViewId, target: ScrollTarget) {
        black_box(target);
        self.0 += 1
    }
    fn set_paint(&mut self, _: ViewId, _: Paint) {}
    fn set_text(&mut self, _: ViewId, _: &str) {}
    fn set_level(&mut self, _: ViewId, _: u16) {}
    fn set_enabled(&mut self, _: ViewId, _: bool) {}
    fn remove(&mut self, _: ViewId) {}
}
#[screen]
fn scrolling(n: usize, output: Rc<RefCell<Vec<ScrollHandle>>>) -> impl View {
    let mut handles = output.borrow_mut();
    (0..n).fold(view(), |stack, _| {
        let child = scroll_view(text("rows"));
        handles.push(child.handle());
        stack.child(child)
    })
}
fn main() {
    for n in [1, 32, 256, 1024, 4096] {
        let mut ui = Runtime::new(Sink::default());
        let handles = Rc::new(RefCell::new(Vec::with_capacity(n)));
        ui.mount(scrolling(n, handles.clone()));
        let before = ui.live_counts();
        let handles = handles.borrow();
        let mut ns = Vec::new();
        for i in 1..=120 {
            ui.take_stats();
            let start = Instant::now();
            for h in handles.iter() {
                h.scroll_to(i * 2);
                h.scroll_to(i * 2 + 1);
            }
            ui.flush();
            let dt = start.elapsed().as_nanos();
            let stats = ui.take_stats();
            assert_eq!(stats.calculations, n);
            assert_eq!(stats.writes, n);
            assert_eq!(stats.created + stats.removed, 0);
            if i > 20 {
                ns.push(dt);
            }
        }
        assert_eq!(ui.live_counts(), before);
        assert_eq!(ui.renderer().0, n * 120);
        ns.sort_unstable();
        println!(
            "{n:5} scroll targets (2 requests each), ns per batch, median {} p95 {}",
            ns[50], ns[94]
        );
    }
}
