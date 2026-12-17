use crate::{
    router::{Tab, shell},
    screens,
};
use rust_native::prelude::*;

#[screen]
pub fn app() -> impl View {
    let pages = tabs()
        .tab(Tab::Library, screens::library())
        .tab(Tab::Saved, screens::saved());

    shell(pages)
}

#[cfg(test)]
mod tests {
    use rnkit_test::TestRenderer;
    use rust_native::Runtime;

    #[test]
    fn switching_tabs_keeps_the_page_and_ignores_hidden_controls() {
        let mut ui = Runtime::new(TestRenderer::default());
        ui.mount(super::app());
        let next = ui.renderer().buttons("Next page").next().unwrap();
        let saved = ui.renderer().buttons("Saved").next().unwrap();
        let library = ui.renderer().buttons("Library").next().unwrap();
        assert!(ui.press(next));
        assert!(ui.press(saved));
        assert!(!ui.press(next));
        assert!(ui.press(library));
        assert!(ui.renderer().labels().contains(&"Page 2"));
    }
}
