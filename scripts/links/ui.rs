use rnkit_test::ui::App;

#[rnkit_test::ui]
fn linked_pages(app: &App) {
    app.expect_text("Diary list");
    app.button("Open entry").press();
    app.expect_text("Entry 42");
    app.button("See photo").press();
    app.expect_text("봄 산책");
    app.button("Chat").press();
    app.expect_text("Chat list");
    app.button("Diary").press();
    app.expect_text("봄 산책");
    app.button("Open shared link").press();
    app.button("Close photo").press();
    app.expect_text("Entry 42");
    app.button("Close entry").press();
    app.expect_text("Diary list");
}
