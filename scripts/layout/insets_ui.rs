use rnkit_test::ui::App;

#[rnkit_test::ui]
fn content_insets(app: &App) {
    let check = |n: u16| {
        let width = 268 - n * 2;
        app.element("cover")
            .within(2)
            .expect_size(width, 96 - n * 2);
        app.element("title").within(2).expect_size(width, 28);
        app.element("summary").within(2).expect_size(width, 94);
        app.element("summary").within(2).expect_below("title", 4);
        app.element("tags")
            .within(2)
            .expect_size(272 - n * 2, 76 - n);
    };
    check(8);
    app.button("More").press();
    check(24);
    app.button("None").press();
    check(0);
    app.button("Reset").press();
    check(8);
}
