use rnkit_test::ui::{App, Target};

#[rnkit_test::ui]
fn note_layout(app: &App) {
    // AppKit expands the accessibility frame by one point on each edge.
    // Keep the measurements in the report and constrain this allowance to macOS.
    let tolerance = if app.target() == Target::Macos { 2 } else { 1 };
    let header = app.element("note.header").within(tolerance);
    let cover = app.element("note.cover").within(tolerance);
    let title = app.element("note.title").within(tolerance);
    header.expect_size(196, 32);
    cover.expect_size(88, 36);
    title.expect_size(96, 36);
    cover.expect_below("note.header", 10);
    title.expect_right_of("note.cover", 12);
    app.button("Expand").press();
    title.expect_right_of("note.cover", 24);
    cover.expect_below("note.header", 10);
    app.button("Reset").press();
    title.expect_right_of("note.cover", 12);
}

#[rnkit_test::ui]
fn note_details(app: &App) {
    app.expect_text("Cover");
    app.element("note.header").expect_snapshot("header");
    app.button("Expand").press();
    app.element("note.title").within(2).expect_right_of("note.cover", 24);
    app.element("note.title").expect_snapshot("title");
}

#[rnkit_test::ui]
fn note_visuals(app: &App) {
    let tolerance = if app.target() == Target::Macos { 2 } else { 1 };
    let title = app.element("note.title").within(tolerance);
    title.expect_right_of("note.cover", 12);
    app.expect_snapshot("compact");
    app.button("Expand").press();
    title.expect_right_of("note.cover", 24);
    app.expect_snapshot("expanded");
}
