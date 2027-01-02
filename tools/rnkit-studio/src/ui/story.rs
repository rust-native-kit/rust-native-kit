//! What people say, items and quests. Shown while no object is selected.
use super::*;
use rnkit_studio::{StoryFile, check_story};

fn file(ui: Ui, files: Vec<StoryFile>, at: usize) -> impl View {
    let StoryFile { id, text, .. } = files[at].clone();
    let name = id.clone();
    let old = text.clone();
    brain::editor(
        ui,
        None,
        text,
        "item, quest, talk and achievement. Two spaces for each level.",
        330,
        move |text: &str| check_story(&files, &name, text),
        ("Save", move |text| {
            ui.send(Command::SaveStory(id.clone(), old.clone(), text))
        }),
    )
}
pub(super) fn panel(ui: Ui) -> impl View {
    let chosen = ui.story;
    let files = move || ui.snapshot.with(|s| s.library.stories.clone());
    col! {
        row!{
            glyph(Glyph::Route,15,QUIET),headline("Story").grow(1),
            caption("New file").width(66).height(22).on_press(move||ui.send(Command::AddStory))
        }.gap(7).fill_width().height(30).padding_x(12).background(BAR),
        scroll_view(switch_view(move||(files(),chosen.get()),move|(files,at)|{
            let at=at.min(files.len().saturating_sub(1));
            let names:Vec<_>=files.iter().map(|f|f.id.clone()).collect();
            let some=!files.is_empty();
            col!{
                row!{}.children(names.into_iter().enumerate().map(move|(i,name)|
                    button(text(name).font_size(11).lines(1).ellipsis())
                        .height(22).padding_x(8).radius(4).foreground(INK)
                        .background(if i==at {ACTIVE} else {TILE})
                        .on_press(move||chosen.set(i))
                )).gap(5).padding_x(12).fill_width(),
                when(move||some,move||file(ui,files.clone(),at))
                    .otherwise(||row!{small("Talks, items and quests in one text. New file adds an example.")
                        .height(40)}.padding_x(12)).fill_width()
            }.gap(8).fill_width()
        }).fill_width()).vertical().fill_width().grow(1)
    }
    .gap(8)
    .fill_width()
}
