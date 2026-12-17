use rnkit_test::ui::App;

#[rnkit_test::ui]
fn list_viewport(app: &App) {
    let list = app.element("viewport").within(2);
    // Native scrollbars may take space on the trailing edge of a cell.
    let row = |id| app.element(id).within(18);
    list.expect_size(264, 248);
    row("entry-5").expect_width(264);
    app.button("Row 5").press();
    app.expect_text("Picked 5");
    app.button("Size").press();
    list.expect_size(216, 200);
    row("entry-5").expect_width(216);
    app.button("End").press();
    app.button("Row 99999").press();
    app.expect_text("Picked 99999");
    app.button("Size").press();
    list.expect_size(264, 248);
    row("entry-99999").expect_width(264);
    app.button("Add").press();
    app.button("Row 100000").press();
    app.expect_text("Picked 100000");
}
