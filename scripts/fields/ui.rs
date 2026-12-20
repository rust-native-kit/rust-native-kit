use rnkit_test::ui::App;

#[rnkit_test::ui]
fn edit_entry(app: &App) {
    let title = app.field("note.title");
    let body = app.field("note.body");
    app.expect_text("Draft");
    app.expect_text("Title · 0");
    app.button("Save").expect_disabled();
    title.fill("봄 12");
    title.expect_value("봄 12");
    title.expect_focused();
    app.expect_text("Title · 4");
    app.button("Save").expect_enabled();
    title.fill("수요일");
    title.expect_value("수요일");
    app.expect_text("Title · 3");
    body.fill("one\ntwo");
    body.expect_value("one\ntwo");
    body.expect_focused();
    app.expect_text("Lines · 2");
    title.expect_value("수요일");
    body.clear();
    body.expect_value("");
    app.expect_text("Lines · 0");
    app.button("Save").press();
    app.expect_text("Saved · 수요일");
    app.button("Save").expect_disabled();
    app.expect_text("Title · 0");
}

#[rnkit_test::ui]
fn submit_entry(app: &App) {
    let title = app.field("note.title");
    app.expect_text("Draft");
    title.fill("spring");
    title.expect_value("spring");
    app.expect_text("Title · 6");
    title.expect_focused();
    title.submit();
    app.expect_text("Sent 1 · spring");
    app.expect_text("Title · 0");
    app.button("Save").expect_disabled();
    title.fill("봄 12");
    title.expect_value("봄 12");
    app.expect_text("Title · 4");
    title.expect_focused();
    title.submit();
    app.expect_text("Sent 2 · 봄 12");
    app.expect_text("Title · 0");
    app.button("Save").expect_disabled();
}

#[rnkit_test::ui]
fn editor_focus(app: &App) {
    let title = app.field("note.title");
    let body = app.field("note.body");
    title.fill("Spring");
    title.expect_focused();
    body.fill("Note");
    title.expect_unfocused();
    body.expect_focused();
    title.expect_value("Spring");
    if matches!(
        app.target(),
        rnkit_test::ui::Target::Android | rnkit_test::ui::Target::Ios
    ) {
        app.button("Save").tap();
        app.expect_text("Saved · Spring");
        body.expect_unfocused();
        title.expect_unfocused();
    }
}
