use rnkit_test::ui::App;

#[rnkit_test::ui]
fn story_routes(app: &App) {
    app.button("Read story").press();
    app.expect_text("A walk along the river");
    app.button("Finish reading").press();
    app.expect_text("Weekend reading");
    app.button("Saved").press();
    app.expect_text("The reading list is empty");
    app.button("Open featured story").press();
    app.expect_text("A walk along the river");
    app.button("Finish reading").press();
    app.expect_text("Weekend reading");
}
