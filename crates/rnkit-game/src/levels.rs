//! All scenes of a project and the one being played. A level change builds a
//! new [`ScenePlayer`](crate::scene::ScenePlayer). Everything a game keeps
//! outside the player, such as the score, stays as it is.
use crate::{
    assets::{AssetId, Bundle, Payload},
    scene::{SceneDocument, SceneError, SceneResult},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Read, Seek},
    path::Path,
};

/// Checked once while loading, so opening a level later reads no file and
/// cannot fail because of a broken scene.
pub struct Levels {
    scenes: BTreeMap<AssetId, SceneDocument>,
    /// `None` while a scene from outside the list is played, for example an
    /// unsaved one in Studio.
    name: Option<AssetId>,
    start: Option<SceneDocument>,
}

impl Levels {
    /// The level a game starts with.
    pub const ENTRY: &'static str = "main";

    fn new(scenes: BTreeMap<AssetId, SceneDocument>) -> SceneResult<Self> {
        let mut levels = Self {
            scenes,
            name: None,
            start: None,
        };
        for (id, doc) in &levels.scenes {
            for next in doc.level_exits()? {
                if !levels.scenes.contains_key(&next) {
                    return Err(SceneError::Lookup(format!(
                        "Level {id} leads to {next}, which is not a scene in the asset list. {}",
                        levels.known()
                    )));
                }
            }
        }
        levels.enter(Self::ENTRY)?;
        Ok(levels)
    }
    /// Every asset of kind `scene`, read from the project folder.
    pub fn from_project(
        project: impl AsRef<Path>,
        manifest: impl AsRef<Path>,
    ) -> SceneResult<Self> {
        let paths = crate::assets::scene_paths(project, manifest)
            .map_err(|e| SceneError::File(e.to_string()))?;
        let mut scenes = BTreeMap::new();
        for (id, path) in paths {
            let doc = SceneDocument::load(&path)
                .map_err(|e| SceneError::File(format!("{} · {e}", path.display())))?;
            scenes.insert(id, doc);
        }
        Self::new(scenes)
    }
    /// Every scene of a built asset package.
    pub fn from_bundle<R: Read + Seek>(bundle: &mut Bundle<R>) -> SceneResult<Self> {
        let ids: Vec<_> = bundle
            .index()
            .records()
            .filter(|r| r.payload == Payload::Scene)
            .map(|r| r.id.clone())
            .collect();
        let mut scenes = BTreeMap::new();
        for id in ids {
            let data = bundle
                .load(id.as_str())
                .map_err(|e| SceneError::File(e.to_string()))?;
            scenes.insert(id, SceneDocument::parse(&data.bytes)?);
        }
        Self::new(scenes)
    }
    /// A game with a single scene.
    pub fn single(doc: SceneDocument) -> Self {
        Self {
            scenes: BTreeMap::new(),
            name: None,
            start: Some(doc),
        }
    }
    /// Play `doc` first, with the same levels to go to from there. Studio uses
    /// it for the scene in the editor, including unsaved changes.
    #[must_use]
    pub fn starting_with(mut self, doc: &SceneDocument) -> Self {
        self.name = self
            .scenes
            .iter()
            .find(|(_, scene)| *scene == doc)
            .map(|(id, _)| id.clone());
        self.start = self.name.is_none().then(|| doc.clone());
        self
    }

    fn known(&self) -> String {
        let names: Vec<_> = self.names().collect();
        format!("Known levels are {}.", names.join(", "))
    }
    pub fn names(&self) -> impl ExactSizeIterator<Item = &str> {
        self.scenes.keys().map(AssetId::as_str)
    }
    /// The level being played, unless it is not one of [`Self::names`].
    pub fn name(&self) -> Option<&str> {
        self.name.as_ref().map(AssetId::as_str)
    }
    pub fn current(&self) -> &SceneDocument {
        self.name
            .as_ref()
            .and_then(|id| self.scenes.get(id))
            .or(self.start.as_ref())
            .expect("levels always have a current scene")
    }
    /// Look a level up without going there. An empty name is the current one.
    pub fn get(&self, name: &str) -> SceneResult<&SceneDocument> {
        if name.is_empty() {
            return Ok(self.current());
        }
        self.scenes
            .iter()
            .find(|(id, _)| id.as_str() == name)
            .map(|(_, doc)| doc)
            .ok_or_else(|| SceneError::Lookup(format!("No level named {name}. {}", self.known())))
    }
    /// Make `name` current. Call it after its player was built, so that a
    /// level that cannot start leaves the game where it is.
    pub fn enter(&mut self, name: &str) -> SceneResult<()> {
        if name.is_empty() {
            return Ok(());
        }
        self.get(name)?;
        self.name = self.scenes.keys().find(|id| id.as_str() == name).cloned();
        Ok(())
    }
    /// The short sounds of all levels, to load them before the first one.
    pub fn sound_clips(&self) -> SceneResult<BTreeSet<AssetId>> {
        let mut clips = BTreeSet::new();
        for doc in self.scenes.values().chain(&self.start) {
            clips.extend(doc.sound_clips()?);
        }
        Ok(clips)
    }
}
