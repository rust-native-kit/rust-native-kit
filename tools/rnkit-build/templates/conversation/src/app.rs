pub use crate::screens::inbox::inbox as app;

pub(crate) fn photo_urls() -> Vec<String> {
    (0..16).map(|i| format!("assets/walk/{i}.png")).collect()
}

#[cfg(test)]
mod tests {
    use rnkit_test::TestRenderer;
    use rust_native::{Edit, Runtime};

    #[test]
    fn return_sends_a_committed_message_only_once() {
        let mut ui = Runtime::new(TestRenderer::default());
        ui.mount(super::app());
        let draft = ui.renderer().with_test_id("inbox-draft").next().unwrap().id;
        let send = ui.renderer().buttons("Send").next().unwrap();
        assert!(!ui.press(send));
        ui.edit(draft, Edit::Commit("evening".into()));
        ui.edit(draft, Edit::Composing);
        assert!(!ui.press(draft));
        assert!(ui.renderer().labels().contains(&"100,000 messages"));
        ui.edit(draft, Edit::Commit("evening sky".into()));
        assert!(ui.press(draft));
        assert!(ui.renderer().labels().contains(&"100,001 messages"));

        // Return in the cleared field and a late button event cannot resend it.
        ui.press(draft);
        assert!(!ui.press(send));
        assert!(ui.renderer().labels().contains(&"100,001 messages"));
        ui.edit(draft, Edit::Commit("  ".into()));
        ui.press(draft);
        assert!(ui.renderer().labels().contains(&"100,001 messages"));
    }
}
