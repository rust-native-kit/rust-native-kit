use crate::{Progress, Story};
use std::{borrow::Cow, collections::BTreeMap};

/// Sentences of one language, by the sentence the game was written with.
///
/// The file is a JSON object such as `{"Herb": "약초"}`. A sentence that is
/// not in it appears as it was written, so a game can be played before its
/// translation is complete.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Texts(BTreeMap<String, String>);
impl Texts {
    pub fn parse(json: &[u8]) -> Result<Self, String> {
        let value = rnkit_game_save::unique_json(json).map_err(|e| e.to_string())?;
        serde_json::from_value(value).map(Self).map_err(|_| {
            "A translation is a list such as {\"Herb\": \"약초\"} with text on both sides.".into()
        })
    }
    /// The translation, or the sentence itself if there is none yet.
    pub fn get<'a>(&'a self, text: &'a str) -> &'a str {
        match self.0.get(text) {
            Some(found) if !found.is_empty() => found,
            _ => text,
        }
    }
    /// Translate, then put numbers in: `You have {gold} gold.`
    pub fn fill<'a>(&'a self, text: &'a str, story: &Story, progress: &Progress) -> Cow<'a, str> {
        fill(self.get(text), |name| {
            Some(progress.get(story, name).to_string())
        })
    }
    /// The file for a translator: every sentence, with what is there already.
    pub fn template(&self, story: &Story) -> String {
        let all: BTreeMap<_, _> = story
            .sentences()
            .into_iter()
            .map(|text| (text, self.0.get(text).map_or("", String::as_str)))
            .collect();
        serde_json::to_string_pretty(&all).expect("text") + "\n"
    }
    /// Sentences that have no translation yet.
    pub fn missing<'a>(&self, story: &'a Story) -> Vec<&'a str> {
        let mut all = story.sentences();
        all.retain(|text| self.0.get(*text).is_none_or(String::is_empty));
        all
    }
}
/// Replace each `{name}`. Other braces stay.
fn fill(text: &str, value: impl Fn(&str) -> Option<String>) -> Cow<'_, str> {
    if !text.contains('{') {
        return text.into();
    }
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let name = rest[1..].split_once('}').map(|(name, _)| name);
        let is_name =
            |n: &&str| !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_');
        match name.filter(is_name).and_then(|n| Some((n, value(n)?))) {
            Some((name, value)) => {
                out.push_str(&value);
                rest = &rest[name.len() + 2..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out.into()
}
