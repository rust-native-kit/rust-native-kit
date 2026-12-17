use rnkit_test::ui::App;

#[rnkit_test::ui]
fn story_notes(app: &App) {
    let draft = app.field("reading-note");
    app.button("Read story").press();
    draft.fill("river42");
    draft.expect_focused();
    draft.expect_value("river42");
    app.button("Options").press();
    app.expect_text("Reading options");
    app.button("Done").press();
    app.expect_text("A walk along the river");
    draft.expect_value("river42");
    app.button("Finish reading").press();
    app.expect_text("Weekend reading");
}
