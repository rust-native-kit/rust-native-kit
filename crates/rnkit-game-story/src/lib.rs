//! What a game tells and what the player owns, written as plain text.
//!
//! ```
//! # use rnkit_game_story::{Story, Progress, Talk};
//! let story = Story::parse("
//! item herb \"Herb\"
//!   stack 20
//!
//! quest herbs \"Herbs for the elder\"
//!   need herb 3
//!   give gold 50
//!
//! talk elder
//!   if herbs.ready
//!     Elder: Thank you!
//!     finish herbs
//!     end
//!   Elder: Could you bring me three herbs?
//!   > Of course.
//!     start herbs
//!   > Not today.
//!     Elder: What a pity.
//! ").unwrap();
//! let mut progress = Progress::default();
//! let mut talk = Talk::begin(&story, "elder", &mut progress).unwrap();
//! assert_eq!(talk.page().unwrap().text, "Could you bring me three herbs?");
//! talk.choose(&story, 0, &mut progress);
//! assert!(talk.page().is_none() && progress.is_active("herbs"));
//! progress.add(&story, "herb", 3);
//! Talk::begin(&story, "elder", &mut progress).unwrap();
//! ```
//!
//! [`Story`] is the text that never changes, [`Progress`] is what a save file
//! holds. Neither needs a window, so a test can play through a whole story.
mod parse;
mod progress;
mod scores;
pub use scores::{Score, Scores};
mod talk;
mod texts;
pub use progress::{Delivery, Progress, Stack};
pub use talk::{Choice, Page, Talk};
pub use texts::Texts;

use std::{collections::BTreeMap, fmt};

/// A mistake in the text, with the line it is on, from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryError {
    /// Empty for a story that was given as one text.
    pub file: String,
    pub line: usize,
    pub message: String,
}
impl fmt::Display for StoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.file.is_empty() {
            write!(f, "{} · ", self.file)?;
        }
        write!(f, "Line {}: {}.", self.line, self.message)
    }
}
impl std::error::Error for StoryError {}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub title: String,
    pub about: String,
    /// Asset ID of an image. Empty for none.
    pub icon: String,
    /// How many share one place in the bag.
    pub stack: u32,
    /// Numbers of the game, such as `heal`.
    pub values: BTreeMap<String, i64>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Quest {
    pub title: String,
    pub about: String,
    pub needs: Vec<Test>,
    /// Given when it is finished.
    pub gives: Vec<(String, i64)>,
    /// What the needs ask for goes away when it is finished.
    pub takes: bool,
}
/// Something that is sold in a store, by the ID it has there.
#[derive(Clone, Debug, PartialEq)]
pub struct Product {
    pub title: String,
    pub gives: Vec<(String, i64)>,
    /// Bought once and kept, such as a game without ads. Otherwise it can be
    /// bought again and again.
    pub keep: bool,
}
/// Reached once and kept. Seen in a list with the others.
#[derive(Clone, Debug, PartialEq)]
pub struct Achievement {
    pub title: String,
    pub about: String,
    pub icon: String,
    pub needs: Vec<Test>,
    /// The list shows it only after it was reached.
    pub secret: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compare {
    Less,
    AtMost,
    Equal,
    Not,
    AtLeast,
    More,
}
/// A number of the progress against a fixed one.
#[derive(Clone, Debug, PartialEq)]
pub struct Test {
    pub name: String,
    pub compare: Compare,
    pub than: i64,
}
impl Test {
    pub fn holds(&self, value: i64) -> bool {
        match self.compare {
            Compare::Less => value < self.than,
            Compare::AtMost => value <= self.than,
            Compare::Equal => value == self.than,
            Compare::Not => value != self.than,
            Compare::AtLeast => value >= self.than,
            Compare::More => value > self.than,
        }
    }
}
/// A step of a conversation. Jumps are positions in the list of its talk.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Step {
    Say {
        speaker: String,
        text: String,
    },
    /// Choices that belong together, each with the place where it goes on.
    Choose(Vec<Offer>),
    /// Go on after this step, or there if a test fails.
    Unless(Vec<Test>, usize),
    Jump(usize),
    Set(String, i64),
    Add(String, i64),
    Start(String),
    Finish(String),
    Tell(String),
    Talk(String),
    End,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Offer {
    pub(crate) text: String,
    pub(crate) tests: Vec<Test>,
    pub(crate) to: usize,
}

/// Everything that was written. See the documentation of the crate.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Story {
    pub items: BTreeMap<String, Item>,
    pub quests: BTreeMap<String, Quest>,
    pub achievements: BTreeMap<String, Achievement>,
    pub products: BTreeMap<String, Product>,
    pub(crate) talks: BTreeMap<String, Vec<Step>>,
}
impl Story {
    pub const BYTES: usize = 4 * 1024 * 1024;
    /// Images of the items, to load them with the game.
    pub fn icons(&self) -> impl Iterator<Item = &str> {
        let items = self.items.values().map(|item| item.icon.as_str());
        let icons = items.chain(self.achievements.values().map(|a| a.icon.as_str()));
        icons.filter(|icon| !icon.is_empty())
    }
    /// The most choices that are on the screen at once.
    pub fn most_choices(&self) -> usize {
        let steps = self.talks.values().flatten();
        let counts = steps.map(|step| match step {
            Step::Choose(offers) => offers.len(),
            _ => 0,
        });
        counts.max().unwrap_or(0)
    }
    pub fn talks(&self) -> impl Iterator<Item = &str> {
        self.talks.keys().map(String::as_str)
    }
    /// Every sentence a player can read, once, to hand to a translator.
    pub fn sentences(&self) -> Vec<&str> {
        let mut seen = std::collections::BTreeSet::new();
        let mut all = Vec::new();
        let mut add = |text| {
            if !str::is_empty(text) && seen.insert(text) {
                all.push(text);
            }
        };
        for item in self.items.values() {
            add(item.title.as_str());
            add(&item.about);
        }
        for quest in self.quests.values() {
            add(&quest.title);
            add(&quest.about);
        }
        for achievement in self.achievements.values() {
            add(&achievement.title);
            add(&achievement.about);
        }
        for step in self.talks.values().flatten() {
            match step {
                Step::Say { speaker, text } => {
                    add(speaker);
                    add(text);
                }
                Step::Choose(offers) => offers.iter().for_each(|o| add(&o.text)),
                _ => {}
            }
        }
        all
    }
}
