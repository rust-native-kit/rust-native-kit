use rnkit_test::ui::App;

#[rnkit_test::ui]
fn conversation(app: &App) {
    let draft = app.field("inbox-draft");
    let send = app.button("전송");
    let message = app
        .button("하늘, 17:21, 저녁 구름이 예쁘다")
        .test_id("message-1000001");

    app.expect_text("100,000개");
    send.expect_disabled();
    draft.fill("river27");
    draft.expect_value("river27");
    draft.expect_focused();
    send.expect_enabled();
    app.button("이전 대화").press();
    app.expect_text("100,100개");
    draft.expect_value("river27");

    message.press();
    app.expect_text("산책 기록");
    app.button("돌아가기").press();
    draft.expect_value("river27");
    message.press();
    app.button("보관하기").press();
    app.button("보관함").press();
    app.expect_text("마지막으로 보관한 문장");
    app.expect_text("저녁 구름이 예쁘다");
    app.button("대화").press();
    draft.expect_value("river27");
    send.press();
    app.expect_text("100,101개");
    // XCTest cannot distinguish a placeholder from literal user input.
    // In that case verify the dependent action and the active tab instead.
    if app.target() == rnkit_test::ui::Target::Ios {
        app.button("대화").expect_disabled();
    } else {
        draft.expect_value("");
    }
    send.expect_disabled();
    app.button("나, 04:00, river27")
        .test_id("message-1100000")
        .press();
    app.expect_text("river27");
    app.button("돌아가기").press();
}

#[rnkit_test::ui]
fn send_from_keyboard(app: &App) {
    let draft = app.field("inbox-draft");
    let send = app.button("전송");
    app.expect_text("100,000개");
    draft.fill("river");
    draft.expect_value("river");
    draft.expect_focused();
    send.expect_enabled();
    draft.submit();
    app.expect_text("100,001개");
    send.expect_disabled();
    app.button("나, 04:00, river")
        .test_id("message-1100000")
        .press();
    app.expect_text("river");
    app.button("돌아가기").press();
    app.expect_text("100,001개");
}
