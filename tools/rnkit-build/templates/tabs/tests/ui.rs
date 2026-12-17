use rnkit_test::ui::App;

#[rnkit_test::ui]
fn retained_tabs(app: &App) {
    app.expect_text("Page 1");
    app.button("Next page").press();
    app.button("Saved").press();
    app.expect_text("No saved stories");
    app.button("Library").press();
    app.expect_text("Page 2");
}
