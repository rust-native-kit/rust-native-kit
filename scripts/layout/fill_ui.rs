use rnkit_test::ui::{App, Target};

#[rnkit_test::ui]
fn fill_bounds(app: &App) {
    let tolerance = if app.target() == Target::Macos { 2 } else { 1 };
    let check = |name: &'static str| app.element(name).within(tolerance);
    let header = check("paper.heading");
    let inset = check("paper.inner");
    let side = check("paper.side");
    let fixed = check("paper.fixed");
    let date = check("paper.date");
    let empty = check("paper.empty");
    header.expect_size(248, 32);
    inset.expect_size(192, 32);
    side.expect_size(80, 52);
    fixed.expect_size(80, 32);
    date.expect_size(248, 28);
    date.expect_below("paper.upcoming", 0);
    empty.expect_below("paper.date", 64);
    app.button("Tight").press();
    header.expect_size(228, 32);
    inset.expect_size(192, 32);
    side.expect_size(80, 52);
    date.expect_size(228, 28);
    date.expect_below("paper.upcoming", 0);
    empty.expect_below("paper.date", 64);
    app.button("Reset").press();
    header.expect_size(248, 32);
}
