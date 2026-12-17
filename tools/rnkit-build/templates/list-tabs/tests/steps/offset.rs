use rnkit_test::ui::App;

pub fn verify(app: &App) {
    let row = app.element("entry-50000").within(2);
    // A fixed content offset lets rows move under the viewport. The gap
    // starts at 8 logical units and reflects the height of each edit above.
    for gap in [8, 40, 88, 8, 88, 8, 56] {
        app.button("Next").press();
        row.expect_below("result", gap);
    }
}
