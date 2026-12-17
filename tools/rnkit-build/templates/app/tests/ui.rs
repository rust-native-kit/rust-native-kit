//! Drives the running app. Try it with `rnkit test open_details --target web`.
use rnkit_test::ui::App;

#[rnkit_test::ui]
fn open_details(app: &App) {
    app.button("Open details").press();
    app.button("Go back").press();
    app.button("Open details");
}
