use rnkit_test::ui::App;

#[rnkit_test::ui]
fn bounded_pages(app: &App) {
    let check = |title: &str, margin: u16| {
        app.expect_text(title);
        let width = 284 - margin * 2;
        app.element("caption").within(2).expect_size(width, 40);
        app.element("paper")
            .within(2)
            .expect_size(width, 280 - margin * 2);
        app.element("paper").within(2).expect_below("caption", 0);
    };
    check("First", 0);
    app.button("Open").press();
    check("Detail", 0);
    app.button("Inset").press();
    check("Detail", 12);
    app.button("Two").press();
    check("Second", 12);
    app.button("Full").press();
    check("Second", 0);
    app.button("One").press();
    check("Detail", 0);
    app.button("Close").press();
    check("First", 0);
}
