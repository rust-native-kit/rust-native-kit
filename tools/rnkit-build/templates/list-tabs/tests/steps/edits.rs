use rnkit_test::ui::App;

pub fn verify(app: &App) {
    let next = || app.button("Next").press();
    let pick = |id, n| {
        app.button(&format!("Row {id}")).press();
        app.expect_text(format!("Picked {id} x{n}"));
    };
    let below = |id, other| {
        app.element(&format!("entry-{id}"))
            .within(2)
            .expect_below(&format!("entry-{other}"), 0);
    };
    let first = |id| {
        app.element(&format!("entry-{id}"))
            .within(2)
            .expect_below("result", 8);
    };

    next();
    first(50000);
    pick(50000, 1);
    next();
    first(50000);
    below(100001, 50000);
    below(100002, 100001);
    pick(100001, 1);
    pick(50000, 2);
    next();
    first(50000);
    below(100002, 50000);
    below(50001, 100002);
    below(100001, 50001);
    pick(100001, 2);
    next();
    first(50000);
    app.element("entry-100002")
        .within(2)
        .expect_below("entry-50000", 64);
    pick(50000, 3);
    next();
    app.element("entry-100002")
        .within(2)
        .expect_below("result", 72);
    pick(100000, 1);
    next();
    first(100002);
    pick(100001, 3);
    next();
    below(50002, 50001);
    pick(50002, 1);
    next();
    app.expect_text("Step 8");
    next();
    first(100001);
    pick(100001, 1);
    below(55, 100001);
    pick(55, 1);
}
