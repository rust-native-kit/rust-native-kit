//! The story of a project with its languages.
use crate::{
    assets::{AssetId, Bundle, Payload, kind_paths},
    scene::{SceneError, SceneResult},
    story::{Progress, Story, Texts},
};
use std::{
    borrow::Cow,
    collections::BTreeMap,
    io::{Read, Seek},
    path::Path,
};

/// Every asset of kind `story` as one story, and every one of kind `texts`.
///
/// The name of a language is the end of its asset ID, `en` for `texts.en`.
#[derive(Clone, Debug, Default)]
pub struct Book {
    pub story: Story,
    languages: BTreeMap<String, Texts>,
    language: String,
    written: Texts,
}
impl Book {
    /// A story without a file, for example in a test.
    pub fn new(story: Story) -> Self {
        Self {
            story,
            ..Self::default()
        }
    }
    /// Empty for a project without a story.
    pub fn from_project(
        project: impl AsRef<Path>,
        manifest: impl AsRef<Path>,
    ) -> SceneResult<Self> {
        let (project, manifest) = (project.as_ref(), manifest.as_ref());
        let read = |kind| -> SceneResult<Vec<(AssetId, Vec<u8>)>> {
            let file = |e: std::io::Error| SceneError::File(e.to_string());
            let paths = kind_paths(project, manifest, kind).map_err(file)?;
            let load = |(id, path)| {
                let bytes = crate::save::read_bounded(path, Story::BYTES).map_err(file)?;
                Ok((id, bytes))
            };
            paths.into_iter().map(load).collect()
        };
        Self::from_parts(read("story")?, read("texts")?)
    }
    /// See [`Book::from_project`]. Reads a built asset package.
    pub fn from_bundle<R: Read + Seek>(bundle: &mut Bundle<R>) -> SceneResult<Self> {
        let (mut stories, mut texts) = (Vec::new(), Vec::new());
        let records: Vec<_> = bundle
            .index()
            .records()
            .filter(|r| matches!(r.payload, Payload::Story | Payload::Texts))
            .map(|r| (r.id.clone(), r.payload == Payload::Story))
            .collect();
        for (id, story) in records {
            let data = bundle
                .load(id.as_str())
                .map_err(|e| SceneError::File(e.to_string()))?;
            let list = if story { &mut stories } else { &mut texts };
            list.push((id, data.bytes));
        }
        Self::from_parts(stories, texts)
    }
    fn from_parts(
        stories: Vec<(AssetId, Vec<u8>)>,
        texts: Vec<(AssetId, Vec<u8>)>,
    ) -> SceneResult<Self> {
        let mut files = Vec::new();
        for (id, bytes) in &stories {
            let text = std::str::from_utf8(bytes)
                .map_err(|_| SceneError::File(format!("Story {id} is not text.")))?;
            files.push((id.as_str(), text));
        }
        let story = Story::parse_files(files).map_err(|e| SceneError::File(e.to_string()))?;
        let mut languages = BTreeMap::new();
        for (id, bytes) in texts {
            let texts =
                Texts::parse(&bytes).map_err(|e| SceneError::File(format!("Texts {id} · {e}")))?;
            let name = id.as_str().rsplit('.').next().unwrap_or_default();
            if languages.insert(name.to_owned(), texts).is_some() {
                return Err(SceneError::File(format!(
                    "Two assets are texts for the language {name}."
                )));
            }
        }
        Ok(Self {
            languages,
            ..Self::new(story)
        })
    }
    pub fn languages(&self) -> impl Iterator<Item = &str> {
        self.languages.keys().map(String::as_str)
    }
    /// Empty for the language the game was written in.
    pub fn language(&self) -> &str {
        &self.language
    }
    /// Change the language. `en-US` finds `en` too. Without such a language
    /// the game speaks the one it was written in, and this returns false.
    pub fn speak(&mut self, language: &str) -> bool {
        let short = language.split(['-', '_']).next().unwrap_or_default();
        let found = [language, short]
            .into_iter()
            .find(|name| self.languages.contains_key(*name));
        self.language = found.unwrap_or_default().into();
        found.is_some()
    }
    pub fn texts(&self) -> &Texts {
        self.languages.get(&self.language).unwrap_or(&self.written)
    }
    /// A sentence in the language of the player.
    pub fn say<'a>(&'a self, text: &'a str) -> &'a str {
        self.texts().get(text)
    }
    /// The same, with numbers of the progress for `{gold}`.
    pub fn fill<'a>(&'a self, text: &'a str, progress: &Progress) -> Cow<'a, str> {
        self.texts().fill(text, &self.story, progress)
    }
}
