use crate::{
    router::{Tab, routes, shell},
    screens,
};
use rust_native::prelude::*;

#[screen]
pub fn app() -> impl View {
    let pages = tabs()
        .tab_at(Tab::Library, "/library", screens::library())
        .tab_at(Tab::Saved, "/saved", screens::saved())
        .on_link(routes::resolve)
        .browser_history(BrowserHistory::Details, BrowserAddress::Path);

    let menu = pages.handle();
    shell(pages).action(
        "Open featured story",
        BarIcon::new("assets/bookmark-on.png", "book"),
        move |_| {
            menu.open_path(routes::FEATURED);
        },
    )
}

#[cfg(test)]
mod tests {
    use rnkit_test::TestRenderer;
    use rust_native::Runtime;

    #[test]
    fn system_back_returns_to_the_library() {
        let mut ui = Runtime::new(TestRenderer::default());
        ui.mount(super::app());
        let read = ui.renderer().buttons("Read story").next().unwrap();
        assert!(ui.press(read));
        assert!(ui.renderer().labels().contains(&"A walk along the river"));
        assert!(ui.system_back());
        assert!(ui.renderer().labels().contains(&"Weekend reading"));
        assert!(!ui.system_back());
    }
}
