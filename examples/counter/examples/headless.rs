use counter::home;
use rnkit_test::TestRenderer;
use rust_native::Runtime;

fn main() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(home());
    println!("Mounted  {:?}", ui.renderer().labels());
    let plus = ui.renderer().buttons("+").nth(1).unwrap();
    ui.take_stats();
    ui.batch(|ui| {
        assert!(ui.press(plus));
        assert!(ui.press(plus));
    });
    println!("Updated  {:?}", ui.renderer().labels());
    println!("Batch    {:?}", ui.take_stats());
    ui.unmount();
    println!("Closed   {:?}", ui.live_counts());
}
