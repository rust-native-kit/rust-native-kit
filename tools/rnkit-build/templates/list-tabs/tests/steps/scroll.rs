use rnkit_test::ui::App;

pub fn verify(app: &App) {
    let page = app.element("page");
    let tools = app.element("tools");
    app.expect_text("Top");
    app.expect_text("Left");
    page.scroll_down();
    app.expect_text("Bottom");
    app.expect_text("Left");
    tools.scroll_right();
    app.expect_text("Right");
    app.expect_text("Bottom");
    page.scroll_up();
    app.expect_text("Top");
    app.expect_text("Right");
    tools.scroll_left();
    app.expect_text("Left");
    app.expect_text("Top");
}
