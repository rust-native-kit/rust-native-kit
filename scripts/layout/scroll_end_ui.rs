use rnkit_test::ui::App;

#[rnkit_test::ui]
fn scroll_end(app: &App) {
    let first = app.element("first");
    let footer = app.element("footer");
    let short = app.button("Short");
    let tall = app.button("Tall");

    // Initially the content fits exactly. Opening a keyboard alone should
    // leave a regular scroll view at the top.
    short.press();
    first.expect_below("header", 0);
    app.button("End").press();
    footer.expect_below("last", 0);
    tall.press();
    footer.expect_below("last", 0);
    short.press();
    footer.expect_below("last", 0);

    app.button("Top").press();
    tall.press();
    first.expect_below("header", 0);
    short.press();
    first.expect_below("header", 0);
}
