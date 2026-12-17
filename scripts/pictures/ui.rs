use rnkit_test::ui::App;

#[rnkit_test::ui]
fn packaged_images(app: &App) {
    app.expect_text("Morning");
    app.button("Evening").press();
    app.expect_text("Twilight");
    app.button("Return").press();
    app.expect_text("Back at dawn");
}

#[rnkit_test::ui]
fn picture_pixels(app: &App) {
    app.expect_text("Morning");
    app.element("landscape").expect_snapshot("sunrise");
    app.button("Evening").press();
    app.expect_text("Twilight");
    app.element("landscape").expect_snapshot("sunset");
    app.button("Return").press();
    app.expect_text("Back at dawn");
    app.element("landscape").expect_snapshot("restored");
}
