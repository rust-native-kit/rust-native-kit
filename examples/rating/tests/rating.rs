use rnkit_example_rating::rating;
use rnkit_test::TestRenderer;
use rust_native::{Kind, Runtime, prelude::*};
use std::{cell::Cell, rc::Rc};

#[screen]
fn review(heard: Rc<Cell<u8>>) -> impl View {
    let stars = state(|| 2u8);
    col! {
        rating(stars).count(4).on_change(move |value| heard.set(value)),
        text(move || format!("{} of 4", stars.get())),
    }
}

#[test]
fn a_press_sets_the_value_and_a_second_press_on_it_clears_it() {
    let heard = Rc::new(Cell::new(9));
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(review(heard.clone()));
    // Each star is a button with a picture inside.
    let stars: Vec<_> = ui
        .renderer()
        .controls()
        .iter()
        .filter(|control| matches!(control.kind, Kind::Pressable { .. }))
        .map(|control| control.id)
        .collect();
    assert_eq!(stars.len(), 4);
    assert_eq!(ui.renderer().labels().last(), Some(&"2 of 4"));
    assert!(ui.press(stars[3]));
    assert_eq!(ui.renderer().labels().last(), Some(&"4 of 4"));
    assert_eq!(heard.get(), 4);
    assert!(ui.press(stars[3]));
    assert_eq!(ui.renderer().labels().last(), Some(&"0 of 4"));
    assert_eq!(heard.get(), 0);
}
