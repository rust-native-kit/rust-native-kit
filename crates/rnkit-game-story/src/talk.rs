use crate::{Progress, Step, Story};
use serde::{Deserialize, Serialize};

/// What is on the screen of a conversation. Nothing is translated yet.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page {
    /// Empty if nobody in particular says it.
    pub speaker: String,
    pub text: String,
    /// Empty if the player only goes on.
    pub choices: Vec<Choice>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    pub text: String,
    /// False if its condition does not hold. Show it gray, or not at all.
    pub allowed: bool,
    to: usize,
}

/// A running conversation. Can be part of a save file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Talk {
    name: String,
    at: usize,
    page: Option<Page>,
    told: Vec<String>,
}
impl Talk {
    /// More steps without a page are a story that goes around in circles.
    const STEPS: usize = 10_000;

    /// None if there is no such talk.
    pub fn begin(story: &Story, name: &str, progress: &mut Progress) -> Option<Self> {
        story.talks.get(name)?;
        let mut talk = Self {
            name: name.into(),
            at: 0,
            page: None,
            told: Vec::new(),
        };
        talk.run(story, progress);
        Some(talk)
    }
    /// None when the conversation is over.
    pub fn page(&self) -> Option<&Page> {
        self.page.as_ref()
    }
    /// The words of `tell` since the last call, for the code of the game.
    pub fn take_told(&mut self) -> Vec<String> {
        std::mem::take(&mut self.told)
    }
    /// Go on. Does nothing while the player has to choose.
    pub fn next(&mut self, story: &Story, progress: &mut Progress) -> bool {
        if self.page.as_ref().is_none_or(|p| !p.choices.is_empty()) {
            return false;
        }
        self.run(story, progress);
        true
    }
    /// Take a choice of the page, from 0. Does nothing if it is not allowed.
    pub fn choose(&mut self, story: &Story, choice: usize, progress: &mut Progress) -> bool {
        let choice = self.page.as_ref().and_then(|p| p.choices.get(choice));
        let Some(to) = choice.filter(|c| c.allowed).map(|c| c.to) else {
            return false;
        };
        self.at = to;
        self.run(story, progress);
        true
    }
    /// Up to the next page. Choices right after a sentence share its page.
    fn run(&mut self, story: &Story, progress: &mut Progress) {
        let mut page = None::<Page>;
        for _ in 0..Self::STEPS {
            let steps = story.talks.get(&self.name);
            // A save file of an older version of the story ends here.
            let Some(step) = steps.and_then(|steps| steps.get(self.at)) else {
                break;
            };
            if page.is_some() && !matches!(step, Step::Choose(_) | Step::Jump(_)) {
                self.page = page;
                return;
            }
            self.at += 1;
            match step {
                Step::Say { speaker, text } => {
                    page = Some(Page {
                        speaker: speaker.clone(),
                        text: text.clone(),
                        choices: Vec::new(),
                    });
                }
                Step::Choose(offers) => {
                    let mut with = page.unwrap_or_default();
                    with.choices = offers
                        .iter()
                        .map(|offer| Choice {
                            text: offer.text.clone(),
                            allowed: progress.holds(story, &offer.tests),
                            to: offer.to,
                        })
                        .collect();
                    self.page = Some(with);
                    return;
                }
                Step::Unless(tests, to) => {
                    if !progress.holds(story, tests) {
                        self.at = *to;
                    }
                }
                Step::Jump(to) => self.at = *to,
                Step::Set(name, value) => progress.set(story, name, *value),
                Step::Add(name, amount) => {
                    progress.add(story, name, *amount);
                }
                Step::Start(quest) => {
                    progress.start(story, quest);
                }
                Step::Finish(quest) => {
                    progress.finish(story, quest);
                }
                Step::Tell(words) => self.told.push(words.clone()),
                Step::Talk(name) => {
                    self.name.clone_from(name);
                    self.at = 0;
                }
                Step::End => break,
            }
        }
        // Say the last sentence, and be over after it.
        self.at = usize::MAX;
        self.page = page;
    }
}
