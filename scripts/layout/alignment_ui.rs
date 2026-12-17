use rnkit_test::ui::App;

#[rnkit_test::ui]
fn label_positions(app: &App) {
    let title = app.element("sample.moving");
    let lines = app.element("sample.wrapped");
    app.expect_text("First");
    app.element("sample.default").expect_snapshot("plain");
    app.element("sample.explicit").expect_snapshot("explicit");
    title.expect_snapshot("start");
    lines.expect_snapshot("start-lines");
    app.button("Middle").press();
    app.expect_text("Second");
    title.expect_snapshot("center");
    lines.expect_snapshot("center-lines");
    app.button("End").press();
    app.expect_text("Third");
    title.expect_snapshot("end");
    lines.expect_snapshot("end-lines");
}
