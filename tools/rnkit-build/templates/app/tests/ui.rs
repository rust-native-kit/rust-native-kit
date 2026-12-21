//! Drives the running app. Try it with `rnkit test open_details --target __FIRST__`.
use rnkit_test::ui::App;

#[rnkit_test::ui]
fn open_details(app: &App) {
    let open = app.button("Open details");
    let back = app.button("Go back");
    open.expect_enabled();
    open.press();
    back.expect_enabled();
    back.press();
    open.expect_enabled();
}
