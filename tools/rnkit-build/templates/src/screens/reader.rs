use crate::model::{PAGE_COUNT, move_page};
use rust_native::prelude::*;

const GAP: u16 = 12;
const BUTTON_HEIGHT: u16 = 48;

#[screen]
pub fn reader() -> impl View {
    let page = state(|| 1_u32);
    col! {
        text(move || format!("{} / {PAGE_COUNT}", page.get())),
        row! {
            button("Previous page")
                .min_height(BUTTON_HEIGHT)
                .enabled(move || page.get() > 1)
                .on_press(move || page.set(move_page(page.get(), -1))),
            button("Next page")
                .min_height(BUTTON_HEIGHT)
                .enabled(move || page.get() < PAGE_COUNT)
                .on_press(move || page.set(move_page(page.get(), 1))),
        }.gap(GAP),
    }
    .gap(GAP)
    .padding(GAP)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_native::{Command, Connections};

    #[test]
    fn changing_pages_keeps_the_same_controls_and_updates_the_boundary() {
        let ui = Connections::default();
        let (window, initial) = ui.open(reader());
        let find = |label: &str| {
            initial.iter().find_map(|op| match op {
                Command::Text(id, title) if &**title == label => Some(*id),
                _ => None,
            }).expect("screen label")
        };
        let first = format!("1 / {PAGE_COUNT}");
        let title = find(&first);
        let next = find("Next page");
        let previous = find("Previous page");
        assert!(initial.contains(&Command::Enabled(previous, false)));
        let delta = ui.press(window, next).unwrap();
        assert!(delta.contains(&Command::Text(title, format!("2 / {PAGE_COUNT}").into())));
        assert!(delta.contains(&Command::Enabled(previous, true)));
        assert!(delta.iter().all(|op| !matches!(op, Command::Create(..) | Command::Remove(_))));
        let delta = ui.press(window, previous).unwrap();
        assert!(delta.contains(&Command::Text(title, first.into())));
        assert!(delta.contains(&Command::Enabled(previous, false)));
        assert!(ui.close(window));
        assert!(ui.press(window, next).is_none());
    }
}
