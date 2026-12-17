use rnkit_test::ui::{App, Target};

#[rnkit_test::ui]
fn fill_bounds(app: &App) {
    let tolerance = if app.target() == Target::Macos { 2 } else { 1 };
    let check = |name: &'static str| app.element(name).within(tolerance);
    let header = check("paper.heading");
    let inset = check("paper.inner");
    let side = check("paper.side");
    let fixed = check("paper.fixed");
    header.expect_size(248, 32);
    inset.expect_size(192, 32);
    side.expect_size(80, 52);
    fixed.expect_size(80, 32);
    app.button("Tight").press();
    header.expect_size(228, 32);
    inset.expect_size(192, 32);
    side.expect_size(80, 52);
    app.button("Reset").press();
    header.expect_size(248, 32);
}
