use rnkit_test::ui::App;

#[rnkit_test::ui]
fn book_pages(app: &App) {
    app.expect_text("Pages 0");
    app.button("Add page").press();
    app.expect_text("Pages 1");
    app.button("Read entry").press();
    app.expect_text("Entry details");
    app.button("Back to book").press();
    app.expect_text("Pages 1");
    app.button("Show latest").press();
    app.expect_text("Already closed");
}

#[rnkit_test::ui]
fn single_scene(app: &App) {
    app.expect_text("Pages 0");
    app.button("Add page").press();
    app.button("New window").press();
    app.expect_text("Single window");
    app.expect_text("Pages 1");
    app.button("Read entry").press();
    app.expect_text("Entry details");
    app.button("Back to book").press();
    app.expect_text("Pages 1");
}
