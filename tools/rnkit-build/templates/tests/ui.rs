// Run this scenario on the selected platform with `rnkit test reader_pages --target __FIRST__`.
// Each assertion and press uses a newly located native element.
use rnkit_test::ui::App;

#[rnkit_test::ui]
fn reader_pages(app: &App) {
    let previous = app.button("Previous page");
    let next = app.button("Next page");
    app.expect_text("1 / 12");
    previous.expect_disabled();
    next.expect_enabled();
    for page in 2..=12 {
        next.press();
        app.expect_text(format!("{page} / 12"));
    }
    next.expect_disabled();
    previous.expect_enabled();
    previous.press();
    app.expect_text("11 / 12");
    next.expect_enabled();
}
