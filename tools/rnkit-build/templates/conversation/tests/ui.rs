use rnkit_test::ui::App;

#[rnkit_test::ui]
fn conversation(app: &App) {
    let draft = app.field("inbox-draft");
    let send = app.button("Send");
    let message = app
        .button("Sky, 17:21, The evening clouds are lovely")
        .test_id("message-1000001");

    app.expect_text("100,000 messages");
    send.expect_disabled();
    draft.fill("river27");
    draft.expect_value("river27");
    draft.expect_focused();
    send.expect_enabled();
    app.button("Earlier").press();
    app.expect_text("100,100 messages");
    draft.expect_value("river27");

    message.press();
    app.expect_text("Walk notes");
    app.button("Go back").press();
    draft.expect_value("river27");
    message.press();
    app.button("Save").press();
    app.button("Saved").press();
    app.expect_text("Last saved message");
    app.expect_text("The evening clouds are lovely");
    app.button("Chat").press();
    draft.expect_value("river27");
    send.press();
    app.expect_text("100,101 messages");
    // XCTest cannot distinguish a placeholder from literal user input.
    // In that case verify the dependent action and the active tab instead.
    if app.target() == rnkit_test::ui::Target::Ios {
        app.button("Chat").expect_disabled();
    } else {
        draft.expect_value("");
    }
    send.expect_disabled();
    app.button("Me, 04:00, river27")
        .test_id("message-1100000")
        .press();
    app.expect_text("river27");
    app.button("Go back").press();
}

#[rnkit_test::ui]
fn send_from_keyboard(app: &App) {
    let draft = app.field("inbox-draft");
    let send = app.button("Send");
    app.expect_text("100,000 messages");
    draft.fill("river");
    draft.expect_value("river");
    draft.expect_focused();
    send.expect_enabled();
    draft.submit();
    app.expect_text("100,001 messages");
    send.expect_disabled();
    app.button("Me, 04:00, river")
        .test_id("message-1100000")
        .press();
    app.expect_text("river");
    app.button("Go back").press();
    app.expect_text("100,001 messages");
}
