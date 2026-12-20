use rnkit_test::ui::{App, Target};

#[rnkit_test::ui]
fn bounds(app: &App) {
    app.element("ratio").expect_size(120, 80);
    let button = app.button("Activate");
    if matches!(app.target(), Target::Android | Target::Ios) {
        button.tap()
    } else {
        button.press()
    }
    app.expect_text("Activated");
}
