use rnkit_test::ui::App;
#[path = "steps/edits.rs"]
mod edits_ui;
#[path = "steps/offset.rs"]
mod offset_ui;
#[path = "steps/scroll.rs"]
mod scroll_ui;

// Each scenario starts with the Edit tab selected. Share the checks
// with the combined scenario, but always open the right tab first.
#[rnkit_test::ui]
fn list_edits(app: &App) {
    edits_ui::verify(app);
}

#[rnkit_test::ui]
fn list_offset(app: &App) {
    app.button("Fix").press();
    offset_ui::verify(app);
}

#[rnkit_test::ui]
fn scroll_axes(app: &App) {
    app.button("Pan").press();
    scroll_ui::verify(app);
}

#[rnkit_test::ui]
fn reading_positions(app: &App) {
    edits_ui::verify(app);
    app.button("Fix").press();
    offset_ui::verify(app);
    app.button("Pan").press();
    scroll_ui::verify(app);
    app.button("List").press();
    let list = app.element("cells");
    let third = app.element("cell-3").within(2);
    third.expect_below("choice", 104);
    list.scroll_down();
    third.expect_below("choice", 56);
    app.button("Cell 6").press();
    app.expect_text("Choice 6");
    app.button("Edit").press();
    app.expect_text("Step 9");
    app.expect_text("Picked 55 x1");
    app.button("Row 55").press();
    app.expect_text("Picked 55 x2");
    app.button("Fix").press();
    app.element("entry-50000")
        .within(2)
        .expect_below("result", 56);
    app.button("List").press();
    app.expect_text("Choice 6");
    third.expect_below("choice", 56);
    list.scroll_up();
    third.expect_below("choice", 104);
    app.button("Cell 1").press();
    app.expect_text("Choice 1");
}

#[rnkit_test::ui]
fn swapping(app: &App) {
    app.button("Row 1").press();
    app.expect_text("Picked 1 x1");
    for n in 2..=33 {
        app.button("Fix").press();
        // Both tabs contain a "Step 0" label. Only the selected page
        // should be reachable by accessibility and the test driver.
        app.expect_text("Step 0");
        app.button("Edit").press();
        app.expect_text(format!("Picked 1 x{}", n - 1));
        app.button("Row 1").press();
        app.expect_text(format!("Picked 1 x{n}"));
    }
}
