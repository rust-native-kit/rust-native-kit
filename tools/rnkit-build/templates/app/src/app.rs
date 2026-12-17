use crate::{
    router::{Tab, routes, shell},
    screens,
};
use rust_native::prelude::*;

/// The whole app: two tabs. Each keeps its own stack of screens.
#[screen]
pub fn app() -> impl View {
    let pages = tabs()
        .tab_at(Tab::Home, routes::HOME, screens::home())
        .tab_at(Tab::Docs, routes::DOCS, screens::docs())
        .on_link(routes::resolve)
        .browser_history(BrowserHistory::Details, BrowserAddress::Fragment);
    shell(pages)
}

#[cfg(test)]
mod tests {
    use rnkit_test::TestRenderer;
    use rust_native::Runtime;

    #[test]
    fn details_open_over_home_and_go_back() {
        let mut ui = Runtime::new(TestRenderer::default());
        ui.mount(super::app());
        let open = ui.renderer().buttons("Open details").next().unwrap();
        assert!(ui.press(open));
        assert!(ui.renderer().buttons("Go back").next().is_some());
        assert!(ui.system_back());
        assert!(ui.renderer().buttons("Go back").next().is_none());
    }
}
