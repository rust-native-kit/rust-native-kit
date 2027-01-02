//! A conversation in the widgets of a scene.
use crate::{
    TickRate,
    scene::{SceneError, ScenePlayer, SceneResult},
    story::{Book, Progress, Talk},
    ui::{WidgetId, WidgetTree, reveal, rich_text},
};

/// Shows a [`Talk`] in a panel that was made in Studio.
///
/// The panel holds a label `Line`, and if wanted a label `Speaker` and buttons
/// `Choice 1`, `Choice 2` and so on. If the panel itself is a button, a press
/// on it goes on. The panel is hidden while nobody talks.
#[derive(Clone, Debug)]
pub struct TalkBox {
    panel: WidgetId,
    line: WidgetId,
    speaker: Option<WidgetId>,
    choices: Vec<WidgetId>,
    talk: Option<Talk>,
    /// Letters that are seen of the sentence.
    shown: f32,
    /// Letters per second. 0 shows a sentence at once.
    pub speed: f32,
    fresh: bool,
    /// The key for Interact was pressed, whatever has the focus.
    key: bool,
}
impl TalkBox {
    pub fn bind(player: &mut ScenePlayer, panel: &str, book: &Book) -> SceneResult<Self> {
        let mut ui = player.ui_mut();
        let id = ui.id(panel).map_err(SceneError::Lookup)?;
        let line = ui.find(id, "Line").ok_or_else(|| {
            SceneError::Lookup(format!("Put a label named \"Line\" into {panel:?}."))
        })?;
        let names = (1..).map(|n| format!("Choice {n}"));
        let choices: Vec<_> = names.map_while(|name| ui.find(id, &name)).collect();
        let most = book.story.most_choices();
        if choices.len() < most {
            return Err(SceneError::Lookup(format!(
                "The story has {most} choices at once, and {panel:?} has {} buttons for them. Add \"Choice {}\".",
                choices.len(),
                choices.len() + 1
            )));
        }
        let speaker = ui.find(id, "Speaker");
        ui.set_visible(id, false).map_err(wrong)?;
        Ok(Self {
            panel: id,
            line,
            speaker,
            choices,
            talk: None,
            shown: 0.,
            speed: 40.,
            fresh: false,
            key: false,
        })
    }
    /// The usual panel, named `Dialogue`, if the scene has one.
    pub fn find(player: &mut ScenePlayer, book: &Book) -> SceneResult<Option<Self>> {
        match player.ui().id("Dialogue") {
            Ok(_) => Self::bind(player, "Dialogue", book).map(Some),
            Err(_) => Ok(None),
        }
    }
    /// Everything a game with [`Talker`](crate::scene::Talker)s needs in a
    /// tick, after the scene: begins their talks, lets the hero stand still
    /// meanwhile, and goes on. Returns the words of `tell`.
    pub fn follow(
        &mut self,
        player: &mut ScenePlayer,
        book: &Book,
        progress: &mut Progress,
        interact: bool,
        rate: TickRate,
    ) -> SceneResult<Vec<String>> {
        let busy = self.is_open();
        let wanted = player.take_talk(interact && !busy);
        let wanted = player.take_cutscene_talk().or(wanted);
        if let Some(name) = wanted.filter(|_| !busy)
            && !self.open(&name, book, progress)
            && book.story.talks().all(|talk| talk != name)
        {
            return Err(SceneError::Lookup(format!(
                "A talker wants to say {name:?}, which is not in the story."
            )));
        }
        // Without a focus in the panel the key goes on by itself.
        self.key = busy && interact && !self.focused(player.ui());
        let told = self.step(player, book, progress, rate)?;
        if busy != self.is_open() {
            player.hold_character(!busy);
        }
        if !self.is_open() {
            player.cutscene_goes_on();
        }
        Ok(told)
    }
    /// Begin a talk of the story. False if there is none of this name, or
    /// another one is not over yet.
    pub fn open(&mut self, name: &str, book: &Book, progress: &mut Progress) -> bool {
        if self.is_open() {
            return false;
        }
        self.talk = Talk::begin(&book.story, name, progress);
        self.turn();
        self.talk.is_some()
    }
    /// Show a conversation that was saved.
    pub fn resume(&mut self, talk: Talk) {
        self.talk = Some(talk);
        self.turn();
    }
    /// For a save file.
    pub fn talk(&self) -> Option<&Talk> {
        self.talk.as_ref()
    }
    /// A game usually lets its hero stand still meanwhile.
    pub fn is_open(&self) -> bool {
        self.talk.as_ref().is_some_and(|talk| talk.page().is_some())
    }
    fn focused(&self, ui: &WidgetTree) -> bool {
        let own = |id| id == self.panel || self.choices.contains(&id);
        ui.focused().is_some_and(own)
    }
    fn turn(&mut self) {
        self.shown = 0.;
        self.fresh = true;
    }
    /// Call once per tick, after the scene. Returns the words of `tell`.
    pub fn step(
        &mut self,
        player: &mut ScenePlayer,
        book: &Book,
        progress: &mut Progress,
        rate: TickRate,
    ) -> SceneResult<Vec<String>> {
        let Some(talk) = &mut self.talk else {
            return Ok(Vec::new());
        };
        let mut ui = player.ui_mut();
        let clicked = self.choices.iter().position(|id| ui.clicked(*id));
        let key = std::mem::take(&mut self.key);
        let pressed = ui.clicked(self.panel) || key;
        let length = talk.page().map_or(0, |page| {
            let text = book.fill(&page.text, progress);

            rich_text(&text).map_or(text.chars().count(), |r| r.text.chars().count())
        });
        let whole = self.shown >= length as f32;
        let turned = match clicked {
            // The widgets still show the page before in the tick of a turn.
            _ if self.fresh => false,
            Some(choice) => talk.choose(&book.story, choice, progress),
            None if pressed && !whole => {
                self.shown = f32::MAX;
                false
            }
            None => pressed && talk.next(&book.story, progress),
        };
        let told = talk.take_told();
        if turned {
            self.turn();
        }
        let Some(page) = self.talk.as_ref().and_then(Talk::page) else {
            self.talk = None;
            ui.set_visible(self.panel, false).map_err(wrong)?;
            return Ok(told);
        };
        self.shown += if self.speed > 0. {
            self.speed * rate.delta()
        } else {
            f32::MAX
        };
        let text = book.fill(&page.text, progress);
        let plain = rich_text(&text).map_or(text.chars().count(), |r| r.text.chars().count());
        let whole = self.shown >= plain as f32;
        let seen = if whole {
            text.into_owned()
        } else {
            reveal(&text, self.shown as usize)
        };
        let label = |ui: &mut WidgetTree, id, text: &str| ui.set_label(id, text).map_err(wrong);
        label(&mut ui, self.line, &seen)?;
        if let Some(id) = self.speaker {
            label(&mut ui, id, &book.fill(&page.speaker, progress))?;
            ui.set_visible(id, !page.speaker.is_empty())
                .map_err(wrong)?;
        }
        for (i, id) in self.choices.iter().enumerate() {
            // Nobody chooses by accident while the sentence is still written.
            let choice = page.choices.get(i).filter(|_| whole);
            ui.set_visible(*id, choice.is_some()).map_err(wrong)?;
            if let Some(choice) = choice {
                label(&mut ui, *id, &book.fill(&choice.text, progress))?;
                ui.set_enabled(*id, choice.allowed).map_err(wrong)?;
            }
        }
        if key && whole && !page.choices.is_empty() {
            ui.focus(self.choices.first().copied());
        }
        if self.fresh {
            ui.set_visible(self.panel, true).map_err(wrong)?;
            self.fresh = false;
        }
        Ok(told)
    }
}
fn wrong(error: impl std::fmt::Display) -> SceneError {
    SceneError::Lookup(error.to_string())
}
