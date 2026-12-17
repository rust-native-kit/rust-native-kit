use rust_native::prelude::*;

use crate::screens::{edits, list, offset, scroll};

#[screen]
pub fn app() -> impl View {
    let pages = tabs()
        .tab(0, edits::app())
        .tab(1, offset::app())
        .tab(2, scroll::app())
        .tab(3, list::app());
    let bar = pages.handle();
    col! {
        row! {
            button("Edit").on_press(move || bar.select(0)),
            button("Fix").on_press(move || bar.select(1)),
            button("Pan").on_press(move || bar.select(2)),
            button("List").on_press(move || bar.select(3)),
        }.gap(4).height(44),
        pages.dimensions(284,376),
    }
    .gap(4)
}

#[cfg(test)]
mod tests {
    use rnkit_test::TestRenderer;
    use rust_native::Runtime;

    #[test]
    fn inactive_tabs_keep_state_and_reject_stale_taps() {
        let mut ui = Runtime::new(TestRenderer::default());
        ui.mount(super::app());
        let next = ui.renderer().buttons("Next").next().unwrap();
        let list = ui.renderer().buttons("List").next().unwrap();
        let edit = ui.renderer().buttons("Edit").next().unwrap();
        assert!(ui.press(next));
        assert!(ui.renderer().labels().contains(&"Step 1"));
        assert!(ui.press(list));
        assert!(!ui.press(next));
        assert!(ui.renderer().labels().contains(&"Choice 0"));
        assert!(ui.press(edit));
        assert_eq!(ui.renderer().buttons("Next").next(), Some(next));
        assert!(ui.renderer().labels().contains(&"Step 1"));
        assert!(ui.press(next));
        assert!(ui.renderer().labels().contains(&"Step 2"));
    }
}
